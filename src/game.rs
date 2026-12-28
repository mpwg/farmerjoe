// SPDX-License-Identifier: AGPL-3.0-or-later
//! The farm simulation is independent of the window, renderer and wall clock.

use anyhow::{Result, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};

mod layout;
#[cfg(test)]
mod tests;
mod work;

pub(crate) const WATER: u32 = 10;
pub(crate) const LITRES: u32 = 4;
const WORKER_CAPACITY: u32 = 1;
const MAX_CUSTOMERS: usize = 5;
pub(crate) const MAX_OFFLINE: u64 = 2 * 60 * 60;
const HZ: u64 = 120;
pub(crate) const TICK: f32 = 1. / HZ as f32;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Farm {
    version: u32,
    pub plots: Vec<Lot>,
    pub tile: f32,
    pub size: Vec2,
    pub speed: f32,
    pub spawn: Vec2,
    pub columns: usize,
    pub rows: usize,
    first: Vec2,
    well: Vec2,
    seeds: Vec2,
    stand: Vec2,
    pub reach: f32,
    pub levels: Vec<Level>,
    pub jobs: [String; 4],
    pub worker_levels: Vec<WorkerLevel>,
    rest: [Vec2; 4],
    customers: Vec<u32>,
    money: u64,
    initial: Vec<Field>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lot {
    pub id: String,
    pub name: String,
    pub center: Vec2,
    pub price: u64,
    pub value: u64,
    growth: f32,
    pub unlock: [u64; 4],
    pub wages: [u64; 4],
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub price: u64,
    pub capacity: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerLevel {
    pub price: u64,
    pub speed: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Game {
    pub money: u64,
    pub plots: Vec<Plot>,
    pub joe: Vec2,
    pub load: Load,
    pub level: usize,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Plot {
    pub id: String,
    pub owned: bool,
    pub sold: u64,
    pub stock: u32,
    pub customers: Vec<u32>,
    pub fields: Vec<Field>,
    pub workers: [Option<Worker>; 4],
    next_customer: f32,
    random: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub enum Field {
    Empty,
    Plowed,
    /// Litres already applied.
    Seeded(u32),
    /// Seconds remaining.
    Growing(f32),
    Ripe,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Load {
    Empty,
    Seeds(usize, u32),
    Water(u32),
    Harvest(usize, u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct Worker {
    pub pos: Vec2,
    pub load: Load,
    #[serde(default)]
    pub level: usize,
}

impl Worker {
    pub fn next_level(self, farm: &Farm) -> Option<&WorkerLevel> {
        farm.worker_levels.get(self.level.checked_add(1)?)
    }
}

impl Game {
    pub fn new(farm: &Farm) -> Self {
        let plots = farm
            .plots
            .iter()
            .enumerate()
            .map(|(index, lot)| {
                let owned = lot.price == 0;
                let mut plot = Plot {
                    id: lot.id.clone(),
                    owned,
                    sold: 0,
                    stock: 0,
                    customers: if owned {
                        farm.customers.clone()
                    } else {
                        Vec::new()
                    },
                    fields: if owned {
                        farm.initial.clone()
                    } else {
                        vec![Field::Empty; farm.initial.len()]
                    },
                    workers: [None; 4],
                    next_customer: 0.0,
                    random: index as u32,
                };
                plot.schedule_customer();
                plot
            })
            .collect();

        Self {
            money: farm.money,
            plots,
            joe: farm.spawn,
            load: Load::Empty,
            level: 0,
        }
    }

    pub fn capacity(&self, farm: &Farm) -> u32 {
        farm.levels[self.level].capacity
    }

    pub fn buy(&mut self, farm: &Farm, plot: usize) -> bool {
        if !self.adjacent(farm, plot)
            || self.plots[plot].owned
            || self.money < farm.plots[plot].price
        {
            return false;
        }
        self.money -= farm.plots[plot].price;
        self.plots[plot].owned = true;
        self.plots[plot].customers.clone_from(&farm.customers);
        true
    }

    pub fn hire(&mut self, farm: &Farm, plot: usize, job: usize) -> bool {
        let Some(state) = self.plots.get_mut(plot) else {
            return false;
        };
        let lot = &farm.plots[plot];
        if !state.owned
            || job == 0
            || job >= state.workers.len()
            || state.workers[job].is_some()
            || state.sold < lot.unlock[job]
            || self.money < lot.wages[job]
        {
            return false;
        }
        self.money -= lot.wages[job];
        state.workers[job] = Some(Worker {
            pos: lot.center + farm.rest[job],
            load: Load::Empty,
            level: 0,
        });
        true
    }

    pub fn upgrade_worker(&mut self, farm: &Farm, plot: usize, job: usize) -> bool {
        let Some(state) = self.plots.get_mut(plot).filter(|state| state.owned) else {
            return false;
        };
        let Some(worker) = state.workers.get_mut(job).and_then(Option::as_mut) else {
            return false;
        };
        let Some(next) = worker.next_level(farm) else {
            return false;
        };
        if self.money < next.price {
            return false;
        }
        self.money -= next.price;
        worker.level += 1;
        true
    }

    pub fn upgrade(&mut self, farm: &Farm) -> bool {
        let Some(next) = farm.levels.get(self.level + 1) else {
            return false;
        };
        if self.money < next.price {
            return false;
        }
        self.money -= next.price;
        self.level += 1;
        true
    }

    pub fn step(&mut self, farm: &Farm, dt: f32, target: Option<Vec2>) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        // Keep the distance between interaction checks smaller than a tile or a station.
        let stride = (farm.tile * 0.5).min(farm.reach);
        let interval = (stride / farm.speed).min(0.1);
        let steps = (dt / interval).ceil() as u32;
        let dt = dt / steps as f32;
        let target = target.filter(|p| p.is_finite());
        for _ in 0..steps {
            self.visit(farm, dt, target);
            self.simulate(farm, dt);
        }
    }

    pub fn offline(&mut self, farm: &Farm, seconds: u64) -> u64 {
        let before = self.money;
        // No player movement or station visits during absence.
        for _ in 0..seconds.min(MAX_OFFLINE) * HZ {
            self.simulate(farm, TICK);
        }
        self.money - before
    }

    pub(crate) fn migrate_worker_loads(&mut self) {
        const OLD_CAPACITY: u32 = 3;
        for (i, plot) in self.plots.iter_mut().enumerate() {
            for (job, worker) in plot.workers.iter_mut().enumerate() {
                let Some(worker) = worker else { continue };
                match (job, worker.load) {
                    (0 | 1, Load::Seeds(source, amount))
                        if source == i && (2..=OLD_CAPACITY).contains(&amount) =>
                    {
                        worker.load = Load::Seeds(i, WORKER_CAPACITY);
                    }
                    (2, Load::Water(amount)) if (LITRES + 1..=WATER).contains(&amount) => {
                        worker.load = Load::Water(LITRES);
                    }
                    (3, Load::Harvest(source, amount))
                        if source == i && (2..=OLD_CAPACITY).contains(&amount) =>
                    {
                        // Preserve the crop already removed from fields in the old save.
                        plot.stock = plot.stock.saturating_add(amount - WORKER_CAPACITY);
                        worker.load = Load::Harvest(i, WORKER_CAPACITY);
                    }
                    _ => {}
                }
            }
        }
    }

    fn simulate(&mut self, farm: &Farm, dt: f32) {
        for (i, plot) in self.plots.iter_mut().enumerate() {
            if !plot.owned {
                continue;
            }
            for field in &mut plot.fields {
                if let Field::Growing(time) = field {
                    *time -= dt;
                    if *time <= 0.0 {
                        *field = Field::Ripe;
                    }
                }
            }
            plot.work(farm, i, dt);
            let revenue = plot.trade(dt).saturating_mul(farm.plots[i].value);
            self.money = self.money.saturating_add(revenue);
        }
        // A helper can finish the last job in the same tick, even during absence.
        if matches!(self.load, Load::Water(_) | Load::Seeds(..)) {
            self.plots[self.current(farm)].return_unused(&mut self.load);
        }
    }

    pub fn validate(&self, farm: &Farm) -> Result<()> {
        ensure!(self.level < farm.levels.len(), "Unbekannte Tragstufe");
        ensure!(
            self.plots.len() == farm.plots.len(),
            "Falsche Grundstückszahl"
        );
        let current = self.owned_at(farm, self.joe);
        ensure!(current.is_some(), "Joe steht außerhalb des Hofs");
        let start = farm.start();
        ensure!(self.plots[start].owned, "Startgrundstück fehlt");
        let routes = farm.routes(start, |i| self.plots[i].owned);
        for (i, (plot, lot)) in self.plots.iter().zip(&farm.plots).enumerate() {
            ensure!(
                plot.id == lot.id,
                "Falsche Kennung für Grundstück {}",
                lot.id
            );
            ensure!(
                plot.fields.len() == farm.initial.len()
                    && plot.fields.iter().all(|field| field.valid(lot.growth)),
                "{}: Ungültige Felder",
                lot.id
            );
            ensure!(
                valid_queue(&plot.customers)
                    && plot.next_customer > 0.0
                    && plot.next_customer <= 10.0,
                "{}: Ungültige Kunden",
                lot.id
            );
            if !plot.owned {
                ensure!(
                    plot.sold == 0
                        && plot.stock == 0
                        && plot.customers.is_empty()
                        && plot.fields.iter().all(|f| *f == Field::Empty)
                        && plot.workers.iter().all(Option::is_none),
                    "{}: Aktivität ohne Eigentum",
                    lot.id
                );
            } else {
                ensure!(routes[i].is_some(), "{}: Grundstück unerreichbar", lot.id);
            }
            for (job, worker) in plot.workers.iter().enumerate() {
                if let Some(worker) = worker {
                    ensure!(
                        plot.sold >= lot.unlock[job]
                            && farm.contains(i, worker.pos)
                            && worker.level < farm.worker_levels.len()
                            && worker.load.valid(i, WORKER_CAPACITY, Some(job)),
                        "{}: Ungültiger Mitarbeiter {}",
                        lot.id,
                        farm.jobs[job]
                    );
                }
            }
        }
        let source = match self.load {
            Load::Harvest(plot, _) => plot,
            _ => self.current(farm),
        };
        ensure!(
            self.plots.get(source).is_some_and(|p| p.owned)
                && self.load.valid(source, self.capacity(farm), None),
            "Ungültige Ladung"
        );
        Ok(())
    }
}

impl Plot {
    // Each stand owns its random stream, including its cursor in the save file.
    fn draw(&mut self, choices: u32) -> u32 {
        self.random = self
            .random
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        ((u64::from(self.random) * u64::from(choices)) >> u32::BITS) as u32
    }

    fn schedule_customer(&mut self) {
        self.next_customer = (5 + self.draw(6)) as f32;
    }

    fn trade(&mut self, dt: f32) -> u64 {
        if self.customers.len() < MAX_CUSTOMERS {
            self.next_customer -= dt;
            if self.next_customer <= 0.0 {
                let demand = 1 + self.draw(5);
                self.customers.push(demand);
                self.schedule_customer();
            }
        }
        let before = self.stock;
        while self.stock > 0 && !self.customers.is_empty() {
            let amount = self.stock.min(self.customers[0]);
            self.stock -= amount;
            self.customers[0] -= amount;
            if self.customers[0] == 0 {
                self.customers.remove(0);
            }
        }
        let sold = u64::from(before - self.stock);
        self.sold = self.sold.saturating_add(sold);
        sold
    }
}

fn valid_queue(customers: &[u32]) -> bool {
    customers.len() <= MAX_CUSTOMERS && customers.iter().all(|c| (1..=5).contains(c))
}

impl Field {
    fn valid(self, growth: f32) -> bool {
        match self {
            Self::Seeded(litres) => litres < LITRES,
            Self::Growing(remaining) => remaining > 0.0 && remaining <= growth,
            _ => true,
        }
    }
}

impl Load {
    fn valid(self, plot: usize, capacity: u32, job: Option<usize>) -> bool {
        let works_as = |role| job.is_none_or(|j| j == role);
        match self {
            Self::Empty => true,
            Self::Seeds(i, n) => {
                (works_as(0) || works_as(1)) && i == plot && (1..=capacity).contains(&n)
            }
            Self::Water(n) => {
                let capacity = if job.is_some() { LITRES } else { WATER };
                works_as(2) && (1..=capacity).contains(&n)
            }
            Self::Harvest(i, n) => works_as(3) && i == plot && (1..=capacity).contains(&n),
        }
    }
}
