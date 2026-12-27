//! Runtime generators for the valley. Positions on the ground use X/Z, local
//! model offsets use X/Y/Z. Sizes describe diameters, except for tube radii.
mod farmstead;
mod river;
mod vegetation;

use crate::{
    game::{Game, Motion, field},
    geo::Scene,
    level::scene,
    models,
};
use anyhow::{Context, Result, ensure};
use glam::{Vec2, Vec3};
use serde::{Deserialize, de::DeserializeOwned};
use std::{f32::consts::TAU, sync::OnceLock};

pub use vegetation::flower;

struct Valley {
    vegetation: vegetation::Vegetation,
    river: river::River,
    farm: farmstead::Farmstead,
}

static VALLEY: OnceLock<Valley> = OnceLock::new();

pub fn init() -> Result<()> {
    if VALLEY.get().is_none() {
        let valley = Valley {
            vegetation: load("valley/vegetation.json", vegetation::Vegetation::validate)?,
            river: load("valley/river.json", river::River::validate)?,
            farm: load("valley/farm.json", farmstead::Farmstead::validate)?,
        };
        let _ = VALLEY.set(valley);
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File<T> {
    version: u8,
    units: String,
    axes: String,
    time: String,
    angles: String,
    data: T,
}

fn load<T: DeserializeOwned>(path: &'static str, validate: fn(&T) -> Result<()>) -> Result<T> {
    let file: File<T> = crate::assets::load(path)?;
    ensure!(
        file.version == 1
            && file.units == "m"
            && file.axes == "X,Y up,Z"
            && file.time == "s"
            && file.angles == "rad",
        "{path}: ungültige Version, Achsen oder Einheiten"
    );
    validate(&file.data).context(path)?;
    Ok(file.data)
}

#[derive(Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
struct Color(u32);

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(s: String) -> Result<Self, String> {
        let hex = s
            .strip_prefix('#')
            .filter(|v| v.len() == 6 && v.bytes().all(|c| c.is_ascii_hexdigit()));
        hex.and_then(|v| u32::from_str_radix(v, 16).ok())
            .map(Self)
            .ok_or_else(|| format!("Ungültige RGB-Farbe {s:?}"))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Shape {
    offset: Vec3,
    size: Vec3,
    color: Color,
}

impl Shape {
    fn valid(&self) -> bool {
        self.size.min_element() > 0.
    }
    fn ball(&self, s: &mut Scene, origin: Vec3) {
        s.ball(
            (origin + self.offset).into(),
            self.size.into(),
            self.color.0,
        );
    }
    fn cube(&self, s: &mut Scene, origin: Vec3) {
        s.cube(
            (origin + self.offset).into(),
            self.size.into(),
            self.color.0,
        );
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tube {
    from: Vec3,
    to: Vec3,
    radii: [f32; 2],
    color: Color,
}

impl Tube {
    fn valid(&self) -> bool {
        self.from != self.to && self.radii[0] > 0. && self.radii[1] >= 0.
    }
    fn draw(&self, s: &mut Scene, origin: Vec3) {
        s.tube(
            (origin + self.from).into(),
            (origin + self.to).into(),
            self.radii[0],
            self.radii[1],
            self.color.0,
        );
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Shadow {
    offset: Vec2,
    size: Vec2,
}

fn on_ground(p: Vec2) -> Vec3 {
    Vec3::X * p.x + Vec3::Z * p.y
}

struct Random(u32);
impl Random {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
}

pub fn compose(s: &mut Scene, g: &Game, m: &Motion, t: f32, effects: &[crate::bazaar::Transfer]) {
    let v = VALLEY.get().expect("world::init");
    s.clear();
    s.time = t;
    s.ground();
    let mut random = v.vegetation.draw(s);
    v.river.draw(s, t);
    v.farm.draw(s, g, m, t, &mut random);
    crate::bazaar::draw(s, g, m, t, effects);
}
