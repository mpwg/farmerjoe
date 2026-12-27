// SPDX-License-Identifier: AGPL-3.0-or-later
use glam::Vec2;

use super::{Farm, Field, Game, LITRES, Load, Plot, WATER, Worker};

impl Game {
    pub(super) fn visit(&mut self, farm: &Farm, dt: f32, target: Option<Vec2>) {
        let from = self.current(farm);
        if let Some(target) = target {
            self.walk(farm, from, target, dt);
        }
        let index = self.current(farm);
        let capacity = self.capacity(farm);
        let plot = &mut self.plots[index];
        if index != from {
            self.load.return_supplies();
        }
        plot.return_unused(&mut self.load);
        if target.is_none() {
            return;
        }

        let close = |station| self.joe.distance(station) <= farm.reach;
        if close(farm.stand(index)) {
            plot.deliver(&mut self.load, index);
        } else if close(farm.seeds(index)) {
            self.load.refill(Load::Seeds(index, capacity));
        } else if close(farm.well(index)) {
            self.load.refill(Load::Water(WATER));
        } else if let Some(i) = farm.field_at(index, self.joe) {
            plot.fields[i].tend(&mut self.load, index, capacity, farm.growth(index));
        }
        plot.return_unused(&mut self.load);
    }
}

impl Load {
    fn return_supplies(&mut self) {
        if matches!(self, Self::Seeds(..) | Self::Water(_)) {
            *self = Self::Empty;
        }
    }

    fn refill(&mut self, supplies: Self) {
        if !matches!(self, Self::Harvest(..)) {
            *self = supplies;
        }
    }
}

impl Field {
    // Players and helpers use the same material balance for every field.
    fn tend(&mut self, load: &mut Load, plot: usize, capacity: u32, growth: f32) {
        match (*self, *load) {
            (Self::Empty, Load::Empty) => *self = Self::Plowed,
            (Self::Plowed, Load::Seeds(source, n)) if source == plot => {
                *self = Self::Seeded(0);
                *load = if n > 1 {
                    Load::Seeds(plot, n - 1)
                } else {
                    Load::Empty
                };
            }
            (Self::Seeded(wet), Load::Water(n)) => {
                let used = n.min(LITRES - wet);
                *self = if wet + used == LITRES {
                    Self::Growing(growth)
                } else {
                    Self::Seeded(wet + used)
                };
                *load = if n > used {
                    Load::Water(n - used)
                } else {
                    Load::Empty
                };
            }
            (Self::Ripe, Load::Empty) => {
                *self = Self::Empty;
                *load = Load::Harvest(plot, 1);
            }
            (Self::Ripe, Load::Harvest(source, n)) if source == plot && n < capacity => {
                *self = Self::Empty;
                *load = Load::Harvest(plot, n + 1);
            }
            _ => {}
        }
    }

    fn needs(self, job: usize) -> bool {
        matches!(
            (self, job),
            (Self::Empty, 0) | (Self::Plowed, 1) | (Self::Seeded(_), 2) | (Self::Ripe, 3)
        )
    }
}

impl Plot {
    fn return_unused(&self, load: &mut Load) {
        let job = match load {
            Load::Seeds(..) => 1,
            Load::Water(_) => 2,
            _ => return,
        };
        if !self.fields.iter().any(|field| field.needs(job)) {
            *load = Load::Empty;
        }
    }

    fn deliver(&mut self, load: &mut Load, index: usize) {
        if let Load::Harvest(source, n) = *load
            && source == index
        {
            self.stock = self.stock.saturating_add(n);
            *load = Load::Empty;
        }
    }

    pub(super) fn work(&mut self, farm: &Farm, plot: usize, dt: f32) {
        let capacity = farm.levels[0].capacity;
        for job in 0..self.workers.len() {
            let Some(mut worker) = self.workers[job] else {
                continue;
            };
            let nearest = self
                .fields
                .iter()
                .enumerate()
                .filter(|(_, field)| field.needs(job))
                .map(|(i, _)| (i, farm.field(plot, i)))
                .min_by(|(_, a), (_, b)| {
                    worker
                        .pos
                        .distance_squared(*a)
                        .total_cmp(&worker.pos.distance_squared(*b))
                });

            let distance = farm.worker_speed * dt;
            if let Load::Harvest(_, amount) = worker.load
                && (amount >= capacity || nearest.is_none())
            {
                if worker.walk(farm.stand(plot), distance) {
                    self.deliver(&mut worker.load, plot);
                }
            } else if let Some((field, pos)) = nearest {
                match (job, worker.load) {
                    (1, Load::Empty) => {
                        if worker.walk(farm.seeds(plot), distance) {
                            worker.load = Load::Seeds(plot, capacity);
                        }
                    }
                    (2, Load::Empty) => {
                        if worker.walk(farm.well(plot), distance) {
                            worker.load = Load::Water(WATER);
                        }
                    }
                    _ => {
                        if worker.walk(pos, distance) {
                            self.fields[field].tend(
                                &mut worker.load,
                                plot,
                                capacity,
                                farm.growth(plot),
                            );
                        }
                    }
                }
            } else {
                worker.load.return_supplies();
                worker.walk(farm.plots[plot].center + farm.rest[job], distance);
            }
            self.workers[job] = Some(worker);
        }
    }
}

impl Worker {
    fn walk(&mut self, target: Vec2, distance: f32) -> bool {
        self.pos = self.pos.move_towards(target, distance);
        self.pos == target
    }
}
