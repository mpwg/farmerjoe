// SPDX-License-Identifier: AGPL-3.0-or-later
use std::collections::VecDeque;

use anyhow::{Context, Result, ensure};
use glam::Vec2;

use super::{Farm, Game, valid_queue};

impl Farm {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let farm: Self = serde_json::from_slice(bytes).context("farm.json")?;
        farm.check().context("farm.json")?;
        Ok(farm)
    }

    fn check(&self) -> Result<()> {
        ensure!(self.version == 1, "Unbekannte Version {}", self.version);
        ensure!(
            self.size.is_finite()
                && self.size.min_element() > 0.0
                && self.tile.is_finite()
                && self.tile > 0.0
                && self.reach.is_finite()
                && self.reach > 0.0,
            "Ungültige Grundstücksgröße, Feldgröße oder Reichweite"
        );
        ensure!(
            self.speed > 0.0 && self.speed.is_finite(),
            "Ungültige Laufgeschwindigkeit"
        );
        ensure!(
            !self.initial.is_empty()
                && self.rows.checked_mul(self.columns) == Some(self.initial.len()),
            "Feldzahl und Raster passen nicht zusammen"
        );
        ensure!(
            self.jobs.iter().all(|j| !j.trim().is_empty()),
            "Fehlender Beruf"
        );
        ensure!(
            valid_queue(&self.customers),
            "Ungültige Anfangsbestellungen"
        );
        ensure!(
            self.levels
                .first()
                .is_some_and(|l| l.price == 0 && l.capacity > 0)
                && self
                    .levels
                    .windows(2)
                    .all(|p| p[1].price > 0 && p[1].capacity > p[0].capacity),
            "Ungültige Tragstufen"
        );
        ensure!(
            self.worker_levels
                .first()
                .is_some_and(|level| level.price == 0 && level.speed > 0.0)
                && self
                    .worker_levels
                    .iter()
                    .all(|level| level.speed.is_finite())
                && self
                    .worker_levels
                    .windows(2)
                    .all(|pair| pair[1].price > pair[0].price && pair[1].speed > pair[0].speed),
            "Ungültige Personalstufen"
        );
        ensure!(
            self.plots.iter().filter(|lot| lot.price == 0).count() == 1,
            "Genau ein kostenloses Startgrundstück erwartet"
        );

        for (index, lot) in self.plots.iter().enumerate() {
            ensure!(
                !lot.id.trim().is_empty()
                    && !lot.name.trim().is_empty()
                    && !self.plots[..index].iter().any(|other| other.id == lot.id),
                "Fehlende oder doppelte Kennung bei Grundstück {index} ({})",
                lot.id
            );
            ensure!(
                lot.center.is_finite()
                    && !self.plots[..index]
                        .iter()
                        .any(|other| (lot.center - other.center).abs().cmplt(self.size).all()),
                "{}: Ungültige Lage oder Überlappung",
                lot.id
            );
            ensure!(
                (10.0..=120.0).contains(&lot.growth)
                    && lot.value > 0
                    && lot.unlock.windows(2).all(|pair| pair[0] < pair[1])
                    && !lot.wages.contains(&0),
                "{}: Ungültige Wachstumsdauer, Preise oder Personalstufen",
                lot.id
            );
        }
        let start = self.start();
        let routes = self.routes(start, |_| true);
        for (index, route) in routes.iter().enumerate() {
            ensure!(
                route.is_some(),
                "{}: Grundstück unerreichbar",
                self.plots[index].id
            );
        }
        ensure!(
            self.contains(start, self.spawn),
            "Startpunkt außerhalb des Startgrundstücks"
        );
        ensure!(
            self.initial
                .iter()
                .all(|field| field.valid(self.growth(start))),
            "Ungültige Anfangsfelder"
        );

        // Offsets and interaction areas are shared by all lots.
        let half = self.size * 0.5;
        let edge = half - self.tile * 0.5;
        let last = self.field(start, self.initial.len() - 1) - self.plots[start].center;
        ensure!(
            self.first.abs().cmple(edge).all() && last.abs().cmple(edge).all(),
            "Feldraster außerhalb des Grundstücks"
        );
        ensure!(
            self.rest.iter().all(|p| p.abs().cmple(half).all()),
            "Warteplatz außerhalb des Grundstücks"
        );
        let stations = [
            ("well", self.well),
            ("seeds", self.seeds),
            ("stand", self.stand),
        ];
        for (i, (name, pos)) in stations.iter().copied().enumerate() {
            ensure!(
                pos.abs().cmple(half - self.reach).all(),
                "{name}: Station außerhalb des Grundstücks"
            );
            let closest = pos.clamp(self.first - self.tile * 0.5, last + self.tile * 0.5);
            ensure!(
                pos.distance(closest) > self.reach
                    && stations[..i]
                        .iter()
                        .all(|(_, other)| pos.distance(*other) > self.reach * 2.0),
                "{name}: Überlappende Aktionsbereiche"
            );
        }
        Ok(())
    }

    pub(super) fn start(&self) -> usize {
        self.plots
            .iter()
            .position(|lot| lot.price == 0)
            .expect("validated starting lot")
    }

    pub fn growth(&self, plot: usize) -> f32 {
        self.plots[plot].growth
    }

    pub fn field(&self, plot: usize, index: usize) -> Vec2 {
        let row = index / self.columns;
        let column = index % self.columns;
        self.plots[plot].center + self.first + Vec2::new(column as f32, row as f32) * self.tile
    }

    pub fn field_at(&self, plot: usize, pos: Vec2) -> Option<usize> {
        let cell = ((pos - self.field(plot, 0) + self.tile * 0.5) / self.tile).floor();
        (cell.min_element() >= 0.0 && cell.x < self.columns as f32 && cell.y < self.rows as f32)
            .then(|| cell.y as usize * self.columns + cell.x as usize)
    }

    pub fn well(&self, plot: usize) -> Vec2 {
        self.plots[plot].center + self.well
    }
    pub fn seeds(&self, plot: usize) -> Vec2 {
        self.plots[plot].center + self.seeds
    }
    pub fn stand(&self, plot: usize) -> Vec2 {
        self.plots[plot].center + self.stand
    }

    pub fn contains(&self, plot: usize, pos: Vec2) -> bool {
        (pos - self.plots[plot].center)
            .abs()
            .cmple(self.size * 0.5)
            .all()
    }

    fn touching(&self, a: usize, b: usize) -> bool {
        let distance = (self.plots[a].center - self.plots[b].center).abs();
        distance == Vec2::X * self.size || distance == Vec2::Y * self.size
    }

    // Search backwards from a destination. Each reachable plot points to its next hop.
    pub(super) fn routes(
        &self,
        destination: usize,
        allowed: impl Fn(usize) -> bool,
    ) -> Vec<Option<usize>> {
        let mut routes = vec![None; self.plots.len()];
        routes[destination] = Some(destination);
        let mut queue = VecDeque::from([destination]);
        while let Some(to) = queue.pop_front() {
            for (from, hop) in routes.iter_mut().enumerate() {
                if hop.is_none() && allowed(from) && self.touching(from, to) {
                    *hop = Some(to);
                    queue.push_back(from);
                }
            }
        }
        routes
    }
}

impl Game {
    pub fn owned_at(&self, farm: &Farm, pos: Vec2) -> Option<usize> {
        self.plots
            .iter()
            .enumerate()
            .position(|(i, plot)| plot.owned && farm.contains(i, pos))
    }

    pub fn current(&self, farm: &Farm) -> usize {
        self.owned_at(farm, self.joe)
            .expect("Joe on a validated, owned lot")
    }

    pub fn adjacent(&self, farm: &Farm, plot: usize) -> bool {
        plot < self.plots.len()
            && self
                .plots
                .iter()
                .enumerate()
                .any(|(i, p)| p.owned && farm.touching(i, plot))
    }

    pub fn waypoint(&self, farm: &Farm, target: Vec2) -> Option<Vec2> {
        let from = self.current(farm);
        let to = self.owned_at(farm, target)?;
        if from == to || farm.touching(from, to) {
            return Some(target);
        }
        let via = farm.routes(to, |i| self.plots[i].owned)[from]?;
        Some(farm.plots[via].center)
    }

    pub(super) fn walk(&mut self, farm: &Farm, plot: usize, target: Vec2, dt: f32) {
        let next = self.joe.move_towards(target, farm.speed * dt);
        if farm.contains(plot, next)
            || self
                .owned_at(farm, next)
                .is_some_and(|to| farm.touching(plot, to))
        {
            self.joe = next;
        } else {
            // Slide along an unowned edge when steering diagonally into it.
            let center = farm.plots[plot].center;
            let half = farm.size * 0.5;
            self.joe = next.clamp(center - half, center + half);
        }
    }
}
