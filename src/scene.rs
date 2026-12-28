// SPDX-License-Identifier: AGPL-3.0-or-later
//! All lengths are world units unless they describe a fraction of a parent sprite.
//! Positive Y points down, both on the ground and in physical window pixels.
mod joe;
mod paint;
use self::joe::{Joe, JoeAnimation};
use crate::{
    draw::{Canvas, Color},
    game::{Farm, Game},
};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use serde::Deserialize;
use std::collections::VecDeque;

#[derive(Clone, Copy)]
pub struct Camera {
    pub center: Vec2,
    pub size: Vec2,
    pub unit: f32,
}
impl Camera {
    pub fn to_screen(self, at: Vec2) -> Vec2 {
        (at - self.center) * self.unit + self.size * 0.5
    }
    pub fn to_world(self, at: Vec2) -> Vec2 {
        (at - self.size * 0.5) / self.unit + self.center
    }
}

#[derive(Deserialize)]
struct Prop(String, Vec2, Vec2);
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fence {
    size: Vec2,
    inset: f32,
    gap: f32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Walk {
    bobs_per_second: f32,
    height: f32,
    sway: f32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    version: u8,
    units: String,
    viewport: Vec2,
    overview_margin: f32,
    closeup: f32,
    pub route_spacing: f32,
    route_dot: f32,
    pub stick_dead_zone: f32,
    grass_tile: f32,
    grass_tint: Color,
    meadow_tint: Color,
    grove_spacing: f32,
    grove: Vec<Prop>,
    boundary_tint: Color,
    field_rim: Color,
    furrow: Color,
    shadow: Color,
    footprint: Vec2,
    walk: Walk,
    joe: Joe,
    worker: Vec2,
    buyer: Vec2,
    queue: [Vec2; 5],
    speech: Vec2,
    speech_lift: f32,
    shed: Vec2,
    stand: Vec2,
    well: Vec2,
    badge: Vec2,
    supply_label: f32,
    field_label: f32,
    crop: Vec2,
    plant_lift: f32,
    road_tile: f32,
    roads: Vec<[Vec2; 2]>,
    fence: Fence,
    border: Vec<Prop>,
    props: Vec<Prop>,
}
#[derive(Default)]
pub struct Animation {
    joe: JoeAnimation,
    pub sales: Vec<Sale>,
    pub workers: Vec<[f32; 4]>,
    last: Vec<(u64, [Option<crate::game::Worker>; 4])>,
}
impl Animation {
    pub fn from_game(game: &Game) -> Self {
        let mut animation = Self::default();
        animation.sync(game);
        animation
    }
    pub fn sync(&mut self, game: &Game) {
        self.sales.clear();
        self.workers = vec![[0.; 4]; game.plots.len()];
        self.last = game.plots.iter().map(|p| (p.sold, p.workers)).collect();
    }
    pub fn stop_joe(&mut self) {
        self.joe.stop();
    }
    pub fn advance(&mut self, game: &Game, farm: &Farm, scene: &Scene, delta: Vec2, dt: f32) {
        self.joe.advance(&scene.joe, delta, farm.speed, dt);
        self.sales.retain_mut(|a| {
            a.age += dt;
            a.age < 1.6
        });
        for (i, p) in game.plots.iter().enumerate() {
            let (sold, people) = &mut self.last[i];
            if p.sold > *sold {
                self.sales.push(Sale {
                    pos: farm.stand(i),
                    value: (p.sold - *sold).saturating_mul(farm.plots[i].value),
                    age: 0.,
                });
            }
            *sold = p.sold;
            for (j, prev) in people.iter_mut().enumerate() {
                let t = &mut self.workers[i][j];
                *t = if p.workers[j] != *prev { *t + dt } else { 0. };
                *prev = p.workers[j];
            }
        }
    }
}
pub struct Frame<'a> {
    pub path: &'a VecDeque<Vec2>,
    pub animation: &'a Animation,
    pub blend: f32,
}

pub struct Sale {
    pub pos: Vec2,
    pub value: u64,
    pub age: f32,
}

impl Scene {
    fn station_badge(&self, pos: Vec2, size: Vec2, stock: bool) -> (Vec2, Vec2) {
        let center = pos + Vec2::Y * size.y * self.supply_label * 0.5;
        let bounds = if stock {
            self.badge
        } else {
            Vec2::splat(self.badge.y * 1.33)
        };
        (center, bounds)
    }

    pub fn destination(&self, f: &Farm, i: usize, at: Vec2) -> Vec2 {
        for (pos, size, stock) in [
            (f.seeds(i), self.shed, false),
            (f.well(i), self.well, false),
            (f.stand(i), self.stand, true),
        ] {
            let (badge, bounds) = self.station_badge(pos, size, stock);
            if (at - badge).abs().cmple(bounds * 0.5).all() {
                return pos;
            }
        }
        at
    }

    pub fn new(bytes: &[u8], farm: &Farm, canvas: &Canvas) -> Result<Self> {
        let scene: Self = serde_json::from_slice(bytes).context("scene.json")?;
        scene.validate(farm, canvas).context("scene.json")?;
        Ok(scene)
    }
    fn validate(&self, farm: &Farm, canvas: &Canvas) -> Result<()> {
        ensure!(
            self.version == 1 && self.units == "world",
            "Ungültige Version oder Einheit"
        );
        let positive = |n: f32| n.is_finite() && n > 0.;
        let valid = |v: Vec2| v.is_finite() && positive(v.min_element());
        ensure!(
            self.overview_margin >= 1. && self.closeup >= 1. && valid(self.viewport),
            "Kamera"
        );
        ensure!(
            (0.0..1.0).contains(&self.stick_dead_zone)
                && positive(self.route_spacing)
                && positive(self.route_dot),
            "Steuerung"
        );
        for (name, v) in [
            ("worker", self.worker),
            ("buyer", self.buyer),
            ("stand", self.stand),
            ("well", self.well),
            ("shed", self.shed),
            ("footprint", self.footprint),
            ("crop", self.crop),
            ("badge", self.badge),
            ("speech", self.speech),
            ("fence", self.fence.size),
        ] {
            ensure!(valid(v), "Größe von {name}");
        }
        let local = |v: Vec2| v.abs().cmple(farm.size * 0.5).all();
        ensure!(
            self.grass_tile >= farm.tile
                && self.grove_spacing >= farm.tile
                && self.road_tile >= farm.reach * 0.25
                && self.fence.size.x >= farm.reach * 0.25
                && positive(self.fence.inset)
                && self.fence.gap < farm.size.min_element()
                && positive(self.fence.gap),
            "Kacheln oder Zaun"
        );
        ensure!(
            positive(self.walk.bobs_per_second)
                && positive(self.walk.height)
                && positive(self.walk.sway),
            "Laufanimation"
        );
        self.joe.validate(canvas)?;
        ensure!(
            positive(self.speech_lift)
                && positive(self.supply_label)
                && positive(self.field_label)
                && positive(self.plant_lift),
            "Beschriftung"
        );
        for (i, p) in self.queue.iter().enumerate() {
            ensure!(
                local(farm.stand(0) - farm.plots[0].center + *p),
                "Warteplatz {i}"
            );
        }
        for (i, road) in self.roads.iter().enumerate() {
            ensure!(road.iter().all(|p| local(*p)), "Weg {i}");
        }
        for Prop(id, at, size) in self.props.iter().chain(&self.border).chain(&self.grove) {
            ensure!(
                canvas.has(id) && local(*at) && valid(*size),
                "Objekt {id} bei {at}"
            );
        }
        for id in [
            "grass", "sand", "fence", "sign", "shed", "well", "stand", "bare", "plowed", "moist",
            "sprout", "shoots", "bucket", "seed", "coin", "hoe", "basket", "bag", "map", "worker",
            "buyer1", "buyer2", "hat",
        ] {
            ensure!(canvas.has(id), "Grafik {id} fehlt in art.json");
        }
        for lot in &farm.plots {
            ensure!(
                canvas.has(&lot.id) && canvas.has(&format!("ripe_{}", lot.id)),
                "Grafiken für {} fehlen in art.json",
                lot.id
            );
        }
        Ok(())
    }
    pub fn clamp_zoom(&self, farm: &Farm, size: Vec2, zoom: f32) -> f32 {
        // Include the furthest edge even with Joe at the opposite corner.
        let mut span = farm.size;
        for a in &farm.plots {
            for b in &farm.plots {
                span = span.max(farm.size + (a.center - b.center).abs());
            }
        }
        let base = (size / self.viewport).min_element();
        let overview = (size / (span * 2. * self.overview_margin)).min_element() / base;
        zoom.clamp(overview.min(1.), self.closeup)
    }
    pub fn camera(&self, game: &Game, size: Vec2, zoom: f32) -> Camera {
        Camera {
            center: game.joe,
            size,
            unit: (size / self.viewport).min_element() * zoom,
        }
    }
    pub fn draw(
        &self,
        canvas: &mut Canvas,
        game: &Game,
        farm: &Farm,
        camera: Camera,
        frame: Frame<'_>,
    ) {
        paint::View {
            c: canvas,
            cam: camera,
            s: self,
            f: farm,
        }
        .paint(game, frame.path, frame.animation, frame.blend)
    }
}
