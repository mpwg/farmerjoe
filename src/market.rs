//! Deliveries come from Joe's arms first, then from unreserved farm stock.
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
    Milk,
    Carrot,
    Bread,
    Cabbage,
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
            Self::Milk | Self::Carrot => 6,
            Self::Bread => 12,
            Self::Cabbage => 8,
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
    Built(usize),
    None,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Buyer {
    pub away: u8,
    pub deals: u32,
    pub item: Option<Goods>,
    pub quantity: u8,
    // Lock in the order on the first delivery, even if a field opens later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    total: Option<u8>,
}
impl Buyer {
    fn take(&mut self, good: Goods, missing: u8) {
        self.total = Some(self.quantity + missing);
        self.item = Some(good);
        self.quantity += 1;
        if missing == 1 {
            self.away = TURNOVER;
            self.deals = self.deals.wrapping_add(1);
        }
    }
    fn valid(&self) -> bool {
        if self.away > TURNOVER || (self.quantity == 0) != self.item.is_none() {
            return false;
        }
        if let Some(total) = self.total {
            (1..=3).contains(&total)
                && (1..=total).contains(&self.quantity)
                && (self.quantity == total) == (self.away > 0)
        } else {
            // Older buyers could leave with one or two items.
            if self.away > 0 {
                (1..=2).contains(&self.quantity)
            } else {
                self.quantity <= 1
            }
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
struct Visit {
    station: Option<Station>,
    buyer: Option<usize>,
    dwell: u8,
    // A replacement customer needs a new visit, even if Joe stands still.
    waiting: [bool; 4],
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
    visit: Visit,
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
            visit: Visit::default(),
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
    /// What this customer still needs. A departing customer has no request.
    pub fn request(&self, i: usize) -> Option<(Goods, u8)> {
        use Goods::*;
        let b = self.buyers.get(i)?;
        if b.away > 0 {
            return None;
        }
        if let Some(item) = b.item {
            // Before individual requests, every unfinished sale was for two.
            return Some((item, b.total.unwrap_or(2) - b.quantity));
        }
        Some(match i {
            0 => (Eggs, 2),
            1 if self.open(0) => (Tomato, 3),
            1 if b.deals == 0 => (Eggs, 3),
            1 => (Carrot, 2),
            2 if self.open(1) => (Grain, 3),
            2 if b.deals == 0 => (Eggs, 1),
            2 => (Eggs, 2),
            _ => match b.deals % 3 {
                0 => (Milk, 1),
                1 => (Bread, 1),
                _ => (Cabbage, 2),
            },
        })
    }
    pub fn demand(&self, good: Goods) -> usize {
        self.demand_for(good, [true; 4])
    }
    fn demand_for(&self, good: Goods, waiting: [bool; 4]) -> usize {
        (0..self.buyers.len())
            .filter(|&i| waiting[i])
            .filter_map(|i| self.request(i))
            .filter(|&(item, _)| item == good)
            .map(|(_, missing)| usize::from(missing))
            .sum()
    }
    fn carried(&self, good: Goods) -> usize {
        self.load.iter().filter(|&&item| item == good).count()
    }
    pub fn available(&self, good: Goods, farm: &Farm) -> usize {
        let stock = match good {
            Goods::Eggs => farm.eggs,
            Goods::Milk => farm.milk,
            Goods::Carrot => farm.carrots,
            Goods::Bread => farm.bread.saturating_sub(u32::from(farm.order)),
            Goods::Cabbage => farm.cabbage,
            Goods::Tomato | Goods::Grain => 0,
        };
        self.carried(good).saturating_add(stock as usize)
    }
    fn can_lift(&self, good: Goods) -> bool {
        self.load.len() < CAP && self.carried(good) < self.demand_for(good, self.visit.waiting)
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
            && self.buyers.iter().all(Buyer::valid)
    }
    pub fn begin_visit(&mut self) {
        self.visit = Visit::default();
    }
    pub fn step(&mut self, dt: f32, pos: Option<Vec2>, farm: &mut Farm) -> Event {
        self.step_for(dt, pos, farm, None)
    }
    pub fn step_for(
        &mut self,
        dt: f32,
        pos: Option<Vec2>,
        farm: &mut Farm,
        buyer: Option<usize>,
    ) -> Event {
        if !(0.0..=86_400.).contains(&dt) {
            return Event::None;
        }
        let station = pos.and_then(Station::at);
        if self.visit.station != station || self.visit.buyer != buyer {
            self.visit = Visit {
                station,
                buyer,
                dwell: 0,
                waiting: std::array::from_fn(|i| {
                    buyer.is_none_or(|selected| selected == i) && self.buyers[i].away == 0
                }),
            };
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
                        *b = Buyer {
                            deals: b.deals,
                            ..Buyer::default()
                        };
                    }
                }
            }
            self.visit.dwell = self.visit.dwell.saturating_add(1);
            let e = self.act(pos.unwrap_or(Vec2::ZERO), farm);
            if e != Event::None {
                last = e
            }
        }
        last
    }
    fn act(&mut self, pos: Vec2, farm: &mut Farm) -> Event {
        match self.visit.station {
            Some(Station::Coop) if self.trays > 0 && self.can_lift(Goods::Eggs) => {
                self.trays -= 1;
                self.load.push(Goods::Eggs);
                Event::Lift(Goods::Eggs)
            }
            Some(Station::Counter) => self.deliver(pos, farm),
            Some(Station::Till) if self.due > 0 => {
                let amount = self.due.min(6);
                self.due -= amount;
                farm.coins = farm.coins.saturating_add(amount);
                Event::Collect(amount)
            }
            Some(Station::Pad(i)) if !self.open(i) && self.visit.dwell >= 5 => {
                // Older saves can contain a down payment.
                let amount = PRICES[i] - self.paid[i];
                if farm.coins < amount {
                    return Event::None;
                }
                self.paid[i] = PRICES[i];
                farm.coins -= amount;
                self.ripe[i] = 5;
                self.visit.dwell = 0;
                Event::Built(i)
            }
            Some(Station::Pad(i))
                if self.open(i)
                    && self.visit.dwell >= 4
                    && self.ripe[i] > 0
                    && self.can_lift(Goods::from_pad(i)) =>
            {
                let good = Goods::from_pad(i);
                self.ripe[i] -= 1;
                self.load.push(good);
                Event::Lift(good)
            }
            _ => Event::None,
        }
    }
    fn deliver(&mut self, pos: Vec2, farm: &mut Farm) -> Event {
        let lane = lanes();
        let slot = (0..self.buyers.len())
            .filter(|&i| self.visit.waiting[i])
            .filter_map(|i| {
                let (good, missing) = self.request(i)?;
                (self.available(good, farm) > 0).then_some((i, good, missing))
            })
            .min_by(|(i, ..), (j, ..)| {
                (lane[*i] - pos.x)
                    .abs()
                    .total_cmp(&(lane[*j] - pos.x).abs())
            });
        let Some((i, good, missing)) = slot else {
            return Event::None;
        };
        if let Some(index) = self.load.iter().rposition(|&item| item == good) {
            self.load.remove(index);
        } else {
            match good {
                Goods::Eggs => farm.eggs -= 1,
                Goods::Milk => farm.milk -= 1,
                Goods::Carrot => farm.carrots -= 1,
                Goods::Bread => farm.bread -= 1,
                Goods::Cabbage => farm.cabbage -= 1,
                Goods::Tomato | Goods::Grain => return Event::None,
            }
        }
        self.buyers[i].take(good, missing);
        self.visit.waiting[i] = missing > 1;
        self.sold = self.sold.saturating_add(1);
        self.due = self.due.saturating_add(good.price());
        Event::Sold(i, good)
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
        assert_eq!(m.load, vec![Goods::Eggs; 6]);
        m.step(1., Some(Station::Counter.target()), &mut f);
        assert_eq!((m.due, f.coins, m.load.len()), (24, 0, 0));
        m.step(1., Some(Station::Till.target()), &mut f);
        assert_eq!((m.due, f.coins), (0, 24));
        m.step(0.3, Some(pads()[0]), &mut f);
        assert_eq!(m.paid[0], 0);
        m.step(2., Some(pads()[0]), &mut f);
        assert_eq!(m.paid[0], 24);
        assert_eq!(f.coins, 0);
        assert!(m.load.is_empty());
        m.begin_visit();
        m.step(1., Some(pads()[0]), &mut f);
        assert_eq!(m.load, vec![Goods::Tomato; 3]);
        assert!(m.valid())
    }
    #[test]
    fn goods_survive_reload_and_purchase_can_be_resumed() {
        let mut m = Market::default();
        let mut f = Farm::default();
        f.coins = 7;
        m.step(0.5, Some(Station::Coop.target()), &mut f);
        m.step(1., Some(pads()[0]), &mut f);
        assert_eq!((f.coins, m.paid), (7, [0; 2]));
        // A legacy farm can have made a down payment.
        m.paid[0] = 7;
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

    #[test]
    fn selected_customer_uses_carried_goods_first_and_leaves_reserved_bread() {
        let mut m = Market::default();
        let mut f = Farm::default();
        f.eggs = 5;
        m.load.push(Goods::Eggs);
        let counter = Some(Station::Counter.target());
        m.step_for(4., counter, &mut f, Some(0));
        assert_eq!((m.sold, m.due, f.eggs), (2, 8, 4));
        assert!(m.load.is_empty());
        assert_eq!(m.request(1), Some((Goods::Eggs, 3)));
        f.order = true;
        f.bread = 1;
        m.buyers[3].deals = 1;
        assert_eq!(m.request(3), Some((Goods::Bread, 1)));
        assert_eq!(m.step_for(1., counter, &mut f, Some(3)), Event::None);
        assert_eq!(f.bread, 1);
        f.bread += 1;
        assert_eq!(
            m.step_for(1., counter, &mut f, Some(3)),
            Event::Sold(3, Goods::Bread)
        );
        assert_eq!((m.sold, m.due, f.bread), (3, 20, 1));
        assert!(m.valid());
    }
}
