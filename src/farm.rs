use serde::{Deserialize, Serialize};

pub const ROOM_COST: u32 = 24;
const HIRE_COSTS: [u32; 7] = [16, 24, 32, 0, 40, 48, 80];
const DAY: f32 = 1_200.0;
const STEP: f32 = 0.25;
const MILKING: f32 = 18.0;
const LAYING: f32 = 24.0;
const MAX_GLASSES: u8 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Crop {
    Wheat,
    Carrot,
    Cabbage,
}

impl Crop {
    fn seconds(self) -> f32 {
        match self {
            Self::Wheat => 30.0,
            Self::Carrot => 40.0,
            Self::Cabbage => 50.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Plot {
    Empty,
    Growing(Crop, f32),
    Ready(Crop),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Plot(usize, Crop),
    Mill,
    Bake,
    Milk,
    Eggs,
    Sell,
    Room,
    Hire(usize),
    Order,
    Skip,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Farm {
    pub plots: [Plot; 6],
    pub wheat: u32,
    pub carrots: u32,
    pub cabbage: u32,
    pub flour: u32,
    pub bread: u32,
    pub milk: u32,
    pub eggs: u32,
    pub coins: u32,
    pub rooms: u32,
    pub orders_done: u32,
    pub day: u32,
    pub time: f32,
    pub glasses: u8,
    pub order: bool,
    #[serde(default)]
    routine_order: bool,
    pub staff: [bool; 7],
    last_date: Option<i64>,
    remainder: f64,
    milk_timer: f32,
    egg_timer: f32,
    next_harvest: usize,
    next_task: usize,
}

impl Default for Farm {
    fn default() -> Self {
        use Crop::*;
        use Plot::*;
        Self {
            plots: [
                Ready(Wheat),
                Growing(Wheat, 0.6),
                Ready(Carrot),
                Growing(Cabbage, 0.4),
                Empty,
                Empty,
            ],
            wheat: 0,
            carrots: 0,
            cabbage: 0,
            flour: 0,
            bread: 0,
            milk: 0,
            eggs: 0,
            coins: 0,
            rooms: 0,
            orders_done: 0,
            day: 1,
            time: 0.0,
            glasses: 2,
            order: false,
            routine_order: false,
            staff: [false; 7],
            last_date: None,
            remainder: 0.0,
            milk_timer: 0.0,
            egg_timer: 0.0,
            next_harvest: 0,
            next_task: 0,
        }
    }
}

impl Farm {
    pub fn valid(&self) -> bool {
        self.day > 0
            && (0.0..DAY).contains(&self.time)
            && self.time % STEP == 0.0
            && (0.0..f64::from(STEP)).contains(&self.remainder)
            && (0.0..=MILKING).contains(&self.milk_timer)
            && (0.0..=LAYING).contains(&self.egg_timer)
            && self.glasses <= MAX_GLASSES
            && (self.order || !self.routine_order)
            && self.rooms <= self.staff.len() as u32
            && self.occupied() <= self.rooms
            && self.next_harvest < self.plots.len()
            && self.next_task < self.staff.len()
            && self.plots.iter().all(|plot| match plot {
                Plot::Growing(_, progress) => (0.0..1.0).contains(progress),
                _ => true,
            })
    }

    fn occupied(&self) -> u32 {
        self.staff.iter().filter(|&&hired| hired).count() as u32
    }

    pub fn cost(&self, job: usize) -> u32 {
        HIRE_COSTS.get(job).copied().unwrap_or(u32::MAX)
    }

    pub fn milk_left(&self) -> f32 {
        self.milk_timer
    }

    pub fn egg_left(&self) -> f32 {
        self.egg_timer
    }

    // The first visit sets the baseline. A clock rollback cannot repeat a bonus.
    pub fn calendar(&mut self, today: i64) {
        if let Some(last) = self.last_date {
            if today <= last {
                return;
            }
            self.glasses = self.glasses.saturating_add(2).min(MAX_GLASSES);
        }
        self.last_date = Some(today);
    }

    // A skip, a slow frame and normal play share the same simulation steps.
    pub fn tick(&mut self, dt: f32) {
        // Reject corrupt clock deltas before they can stall the simulation loop.
        if !(0.0..=86_400.0).contains(&dt) {
            return;
        }
        self.remainder += f64::from(dt);
        while self.remainder >= f64::from(STEP) {
            self.remainder -= f64::from(STEP);
            self.step();
        }
    }

    fn step(&mut self) {
        self.time += STEP;
        if self.time >= DAY {
            self.time -= DAY;
            self.day = self.day.saturating_add(1);
            self.glasses = (self.glasses + 1).min(MAX_GLASSES);
        }
        self.milk_timer = (self.milk_timer - STEP).max(0.0);
        self.egg_timer = (self.egg_timer - STEP).max(0.0);
        for plot in &mut self.plots {
            if let Plot::Growing(crop, progress) = *plot {
                // Reconstruct whole steps so floating-point drift never delays a harvest.
                let steps = crop.seconds() / STEP;
                let next = (progress * steps).round() + 1.0;
                *plot = if next >= steps {
                    Plot::Ready(crop)
                } else {
                    Plot::Growing(crop, next / steps)
                };
            }
        }
        if self.time % 6.0 == 0.0 {
            // Harvest before sowing and process ingredients before selling.
            for job in [1, 0, 2, 3, 4, 5] {
                if self.staff[job] {
                    self.work(job);
                }
            }
            if self.staff[6] && self.time % 12.0 == 0.0 {
                self.generalist();
            }
        }
    }

    fn generalist(&mut self) {
        // Rotate through available work so a renewable task cannot monopolise the shift.
        for offset in 0..7 {
            let task = (self.next_task + offset) % 7;
            if self.work(task) {
                self.next_task = (task + 1) % 7;
                break;
            }
        }
    }

    fn work(&mut self, task: usize) -> bool {
        let action = match task {
            0 => {
                let Some(i) = self.plots.iter().position(|p| *p == Plot::Empty) else {
                    return false;
                };
                let crop = match i {
                    2 => Crop::Carrot,
                    3 => Crop::Cabbage,
                    _ => Crop::Wheat,
                };
                Action::Plot(i, crop)
            }
            1 => {
                let n = self.plots.len();
                let Some(i) = (0..n)
                    .map(|offset| (self.next_harvest + offset) % n)
                    .find(|&i| matches!(self.plots[i], Plot::Ready(_)))
                else {
                    return false;
                };
                self.next_harvest = (i + 1) % n;
                Action::Plot(i, Crop::Wheat)
            }
            2 => Action::Milk,
            3 => Action::Mill,
            4 => Action::Bake,
            5 => {
                // Fill one order before selling the remaining stock.
                let accepted = !self.order && self.visit_order(false);
                let delivered = self.bread > 0 && self.visit_order(false);
                let sold = self.act(Action::Sell);
                return accepted || delivered || sold;
            }
            6 => Action::Eggs,
            _ => return false,
        };
        self.act(action)
    }

    // Keep ingredients for one milling and baking cycle, and any promised bread.
    fn reserves(&self) -> (u32, u32, u32) {
        (
            self.wheat.min(2),
            self.flour.min(1),
            self.bread.min(u32::from(self.order)),
        )
    }

    pub fn sale_value(&self) -> u32 {
        let (wheat, flour, bread) = self.reserves();
        let value = u64::from(self.wheat - wheat)
            + u64::from(self.carrots) * 3
            + u64::from(self.cabbage) * 4
            + u64::from(self.flour - flour) * 3
            + u64::from(self.bread - bread) * 6
            + u64::from(self.milk) * 3
            + u64::from(self.eggs) * 2;
        value.min(u64::from(u32::MAX)) as u32
    }

    // Only Joe's personal requests award a time bonus. Otherwise a staffed farm
    // could refill all hourglasses during the very skip that consumed one.
    fn visit_order(&mut self, personal: bool) -> bool {
        if !self.order {
            self.order = true;
            self.routine_order = !personal;
            return true;
        }
        if self.bread == 0 {
            return false;
        }
        self.bread -= 1;
        self.order = false;
        self.orders_done = self.orders_done.saturating_add(1);
        let bonus = personal || !self.routine_order;
        self.routine_order = false;
        let full = self.glasses == MAX_GLASSES;
        self.coins = self
            .coins
            .saturating_add(if bonus && full { 18 } else { 12 });
        if bonus && !full {
            self.glasses += 1;
        }
        true
    }
    pub fn act(&mut self, action: Action) -> bool {
        match action {
            Action::Plot(i, seed) => match self.plots.get_mut(i) {
                Some(plot @ Plot::Empty) => *plot = Plot::Growing(seed, 0.0),
                Some(Plot::Ready(crop)) => {
                    let stock = match crop {
                        Crop::Wheat => &mut self.wheat,
                        Crop::Carrot => &mut self.carrots,
                        Crop::Cabbage => &mut self.cabbage,
                    };
                    *stock = stock.saturating_add(2);
                    self.plots[i] = Plot::Empty;
                }
                _ => return false,
            },
            Action::Mill if self.wheat >= 2 => {
                self.wheat -= 2;
                self.flour = self.flour.saturating_add(1);
            }
            Action::Bake if self.flour > 0 => {
                self.flour -= 1;
                self.bread = self.bread.saturating_add(1);
            }
            Action::Milk if self.milk_timer == 0.0 => {
                self.milk_timer = MILKING;
                self.milk = self.milk.saturating_add(1);
            }
            Action::Eggs if self.egg_timer == 0.0 => {
                self.egg_timer = LAYING;
                self.eggs = self.eggs.saturating_add(1);
            }
            Action::Sell => {
                let value = self.sale_value();
                if value == 0 {
                    return false;
                }
                self.coins = self.coins.saturating_add(value);
                (self.wheat, self.flour, self.bread) = self.reserves();
                self.carrots = 0;
                self.cabbage = 0;
                self.milk = 0;
                self.eggs = 0;
            }
            Action::Room if self.rooms < self.staff.len() as u32 && self.coins >= ROOM_COST => {
                self.coins -= ROOM_COST;
                self.rooms += 1;
            }
            Action::Hire(job)
                if self.staff.get(job) == Some(&false)
                    && self.occupied() < self.rooms
                    && self.coins >= self.cost(job) =>
            {
                self.coins -= self.cost(job);
                self.staff[job] = true;
            }
            Action::Order => return self.visit_order(true),
            Action::Skip if self.glasses > 0 => {
                self.glasses -= 1;
                self.tick(600.0);
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::{Bake, Eggs, Hire, Milk, Mill, Order, Room, Sell, Skip};
    use Crop::*;

    #[test]
    fn crops_mature_on_schedule_and_yield_the_planted_variety() {
        let mut farm = Farm::default();
        assert!(!farm.act(Action::Plot(6, Wheat)));
        for (crop, seconds) in [(Wheat, 30.0), (Carrot, 40.0), (Cabbage, 50.0)] {
            assert!(farm.act(Action::Plot(4, crop)));
            farm.tick(seconds - STEP);
            assert!(!farm.act(Action::Plot(4, Wheat)));
            farm.tick(STEP);
            assert_eq!(farm.plots[4], Plot::Ready(crop));
            assert!(farm.act(Action::Plot(4, Wheat)));
            assert_eq!(farm.plots[4], Plot::Empty);
        }
        assert_eq!((farm.wheat, farm.carrots, farm.cabbage), (2, 2, 2));
    }

    #[test]
    fn first_order_needs_no_staff_and_only_pays_once() {
        let mut farm = Farm::default();
        assert!(farm.act(Order));
        assert!(!farm.act(Order));
        assert!(!farm.act(Mill));
        assert!(!farm.act(Bake));
        assert!(farm.act(Action::Plot(0, Wheat)));
        assert!(farm.act(Mill));
        assert!(farm.act(Bake));
        assert!(!farm.act(Sell));
        assert!(farm.act(Order));
        assert_eq!(
            (farm.bread, farm.orders_done, farm.coins, farm.glasses),
            (0, 1, 12, 3)
        );
        assert!(!farm.order);
        assert!(farm.act(Order));
        assert!(!farm.act(Order));
        assert_eq!((farm.orders_done, farm.coins, farm.glasses), (1, 12, 3));

        farm.glasses = 5;
        farm.bread = 1;
        assert!(farm.act(Order));
        assert_eq!((farm.orders_done, farm.coins, farm.glasses), (2, 30, 5));
    }

    #[test]
    fn milk_and_eggs_have_independent_cooldowns() {
        let mut farm = Farm::default();
        assert!(farm.act(Milk) && farm.act(Eggs));
        assert!(!farm.act(Milk) && !farm.act(Eggs));
        farm.tick(18.0);
        assert_eq!((farm.milk_left(), farm.egg_left()), (0.0, 6.0));
        assert!(farm.act(Milk) && !farm.act(Eggs));
        farm.tick(6.0);
        assert!(farm.act(Eggs));
        assert_eq!((farm.milk, farm.eggs), (2, 2));
    }

    #[test]
    fn sale_keeps_supplies_and_reserved_bread() {
        let mut farm = Farm {
            wheat: 3,
            carrots: 1,
            cabbage: 1,
            flour: 2,
            bread: 2,
            milk: 1,
            eggs: 1,
            order: true,
            ..Farm::default()
        };
        assert_eq!(farm.sale_value(), 22);
        assert!(farm.act(Sell));
        assert_eq!(farm.coins, 22);
        assert_eq!((farm.wheat, farm.flour, farm.bread), (2, 1, 1));
        assert!(!farm.act(Sell));
        assert!(farm.act(Order));
    }

    #[test]
    fn room_and_hiring_requirements_are_enforced_once() {
        let mut farm = Farm::default();
        assert!(!farm.act(Room));
        assert!(!farm.act(Hire(3)));
        farm.coins = 20;
        assert!(farm.act(Action::Plot(2, Wheat)) && farm.act(Sell));
        assert!(farm.act(Room));
        assert_eq!(farm.coins, 2);
        assert!(!farm.act(Hire(0)));
        assert!(!farm.act(Hire(7)));
        assert!(farm.act(Hire(3)));
        farm.coins = 200;
        assert!(!farm.act(Hire(0)));
        assert!(farm.act(Room));
        assert!(farm.act(Hire(0)));
        assert!(farm.act(Room));
        assert!(!farm.act(Hire(0)));
        assert_eq!(farm.coins, 200 - 2 * ROOM_COST - 16);
        assert!(farm.cost(6) > farm.cost(5));
        for _ in 3..7 {
            assert!(farm.act(Room));
        }
        assert!(!farm.act(Room));
        assert!(farm.valid());
    }

    #[test]
    fn seller_accepts_orders_without_bread_and_sells_only_the_surplus() {
        let mut farm = Farm {
            rooms: 1,
            coins: HIRE_COSTS[5],
            wheat: 3,
            flour: 2,
            ..Farm::default()
        };
        assert!(farm.act(Hire(5)));
        farm.tick(6.0);
        assert!(farm.order);
        assert_eq!((farm.wheat, farm.flour, farm.coins), (2, 1, 4));
        farm.tick(6.0);
        assert!(farm.order);
        assert_eq!((farm.orders_done, farm.coins, farm.glasses), (0, 4, 2));

        assert!(farm.act(Bake) && farm.act(Mill) && farm.act(Bake));
        farm.tick(6.0);
        assert!(!farm.order);
        assert_eq!((farm.bread, farm.orders_done), (0, 1));
        assert_eq!((farm.coins, farm.glasses), (4 + 12 + 6, 2));
        farm.tick(6.0);
        assert!(farm.order);
        assert_eq!((farm.orders_done, farm.coins, farm.glasses), (1, 22, 2));
    }

    #[test]
    fn overlapping_seller_and_generalist_shifts_pay_for_each_loaf_once() {
        let mut farm = Farm {
            rooms: 2,
            staff: [false, false, false, false, false, true, true],
            time: 6.0,
            next_task: 5,
            bread: 1,
            glasses: MAX_GLASSES,
            ..Farm::default()
        };
        farm.tick(6.0);
        assert_eq!((farm.bread, farm.orders_done), (0, 1));
        assert_eq!((farm.coins, farm.glasses), (12, MAX_GLASSES));
    }

    #[test]
    fn specialists_and_generalist_can_run_the_production_chain() {
        let mut farm = Farm {
            rooms: 6,
            staff: [true, true, true, true, true, true, false],
            order: true,
            ..Farm::default()
        };
        farm.tick(6.0);
        assert_eq!((farm.bread, farm.coins, farm.orders_done), (0, 15, 1));
        assert!(!farm.order);
        assert_eq!(farm.plots[0], Plot::Growing(Wheat, 0.0));

        let mut solo = Farm {
            rooms: 1,
            ..Farm::default()
        };
        solo.staff[6] = true;
        let initial = solo.plots;
        solo.tick(6.0);
        assert_eq!(solo.plots[4], initial[4]);
        solo.tick(54.0);
        assert_eq!((solo.bread, solo.coins, solo.orders_done), (1, 0, 0));
        solo.tick(12.0);
        assert_eq!((solo.bread, solo.coins, solo.orders_done), (0, 15, 1));
        assert!(!solo.order);
        solo.tick(12.0);
        assert_eq!(solo.eggs, 1);
    }

    #[test]
    fn staffed_farm_cannot_chain_skips_forever() {
        let mut f = Farm {
            rooms: 7,
            staff: [true; 7],
            ..Farm::default()
        };
        assert!(f.act(Skip) && f.act(Skip) && f.act(Skip));
        assert!(f.orders_done > 1);
        assert_eq!(f.glasses, 0);
        assert!(!f.act(Skip));
    }
    #[test]
    fn personal_order_bonus_survives_staff_handoff() {
        let mut f = Farm {
            bread: 1,
            rooms: 1,
            ..Farm::default()
        };
        assert!(f.act(Order));
        f.staff[5] = true;
        f.tick(6.);
        assert_eq!((f.orders_done, f.glasses), (1, 3));
        f.tick(6.);
        f.bread = 1;
        assert!(f.act(Order));
        assert_eq!((f.orders_done, f.glasses), (2, 4));
    }
    #[test]
    fn skipping_matches_normal_play_including_shift_and_day_boundaries() {
        let mut skip = Farm {
            time: 915.0,
            glasses: 5,
            rooms: 7,
            staff: [true; 7],
            order: true,
            ..Farm::default()
        };
        skip.tick(0.125);
        let mut frames = skip.clone();
        frames.glasses -= 1;
        for _ in 0..600 * 64 {
            frames.tick(1.0 / 64.0);
        }
        assert!(skip.act(Skip));
        assert_eq!(skip, frames);
        assert_eq!((skip.time, skip.day, skip.glasses), (315.0, 2, 5));
        assert!(skip.orders_done > 1 && skip.coins >= 12 * skip.orders_done);
        assert_eq!(skip.bread, 0);
        assert!(skip.valid());
        skip.glasses = 0;
        let snapshot = skip.clone();
        assert!(!skip.act(Skip));
        assert_eq!(skip, snapshot);
    }

    #[test]
    fn real_and_game_days_grant_independent_capped_bonuses() {
        let mut farm = Farm::default();
        farm.calendar(42);
        farm.calendar(42);
        assert_eq!(farm.glasses, 2);
        farm.tick(1199.75);
        assert_eq!((farm.day, farm.glasses), (1, 2));
        farm.tick(0.25);
        assert_eq!((farm.day, farm.glasses), (2, 3));
        farm.calendar(43);
        assert_eq!(farm.glasses, 5);
        farm.calendar(44);
        assert_eq!(farm.glasses, 5);
        assert!(farm.act(Skip));
        farm.calendar(42);
        farm.calendar(44);
        assert_eq!(farm.glasses, 4);
        farm.tick(2400.0);
        assert_eq!((farm.day, farm.time, farm.glasses), (4, 600.0, 5));
    }

    #[test]
    fn save_round_trip_preserves_work_cooldowns_and_bonus_history() {
        let mut farm = Farm {
            rooms: 1,
            ..Farm::default()
        };
        farm.staff[6] = true;
        farm.calendar(17);
        farm.tick(37.125);
        let json = serde_json::to_string(&farm).unwrap();
        let mut loaded: Farm = serde_json::from_str(&json).unwrap();
        loaded.calendar(17);
        assert_eq!(loaded, farm);
        farm.tick(99.125);
        loaded.tick(99.125);
        assert!(loaded.valid());
        assert_eq!(loaded, farm);
    }

    #[test]
    fn ignores_invalid_clock_deltas_and_detects_broken_saves() {
        let mut farm = Farm::default();
        for dt in [f32::NAN, f32::INFINITY, f32::MAX, -1.0] {
            farm.tick(dt);
        }
        assert_eq!(farm, Farm::default());
        farm.staff[0] = true;
        assert!(!farm.valid());
        farm.rooms = 1;
        farm.time = DAY;
        assert!(!farm.valid());
        farm.time = 0.0;
        farm.plots[0] = Plot::Growing(Carrot, f32::NAN);
        assert!(!farm.valid());
    }
}
