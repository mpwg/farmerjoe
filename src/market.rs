//! Goods live either at the source, in Joe's arms or at the counter.
//! Payment only reaches the wallet when Joe actually collects it.
use crate::farm::Farm;
use crate::level::market;
use glam::Vec2;
use serde::{Deserialize, Serialize};

pub fn pads() -> [Vec2; 2] {
    market().pads
}
pub fn lanes() -> [f32; 4] {
    let c = &market().counter;
    c.lanes.map(|dx| dx + c.pos.x)
}
pub const PRICES: [u32; 2] = [24, 48];
pub const CAP: usize = 10;
const TURNOVER: u8 = 25;
const TICKS_PER_SECOND: f32 = 10.;
pub const TURNOVER_SECONDS: f32 = TURNOVER as f32 / TICKS_PER_SECOND;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Goods {
    Eggs,
    Tomato,
    Grain,
}
impl Goods {
    pub fn from_pad(i: usize) -> Self {
        [Self::Tomato, Self::Grain][i]
    }
    fn price(self) -> u32 {
        match self {
            Self::Eggs => 4,
            Self::Tomato => 7,
            Self::Grain => 9,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Station {
    Coop,
    Counter,
    Till,
    Pad(usize),
}
impl Station {
    pub fn pos(self) -> Vec2 {
        let m = market();
        match self {
            Self::Coop => m.coop.pos,
            Self::Counter => m.counter.pos,
            Self::Till => m.counter.pos + m.counter.till,
            Self::Pad(i) => m.pads[i],
        }
    }
    pub fn target(self) -> Vec2 {
        self.pos()
            + match self {
                Self::Coop => market().coop.approach,
                Self::Counter | Self::Till => market().counter.approach,
                Self::Pad(_) => market().pad_approach,
            }
    }
    pub fn at(p: Vec2) -> Option<Self> {
        let m = market();
        let table = p - m.counter.pos;
        if p.distance(m.coop.pos) < m.coop.reach {
            return Some(Self::Coop);
        }
        if table.distance(m.counter.till) < m.counter.cash_radius && table.y < 0. {
            return Some(Self::Till);
        }
        if m.counter.reach.contains(table) {
            return Some(Self::Counter);
        }
        pads()
            .iter()
            .position(|q| (*q - p).abs().max_element() <= m.pad_reach)
            .map(Self::Pad)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Lift(Goods),
    Sold(usize, Goods),
    Collect(u32),
    Pay(usize),
    Built(usize),
    None,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Buyer {
    pub away: u8,
    pub deals: u32,
    pub item: Option<Goods>,
    pub quantity: u8,
}
impl Buyer {
    fn take(&mut self, good: Goods) {
        self.item = Some(good);
        self.quantity += 1;
        if self.quantity >= 2 {
            self.depart()
        }
    }
    fn depart(&mut self) {
        self.away = TURNOVER;
        self.deals = self.deals.wrapping_add(1);
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Market {
    pub trays: u8,
    pub load: Vec<Goods>,
    pub due: u32,
    pub sold: u32,
    pub paid: [u32; 2],
    pub ripe: [u8; 2],
    pub buyers: [Buyer; 4],
    step: u16,
    sub: f64,
    #[serde(skip)]
    dwell: u8,
    #[serde(skip)]
    near: Option<Station>,
}
impl Default for Market {
    fn default() -> Self {
        Self {
            trays: 24,
            load: Vec::new(),
            due: 0,
            sold: 0,
            paid: [0; 2],
            ripe: [0; 2],
            buyers: [Buyer::default(); 4],
            step: 0,
            sub: 0.,
            dwell: 0,
            near: None,
        }
    }
}
impl Market {
    pub fn return_in(&self, buyer: &Buyer) -> f32 {
        (f32::from(buyer.away) - self.sub as f32).max(0.) / TICKS_PER_SECOND
    }
    pub fn open(&self, i: usize) -> bool {
        self.paid[i] == PRICES[i]
    }
    pub fn valid(&self) -> bool {
        self.load.len() <= CAP
            && self.trays <= 24
            && self.step < 600
            && (0.0..1.0).contains(&self.sub)
            && (0..2).all(|i| {
                self.paid[i] <= PRICES[i]
                    && self.ripe[i] <= 6
                    && (self.open(i) || self.ripe[i] == 0)
            })
            && self.buyers.iter().all(|b| {
                b.away <= TURNOVER
                    && b.quantity <= 2
                    && (b.quantity == 0) == b.item.is_none()
                    && (b.away == 0 || b.quantity > 0)
                    && (b.quantity < 2 || b.away != 0)
            })
    }
    pub fn step(&mut self, dt: f32, pos: Option<Vec2>, farm: &mut Farm) -> Event {
        if !(0.0..=86_400.).contains(&dt) {
            return Event::None;
        }
        self.sub += f64::from(dt) * f64::from(TICKS_PER_SECOND);
        let mut last = Event::None;
        while self.sub >= 1.0 {
            self.sub -= 1.;
            self.step = (self.step + 1) % 600;
            if self.step.is_multiple_of(9) {
                self.trays = (self.trays + 1).min(24)
            }
            for i in 0..2 {
                if self.open(i) && self.step.is_multiple_of(20) {
                    self.ripe[i] = (self.ripe[i] + 1).min(6)
                }
            }
            for b in &mut self.buyers {
                if b.away > 0 {
                    b.away -= 1;
                    if b.away == 0 {
                        b.item = None;
                        b.quantity = 0
                    }
                }
            }
            let at = pos.and_then(Station::at);
            if self.near != at {
                if self.near == Some(Station::Counter) {
                    for b in &mut self.buyers {
                        if b.away == 0 && b.quantity > 0 {
                            b.depart()
                        }
                    }
                }
                self.dwell = 0;
                self.near = at
            }
            self.dwell = self.dwell.saturating_add(1);
            let e = self.act(pos.unwrap_or(Vec2::ZERO), farm);
            if e != Event::None {
                last = e
            }
        }
        last
    }
    fn act(&mut self, pos: Vec2, farm: &mut Farm) -> Event {
        match self.near {
            Some(Station::Coop) if self.trays > 0 && self.load.len() < CAP => {
                self.trays -= 1;
                self.load.push(Goods::Eggs);
                Event::Lift(Goods::Eggs)
            }
            Some(Station::Counter) if !self.load.is_empty() => {
                let slot = self
                    .buyers
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| b.away == 0)
                    .min_by(|(i, _), (j, _)| {
                        (lanes()[*i] - pos.x)
                            .abs()
                            .total_cmp(&(lanes()[*j] - pos.x).abs())
                    });
                let Some((i, _)) = slot else {
                    return Event::None;
                };
                let good = self.load.pop().unwrap();
                self.buyers[i].take(good);
                self.sold = self.sold.saturating_add(1);
                self.due = self.due.saturating_add(good.price());
                if self.load.is_empty() && self.buyers[i].away == 0 {
                    self.buyers[i].depart()
                }
                Event::Sold(i, good)
            }
            Some(Station::Till) if self.due > 0 => {
                let amount = self.due.min(6);
                self.due -= amount;
                farm.coins = farm.coins.saturating_add(amount);
                Event::Collect(amount)
            }
            Some(Station::Pad(i)) if !self.open(i) && farm.coins > 0 && self.dwell >= 5 => {
                let amount = farm.coins.min(4).min(PRICES[i] - self.paid[i]);
                self.paid[i] += amount;
                farm.coins -= amount;
                if self.open(i) {
                    self.ripe[i] = 5;
                    self.dwell = 0;
                    Event::Built(i)
                } else {
                    Event::Pay(i)
                }
            }
            Some(Station::Pad(i))
                if self.open(i) && self.dwell >= 4 && self.ripe[i] > 0 && self.load.len() < CAP =>
            {
                let good = Goods::from_pad(i);
                self.ripe[i] -= 1;
                self.load.push(good);
                Event::Lift(good)
            }
            _ => Event::None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn earnings_are_physical_and_paid_once() {
        let mut m = Market::default();
        let mut f = Farm::default();
        m.step(1., Some(Station::Coop.target()), &mut f);
        assert_eq!(m.load.len(), 10);
        m.step(1., Some(Station::Counter.target()), &mut f);
        assert_eq!((m.due, f.coins, m.load.len()), (32, 0, 2));
        m.step(1., Some(Station::Till.target()), &mut f);
        assert_eq!((m.due, f.coins), (0, 32));
        m.step(0.3, Some(pads()[0]), &mut f);
        assert_eq!(m.paid[0], 0);
        m.step(2., Some(pads()[0]), &mut f);
        assert_eq!(m.paid[0], 24);
        assert_eq!(f.coins, 8);
        assert!(m.load.contains(&Goods::Tomato));
        assert!(m.valid())
    }
    #[test]
    fn goods_survive_reload_and_purchase_can_be_resumed() {
        let mut m = Market::default();
        let mut f = Farm::default();
        f.coins = 7;
        m.step(0.5, Some(Station::Coop.target()), &mut f);
        m.step(1., Some(pads()[0]), &mut f);
        let mut fresh: Market = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(fresh.load.len(), 5);
        assert_eq!(fresh.paid, [7, 0]);
        assert!(!fresh.open(0));
        f.coins = 20;
        fresh.step(1., Some(pads()[0]), &mut f);
        assert_eq!(f.coins, 3);
        assert!(fresh.open(0));
        let state = fresh.load.clone();
        fresh.step(600., None, &mut f);
        assert_eq!(state, fresh.load);
    }
}
