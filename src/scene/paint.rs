// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;
use crate::{
    draw::WHITE,
    game::{Field, LITRES, Load},
};
use glam::vec2;
use std::f32::consts::{FRAC_PI_2, TAU};
const INK: Color = [90, 53, 28, 255];
const CREAM: Color = [255, 247, 213, 255];

pub(super) struct View<'a> {
    pub c: &'a mut Canvas,
    pub cam: Camera,
    pub s: &'a Scene,
    pub f: &'a Farm,
}
impl View<'_> {
    pub fn paint(&mut self, game: &Game, path: &VecDeque<Vec2>, anim: &Animation) {
        let s = self.s;
        let f = self.f;
        let cam = self.cam;
        let u = cam.unit;
        let half = cam.size / (2. * u);
        let start = ((cam.center - half) / s.grass_tile).floor();
        let tiles = (2. * half / s.grass_tile).ceil().as_ivec2();
        for row in 0..=tiles.y {
            for col in 0..=tiles.x {
                let at = (start + vec2(col as f32, row as f32) + 0.5) * s.grass_tile;
                self.c.paint(
                    "grass",
                    cam.to_screen(at),
                    Vec2::splat(s.grass_tile * u + 1.),
                    0.,
                    s.meadow_tint,
                );
            }
        }
        self.meadow(half);
        for (i, lot) in f.plots.iter().enumerate() {
            let tint = if game.plots[i].owned {
                s.grass_tint
            } else {
                s.boundary_tint
            };
            self.c
                .paint("grass", cam.to_screen(lot.center), f.size * u, 0., tint);
        }
        for (i, lot) in f.plots.iter().enumerate() {
            let origin = lot.center;
            if (cam.center - origin).abs().cmpgt(half + f.size).any() {
                continue;
            }
            if !game.plots[i].owned {
                if game.adjacent(f, i) {
                    self.surround(origin, false);
                    self.sprite("sign", origin, s.stand);
                    self.badge(origin, &lot.id, &lot.name, s.stand * vec2(1., 0.27), CREAM);
                    self.badge(
                        origin + Vec2::Y * s.badge.y * 1.25,
                        "coin",
                        &lot.price.to_string(),
                        s.badge * 1.5,
                        CREAM,
                    );
                }
                continue;
            }
            for &[a, b] in &s.roads {
                let n = ((b - a).length() / (s.road_tile * 0.76)).ceil().max(1.) as u32;
                for k in 0..=n {
                    let p = origin + a.lerp(b, k as f32 / n as f32);
                    self.sprite("sand", p, Vec2::splat(s.road_tile));
                }
            }
            self.surround(origin, true);
            for Prop(id, at, size) in &s.props {
                self.object(id, origin + *at, *size);
            }
            self.fields(game, i);
            self.stations(game, i);
            for (j, worker) in game.plots[i].workers.iter().enumerate() {
                if let Some(worker) = worker {
                    self.person("worker", worker.pos, s.worker, anim.workers[i][j]);
                    let item = match worker.load {
                        Load::Harvest(source, _) => &f.plots[source].id,
                        _ => ["hoe", "seed", "bucket", "basket"][j],
                    };
                    self.sprite(
                        item,
                        worker.pos + s.worker * vec2(0.39, 0.22),
                        Vec2::splat(s.worker.x * 0.65),
                    );
                }
            }
        }
        self.trail(game.joe, path);
        self.person("joe", game.joe, s.joe, anim.steps);
        let item = match game.load {
            Load::Empty => None,
            Load::Water(_) => Some("bucket"),
            Load::Seeds(..) => Some("seed"),
            Load::Harvest(source, _) => Some(f.plots[source].id.as_str()),
        };
        if let Some(id) = item {
            self.sprite(
                id,
                game.joe + s.joe * vec2(0.43, 0.24),
                Vec2::splat(s.joe.x * 0.72),
            );
        }
        for sale in &anim.sales {
            let at = sale.pos - Vec2::Y * s.stand.y * (0.5 + sale.age * 0.25);
            self.badge(
                at,
                "coin",
                &format!("+{}", sale.value),
                s.badge * 1.2,
                [255, 224, 112, 255],
            );
        }
    }
    // Sparse deterministic groves beyond the plots, stable while panning and zooming.
    fn meadow(&mut self, half: Vec2) {
        let spacing = self.s.grove_spacing;
        let lo = ((self.cam.center - half) / spacing).floor().as_ivec2();
        let hi = ((self.cam.center + half) / spacing).ceil().as_ivec2();
        for y in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                let mut seed =
                    (x as u32).wrapping_mul(73856093) ^ (y as u32).wrapping_mul(19349663);
                let mut random = || {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 8) as f32 / (1 << 24) as f32
                };
                let center = (vec2(x as f32, y as f32) + vec2(random(), random()) - 0.5) * spacing;
                let scale = 0.6 + random() * 0.8;
                let density = random();
                for (n, Prop(id, offset, size)) in self.s.grove.iter().enumerate() {
                    if density < 0.44 && n < self.s.grove.len() / 2 {
                        continue;
                    }
                    let at = center + offset * scale;
                    let size = size * scale;
                    if self.f.plots.iter().any(|lot| {
                        (at - lot.center)
                            .abs()
                            .cmplt((self.f.size + size) * 0.5)
                            .all()
                    }) {
                        continue;
                    }
                    self.c.paint(
                        id,
                        self.cam.to_screen(at),
                        size * self.cam.unit,
                        0.,
                        self.s.boundary_tint,
                    );
                }
            }
        }
    }
    fn sprite(&mut self, id: &str, p: Vec2, size: Vec2) {
        self.c
            .sprite(id, self.cam.to_screen(p), size * self.cam.unit)
    }
    fn shadow(&mut self, at: Vec2, size: Vec2) {
        self.c.disk(
            self.cam.to_screen(at + Vec2::Y * size.y * 0.31),
            self.s.footprint * size * self.cam.unit,
            self.s.shadow,
        );
    }
    fn object(&mut self, id: &str, p: Vec2, size: Vec2) {
        self.shadow(p, size);
        self.sprite(id, p, size);
    }
    fn surround(&mut self, origin: Vec2, owned: bool) {
        let s = self.s;
        let f = &s.fence;
        let half = self.f.size * 0.5;
        if owned {
            for axis in [Vec2::X, Vec2::Y] {
                let span = axis.dot(half) - f.gap * 0.5;
                let n = (span / f.size.x).ceil() as usize;
                let step = span / n as f32;
                let angle = if axis == Vec2::X { 0. } else { FRAC_PI_2 };
                for k in 0..n {
                    let d = f.gap * 0.5 + (k as f32 + 0.5) * step;
                    for sign in [-1., 1.] {
                        for side in [-1., 1.] {
                            let p =
                                origin + axis * d * sign + axis.perp() * (half - f.inset) * side;
                            self.c.paint(
                                "fence",
                                self.cam.to_screen(p),
                                vec2(step * 1.12, f.size.y) * self.cam.unit,
                                angle,
                                WHITE,
                            );
                        }
                    }
                }
            }
        }
        for Prop(id, at, size) in &s.border {
            self.object(id, origin + *at, *size);
        }
    }
    fn person(&mut self, id: &str, p: Vec2, size: Vec2, steps: f32) {
        let cycle = steps * self.s.walk.bobs_per_second * TAU;
        let bounce = cycle.sin();
        self.shadow(p, size);
        let at = p - Vec2::Y * size.y * self.s.walk.height * bounce.abs();
        self.c.paint(
            id,
            self.cam.to_screen(at),
            size * self.cam.unit,
            bounce * self.s.walk.sway,
            WHITE,
        );
    }
    fn card(&mut self, at: Vec2, size: Vec2, color: Color) {
        let p = self.cam.to_screen(at);
        let sz = size * self.cam.unit;
        for (w, ink) in [(sz.y * 0.047, INK), (0., color)] {
            let a = p - sz * 0.5 - w;
            self.c
                .rect([a.x, a.y, sz.x + 2. * w, sz.y + 2. * w], sz.y * 0.38, ink);
        }
    }
    fn badge(&mut self, at: Vec2, id: &str, label: &str, size: Vec2, bg: Color) {
        let h = size.y;
        let left = at - Vec2::X * (size.x - h) * 0.5;
        self.card(at, size, bg);
        self.sprite(id, left, Vec2::splat(h * 0.9));
        if !label.is_empty() {
            let px =
                self.cam.unit * (h * 0.86).min((size.x - h) * 0.87 / self.c.measure(label, 1.));
            self.c.text(
                label,
                self.cam.to_screen(at + Vec2::X * h * 0.42),
                px,
                INK,
                0.5,
            );
        }
    }
    fn stations(&mut self, game: &Game, i: usize) {
        let s = self.s;
        let f = self.f;
        let plot = &game.plots[i];
        let lot = &f.plots[i];
        let stand = f.stand(i);
        for (id, pos, size, item) in [
            ("shed", f.seeds(i), s.shed, "seed"),
            ("well", f.well(i), s.well, "bucket"),
            ("stand", stand, s.stand, lot.id.as_str()),
        ] {
            self.object(id, pos, size);
            let at = pos + Vec2::Y * size.y * s.supply_label * 0.5;
            if id == "stand" {
                for column in 0..plot.stock.min(3) {
                    let shelf = pos + size * vec2((column as f32 - 1.) * 0.24, 0.12);
                    self.sprite(item, shelf, size * 0.25);
                }
                self.badge(at, item, &plot.stock.to_string(), s.badge, CREAM);
            } else {
                self.badge(at, item, "", Vec2::splat(s.badge.y * 1.33), CREAM);
            }
        }
        for (j, n) in plot.customers.iter().enumerate() {
            let p = stand + s.queue[j];
            self.person(if j % 2 == 0 { "buyer1" } else { "buyer2" }, p, s.buyer, 0.);
            let at = p - Vec2::Y * s.speech_lift;
            self.c.disk(
                self.cam.to_screen(at + Vec2::Y * s.speech.y * 0.45),
                Vec2::splat(s.speech.y * 0.55 * self.cam.unit),
                INK,
            );
            self.badge(at, &lot.id, &n.to_string(), s.speech, CREAM);
        }
    }
    fn fields(&mut self, game: &Game, i: usize) {
        let s = self.s;
        let f = self.f;
        let plot = &game.plots[i];
        let tile = f.tile;
        let ripe = format!("ripe_{}", f.plots[i].id);
        for (j, state) in plot.fields.iter().enumerate() {
            let p = f.field(i, j);
            let soil = match state {
                Field::Empty => "bare",
                Field::Plowed | Field::Seeded(0) => "plowed",
                _ => "moist",
            };
            let at = self.cam.to_screen(p);
            let w = tile * self.cam.unit;
            self.c.rect(
                [at.x - w * 0.5, at.y - w * 0.5, w, w],
                w * 0.085,
                s.field_rim,
            );
            self.sprite(soil, p, Vec2::splat(tile * 0.99));
            if matches!(state, Field::Plowed) {
                for row in 0..4 {
                    let y = at.y + (row as f32 - 1.5) * w * 0.2;
                    self.c
                        .rect([at.x - w * 0.4, y, w * 0.8, w * 0.05], w * 0.025, s.furrow);
                }
            }
        }
        for (j, &state) in plot.fields.iter().enumerate() {
            let center = f.field(i, j);
            let plant = center - Vec2::Y * tile * s.plant_lift;
            let info = center + Vec2::Y * tile * s.field_label;
            match state {
                Field::Ripe => self.sprite(&ripe, plant, s.crop * tile),
                Field::Seeded(n) => {
                    self.sprite("sprout", plant, s.crop * tile * 0.54);
                    self.badge(
                        info,
                        "bucket",
                        &format!("{n}/{LITRES}"),
                        s.badge * 0.82,
                        [215, 241, 255, 255],
                    );
                }
                Field::Growing(time) => {
                    let progress = 1. - time / f.growth(i);
                    self.sprite("shoots", plant, s.crop * tile * (0.5 + progress * 0.47));
                    let size = s.badge * vec2(0.78, 0.22);
                    self.card(info, size, INK);
                    let sz = size * self.cam.unit;
                    let p = self.cam.to_screen(info) - sz * 0.5;
                    self.c.rect(
                        [p.x, p.y, sz.x * progress, sz.y],
                        sz.y * 0.5,
                        [185, 235, 65, 255],
                    );
                }
                _ => {}
            }
        }
    }
    fn trail(&mut self, mut prev: Vec2, path: &VecDeque<Vec2>) {
        let r = self.s.route_dot;
        let mut rest = r;
        for &next in path {
            let dist = prev.distance(next);
            let dir = (next - prev).normalize_or_zero();
            while rest < dist {
                let p = self.cam.to_screen(prev + dir * rest);
                let d = Vec2::splat(self.cam.unit * r);
                self.c.disk(p, d * 1.75, INK);
                self.c.disk(p, d * 1.2, CREAM);
                rest += r * 3.;
            }
            rest -= dist;
            prev = next;
        }
        if let Some(&goal) = path.back() {
            let p = self.cam.to_screen(goal);
            let d = Vec2::splat(self.cam.unit * r);
            for (scale, color) in [(4.8, INK), (4., CREAM), (2.4, [240, 134, 41, 255])] {
                self.c.disk(p, d * scale, color);
            }
        }
    }
}
