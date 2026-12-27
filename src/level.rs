//! Positions and bounds in the same XZ coordinate system as the GPU.
use crate::assets;
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize, Clone, Copy)]
pub struct Bounds(pub Vec2, pub Vec2);
impl Bounds {
    pub fn contains(self, v: Vec2) -> bool {
        v.cmpge(self.0).all() && v.cmple(self.1).all()
    }
    fn ordered(self) -> bool {
        self.0.cmplt(self.1).all()
    }
}
#[derive(Deserialize)]
pub struct Scene {
    pub version: u32,
    pub units: String,
    pub axes: String,
    pub id: String,
    pub spawn: Vec2,
    pub heading: f32,
    pub speed: f32,
    pub bounds: Bounds,
    pub grid: f32,
    pub buildings: [Building; 5],
    pub field_origin: Vec2,
    pub field_step: Vec2,
    pub field_columns: usize,
    pub cow: Vec2,
    pub fox: Vec2,
    pub rock: Vec2,
    pub flower: Vec2,
    pub garden: Vec2,
    pub relic: Vec2,
    pub relic_home: Vec2,
    pub lene: Vec2,
    pub waterfall_arrival: Vec2,
    pub discover_beyond: Vec2,
    pub river: River,
    pub blocking: Blocking,
    pub approach: Approach,
    pub pick: Pick,
    pub market: MarketLayout,
    pub view: View,
}
#[derive(Deserialize)]
pub struct Building {
    pub id: String,
    pub pos: Vec2,
    pub model: u8,
}
#[derive(Deserialize)]
pub struct River {
    pub curve: [f32; 4],
    pub pool: [f32; 4],
    pub bridge: f32,
    pub crossing_radius: f32,
    pub bank: f32,
    pub cliff: [f32; 3],
}
#[derive(Deserialize)]
pub struct Blocking {
    pub house: Vec2,
    pub rock: f32,
    pub cow: f32,
}
#[derive(Deserialize)]
pub struct Approach {
    pub house: Vec2,
    pub cow: Vec2,
    pub fox: Vec2,
    pub plot: Vec2,
    pub find: Vec2,
    pub reach: f32,
}
#[derive(Deserialize)]
pub struct Pick {
    pub minimum: f32,
    pub house: [f32; 3],
    pub plot: [f32; 3],
    pub cow: [f32; 3],
    pub hen: [f32; 3],
    pub fox: [f32; 3],
    pub garden: [f32; 3],
    pub planted: [f32; 3],
    pub flower: [f32; 3],
    pub relic: [f32; 3],
    pub rock: [f32; 3],
    pub lene: [f32; 2],
}
#[derive(Deserialize)]
pub struct MarketLayout {
    pub coop: Coop,
    pub counter: Counter,
    pub pads: [Vec2; 2],
    pub pad_approach: Vec2,
    pub pad_reach: f32,
    pub pad_pick: f32,
}
#[derive(Deserialize)]
pub struct Coop {
    pub model: String,
    pub pos: Vec2,
    pub block: Bounds,
    pub approach: Vec2,
    pub reach: f32,
    pub pick: Vec2,
    pub face: [f32; 3],
    pub hens: [Vec2; 3],
}
#[derive(Deserialize)]
pub struct Counter {
    pub model: String,
    pub pos: Vec2,
    pub block: Bounds,
    pub approach: Vec2,
    pub reach: Bounds,
    pub pick: Bounds,
    pub height: f32,
    pub till: Vec2,
    pub cash_radius: f32,
    pub cash_edge: f32,
    pub lanes: [f32; 4],
}
#[derive(Deserialize)]
pub struct View {
    pub right: Vec2,
    pub slope: f32,
    pub width: f32,
    pub zoom: [f32; 2],
    pub limits: Vec2,
    pub focus: f32,
    pub lag: f32,
    pub canvas: Vec2,
    pub window: Vec2,
    pub small: Vec2,
    pub minimum: Vec2,
    pub drag_threshold: f32,
    pub light: [f32; 4],
    pub ground: [f32; 4],
    pub roads: [[f32; 4]; 5],
    pub radii: [f32; 5],
}
impl View {
    pub fn back(&self) -> Vec2 {
        self.right.perp()
    }
    pub fn rise(&self) -> f32 {
        (1. - self.slope * self.slope).sqrt()
    }
}
impl Scene {
    pub fn walkable(&self, p: Vec2) -> bool {
        let r = &self.river;
        let [cx, cz, half] = r.cliff;
        let [center, amp, frequency, _] = r.curve;
        self.bounds.contains(p)
            && ((p.y - r.bridge).abs() <= r.crossing_radius
                || (p.x - center - amp * (frequency * p.y).sin()).abs() >= r.bank)
            && (p.y >= cz || (p.x - cx).abs() >= half)
            && !self.market.coop.block.contains(p - self.market.coop.pos)
            && !self
                .market
                .counter
                .block
                .contains(p - self.market.counter.pos)
            && p.distance(self.rock) >= self.blocking.rock
            && p.distance(self.cow) >= self.blocking.cow
            && !self
                .buildings
                .iter()
                .any(|b| (p - b.pos).abs().cmplt(self.blocking.house).all())
    }
    fn validate(&self) -> Result<()> {
        ensure!(
            self.version == 1
                && self.units == "m"
                && self.axes == "X,Y up,Z"
                && !self.id.is_empty(),
            "version, units, axes, id"
        );
        let v = &self.view;
        ensure!(
            v.slope > 0.
                && v.slope < 1.
                && v.right.is_normalized()
                && v.lag > 0.
                && v.zoom[0] > 0.
                && (v.zoom[0]..=v.zoom[1]).contains(&v.width)
                && v.light[1] > 0.
                && (0.0..=1.0).contains(&v.light[3]),
            "view"
        );
        for a in [
            v.window,
            v.small,
            v.minimum,
            v.limits,
            v.canvas,
            self.blocking.house,
            self.field_step,
        ] {
            ensure!(a.min_element() > 0., "invalid extent {a}");
        }
        ensure!(
            self.bounds.ordered()
                && self.grid > 0.
                && ((self.bounds.1 - self.bounds.0) / self.grid).max_element() < 512.
                && self.speed > 0.
                && self.field_columns > 0,
            "navigation"
        );
        let m = &self.market;
        ensure!(
            m.coop.block.ordered()
                && m.coop.reach > 0.
                && m.counter.block.ordered()
                && m.counter.pick.ordered()
                && m.counter.reach.ordered()
                && m.pad_pick > 0.
                && m.pad_reach > 0.,
            "market"
        );
        for (i, key) in ["home", "mill", "bakery", "trade", "barn"]
            .iter()
            .enumerate()
        {
            let b = &self.buildings[i];
            ensure!(
                b.id == *key && b.model < 5 && self.bounds.contains(b.pos),
                "buildings[{i}] {key}"
            );
        }
        for (name, p) in [
            ("spawn", self.spawn),
            ("waterfall_arrival", self.waterfall_arrival),
            ("coop", m.coop.pos + m.coop.approach),
            ("counter", m.counter.pos + m.counter.approach),
            ("till", m.counter.pos + m.counter.till + m.counter.approach),
            ("flower", self.flower + self.approach.find),
            ("fox", self.fox + self.approach.fox),
            ("garden", self.garden + self.approach.find),
            ("relic", self.relic + self.approach.find),
        ] {
            ensure!(self.walkable(p), "blocked {name} at {p}");
        }
        for (i, p) in m.pads.iter().enumerate() {
            ensure!(self.walkable(*p + m.pad_approach), "pad[{i}]");
        }
        Ok(())
    }
}
static DATA: OnceLock<Scene> = OnceLock::new();
fn load() -> Result<Scene> {
    let s: Scene = assets::load("valley.json")?;
    s.validate().context("valley.json")?;
    Ok(s)
}
pub fn init() -> Result<()> {
    if DATA.get().is_none() {
        let _ = DATA.set(load()?);
    }
    Ok(())
}
pub fn scene() -> &'static Scene {
    DATA.get_or_init(|| load().expect("valley.json"))
}
pub fn view() -> &'static View {
    &scene().view
}
pub fn market() -> &'static MarketLayout {
    &scene().market
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detect_blocked_spawn() {
        let mut data = load().unwrap();
        data.spawn = data.market.counter.pos;
        assert!(data.validate().unwrap_err().to_string().contains("spawn"));
    }
}
