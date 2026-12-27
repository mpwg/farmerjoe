use super::*;
use crate::game::{bridge, river};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct River {
    banks: Banks,
    glints: Glints,
    cliff: Cliff,
    waterfall: Waterfall,
    bridge: Bridge,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Banks {
    samples: u16,
    start_z: f32,
    step: f32,
    rock_every: usize,
    pool_slope: f32,
    pool_extra_width: f32,
    margin: f32,
    height: f32,
    size: Vec3,
    colors: Vec<Color>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Glints {
    count: u16,
    start_z: f32,
    step: f32,
    speed: f32,
    length: f32,
    spread: f32,
    angle_step: f32,
    height: f32,
    size: Vec3,
    pulse: f32,
    pulse_rate: f32,
    pulse_step: f32,
    color: Color,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cliff {
    count: u16,
    offset_from_source: Vec2,
    step: f32,
    height: f32,
    height_wave: f32,
    height_phase: f32,
    depth_wave: f32,
    depth_phase: f32,
    base: f32,
    radii: [f32; 2],
    colors: Vec<Color>,
    moss: Shape,
    opening: [u16; 2],
    boulder: Shape,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Waterfall {
    count: u16,
    offset_from_source: Vec2,
    step: f32,
    depth_wave: f32,
    depth_phase: f32,
    start: Vec3,
    end: Vec3,
    radii: [f32; 2],
    colors: Vec<Color>,
    flow_phase: f32,
    flow_rate: f32,
    flow_distance: Vec3,
    streak: Tube,
    foam: Shape,
    foam_wave: f32,
    foam_rate: f32,
    foam_phase: f32,
    spray: Shape,
    spray_distance: Vec3,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bridge {
    planks_per_side: u8,
    step: f32,
    base: f32,
    arch: f32,
    plank_size: Vec3,
    wood: Vec<Color>,
    rail_distance: f32,
    post_offsets: Vec<f32>,
    post: Vec<Tube>,
    rail: Shape,
}

impl River {
    pub(super) fn validate(&self) -> Result<()> {
        let b = &self.banks;
        ensure!(
            b.rock_every > 0
                && b.step > 0.
                && b.pool_slope > 0.
                && b.pool_extra_width >= 0.
                && b.margin > 0.
                && b.size.min_element() > 0.
                && !b.colors.is_empty(),
            "banks"
        );
        let g = &self.glints;
        ensure!(
            g.length > 0. && g.size.min_element() > 0. && g.pulse >= 0.,
            "glints"
        );
        let c = &self.cliff;
        ensure!(
            c.step > 0.
                && c.height - c.height_wave.abs() > c.base
                && c.radii.iter().all(|r| *r > 0.)
                && !c.colors.is_empty()
                && c.moss.valid()
                && c.boulder.valid(),
            "cliff"
        );
        ensure!(
            c.opening[0] <= c.opening[1] && c.opening[1] < c.count,
            "cliff.opening"
        );
        let w = &self.waterfall;
        ensure!(
            w.step > 0.
                && w.start != w.end
                && w.radii.iter().all(|r| *r > 0.)
                && !w.colors.is_empty()
                && w.streak.valid()
                && w.foam.valid()
                && w.spray.valid(),
            "waterfall"
        );
        let b = &self.bridge;
        ensure!(
            b.planks_per_side > 0
                && b.step > 0.
                && b.plank_size.min_element() > 0.
                && !b.wood.is_empty(),
            "bridge.planks"
        );
        ensure!(
            b.rail_distance > 0.
                && !b.post_offsets.is_empty()
                && !b.post.is_empty()
                && b.post.iter().all(Tube::valid)
                && b.rail.valid(),
            "bridge.rail"
        );
        Ok(())
    }

    pub(super) fn draw(&self, s: &mut Scene, t: f32) {
        let channel = &scene().river;
        let b = &self.banks;
        for i in (0..usize::from(b.samples)).step_by(b.rock_every) {
            let z = i as f32 * b.step + b.start_z;
            let width =
                (1. - ((z - channel.pool[0]) * b.pool_slope).abs()).max(0.) * b.pool_extra_width;
            let side = if i.is_multiple_of(2) { 1. } else { -1. };
            s.ball(
                [river(z) + side * (b.margin + width), b.height, z],
                b.size.into(),
                b.colors[i % b.colors.len()].0,
            );
        }
        let g = &self.glints;
        for i in 0..g.count {
            let a = f32::from(i);
            let z = (a * g.step + t * g.speed).rem_euclid(g.length) + g.start_z;
            let x = river(z) + g.spread * (a * g.angle_step).sin();
            let mut size = g.size;
            size.x += g.pulse * (t * g.pulse_rate + a * g.pulse_step).sin().abs();
            s.ball([x, g.height, z], size.into(), g.color.0);
        }
        let source = Vec2::new(channel.curve[0], channel.pool[3]);
        self.cliff.draw(s, source);
        self.waterfall.draw(s, source, t);
        self.bridge.draw(s);
    }
}

impl Cliff {
    fn draw(&self, s: &mut Scene, source: Vec2) {
        let origin = source + self.offset_from_source;
        for i in 0..self.count {
            let a = f32::from(i);
            let x = origin.x + self.step * a;
            let h = self.height + (a * self.height_phase).sin() * self.height_wave;
            let z = origin.y + self.depth_wave * (a * self.depth_phase).cos();
            s.tube(
                [x, self.base, z],
                [x, h, z],
                self.radii[0],
                self.radii[1],
                self.colors[usize::from(i) % self.colors.len()].0,
            );
            self.moss.ball(s, Vec3::new(x, h, z));
            if !(self.opening[0]..=self.opening[1]).contains(&i) {
                self.boulder.ball(s, on_ground(Vec2::new(x, z)));
            }
        }
    }
}

impl Waterfall {
    fn draw(&self, s: &mut Scene, source: Vec2, t: f32) {
        let origin = source + self.offset_from_source;
        for i in 0..self.count {
            let a = f32::from(i);
            let p = on_ground(Vec2::new(
                origin.x + a * self.step,
                origin.y + (a * self.depth_phase).cos() * self.depth_wave,
            ));
            s.tube(
                (p + self.start).into(),
                (p + self.end).into(),
                self.radii[0],
                self.radii[1],
                self.colors[usize::from(i) % self.colors.len()].0,
            );
            let f = (a * self.flow_phase + t * self.flow_rate).fract();
            self.streak.draw(s, p + self.flow_distance * f);
            let wave = self.foam_wave * (t * self.foam_rate + a * self.foam_phase).sin();
            self.foam.ball(s, p + Vec3::Z * wave);
            self.spray.ball(s, p + self.spray_distance * f);
        }
    }
}

impl Bridge {
    fn draw(&self, s: &mut Scene) {
        let z = bridge();
        let cx = river(z);
        let half = i32::from(self.planks_per_side);
        for i in -half..=half {
            let u = i as f32;
            let height = self.base + self.arch * (1. - (u / half as f32).powi(2));
            s.cube(
                [cx + self.step * u, height, z],
                self.plank_size.into(),
                self.wood[i.unsigned_abs() as usize % self.wood.len()].0,
            );
        }
        for side in [-1., 1.] {
            let row = on_ground(Vec2::new(cx, z + side * self.rail_distance));
            for &offset in &self.post_offsets {
                let p = row + Vec3::X * offset;
                for part in &self.post {
                    part.draw(s, p);
                }
            }
            self.rail.cube(s, row);
        }
    }
}

#[test]
fn bridge_requires_positive_plank_dimensions() -> Result<()> {
    let mut river = load("valley/river.json", River::validate)?;
    river.bridge.plank_size.x = -river.bridge.plank_size.x;
    assert!(
        river
            .validate()
            .unwrap_err()
            .to_string()
            .contains("bridge.planks")
    );
    Ok(())
}
