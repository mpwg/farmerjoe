//! Vector drawings use a centre origin and downwards-positive local Y.
use crate::{assets, hud::Canvas};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use serde::Deserialize;
use std::collections::BTreeMap;

macro_rules! icons {
    ($($id:ident),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
        pub enum Icon { $($id),+ }
        impl Icon {
            const ALL: &[Icon] = &[$(Self::$id),+];
        }
    };
}

icons! {
    Coin, Sun, Glass, Book, Map, Bag, Home, Flower, Butterfly, Fox, Seed,
    Wheat, Carrot, Cabbage, Flour, Bread, Milk, Egg, Cow, Hen, Mill, Shop,
    Bed, Worker, Order, Check, Cross, Plus, Arrow, Lock, Sound, Mute,
    Waterfall, Shovel, Basket, Star, Back, Import, Export, Tomato,
    LevelStar, Guide, Pin, AlbumPage, ValleyMap, GateMath, Crystal, Lens, Balloons,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
pub struct Color(pub u32);

impl TryFrom<String> for Color {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self> {
        let hex = value
            .strip_prefix('#')
            .filter(|v| v.len() == 6 && v.bytes().all(|b| b.is_ascii_hexdigit()))
            .with_context(|| format!("Farbe {value}, erwartet #RRGGBB"))?;
        Ok(Self(u32::from_str_radix(hex, 16)?))
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum Layer {
    Dot {
        center: Vec2,
        radius: f32,
        color: Color,
    },
    Line {
        start: Vec2,
        end: Vec2,
        width: f32,
        color: Color,
    },
    Rect {
        center: Vec2,
        size: Vec2,
        radius: f32,
        color: Color,
    },
    Polygon {
        points: Vec<Vec2>,
        color: Color,
    },
}

impl Layer {
    fn valid(&self, extent: f32) -> bool {
        let point = |p: &Vec2| p.is_finite() && p.abs().max_element() <= extent;
        let length = |n: f32| n > 0. && n <= extent;
        match self {
            Self::Dot { center, radius, .. } => point(center) && length(*radius),
            Self::Line {
                start, end, width, ..
            } => point(start) && point(end) && length(*width),
            Self::Rect {
                center,
                size,
                radius,
                ..
            } => {
                point(center)
                    && point(size)
                    && size.min_element() > 0.
                    && (0.0..=extent).contains(radius)
            }
            Self::Polygon { points, .. } => points.len() >= 3 && points.iter().all(point),
        }
    }

    fn draw(&self, c: &mut Canvas, origin: Vec2, scale: f32) {
        let at = |p: Vec2| origin + p * scale;
        match *self {
            Self::Dot {
                center,
                radius,
                color,
            } => c.dot(at(center), radius * scale, color),
            Self::Line {
                start,
                end,
                width,
                color,
            } => c.line(at(start), at(end), width * scale, color),
            Self::Rect {
                center,
                size,
                radius,
                color,
            } => c.rect(at(center), size * scale, radius * scale, color),
            Self::Polygon { ref points, color } => c.poly(points, origin, scale, color),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Atlas {
    version: u32,
    units: String,
    design_size: f32,
    pictures: BTreeMap<Icon, Vec<Layer>>,
}

impl Atlas {
    pub fn load() -> Result<Self> {
        let file = "ui/icons.json";
        let atlas: Self = assets::load(file)?;
        atlas.validate().context(file)?;
        Ok(atlas)
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            self.version == 1 && self.units == "local_points",
            "version / units"
        );
        ensure!(
            self.design_size.is_finite() && self.design_size > 0.,
            "design_size"
        );
        for id in Icon::ALL {
            let layers = self
                .pictures
                .get(id)
                .with_context(|| format!("Bild {id:?} fehlt"))?;
            ensure!(!layers.is_empty(), "Bild {id:?} ist leer");
            for (i, layer) in layers.iter().enumerate() {
                ensure!(
                    layer.valid(self.design_size * 16.),
                    "Bild {id:?}, Ebene {i}"
                );
            }
        }
        Ok(())
    }

    pub fn icon(&self, c: &mut Canvas, id: Icon, at: Vec2, size: f32) {
        let scale = size / self.design_size;
        for layer in &self.pictures[&id] {
            layer.draw(c, at, scale);
        }
    }

    pub fn decoration(&self, c: &mut Canvas, id: Icon, at: Vec2) {
        self.icon(c, id, at, self.design_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_picture_names_the_reference() {
        let mut atlas = Atlas::load().unwrap();
        atlas.pictures.remove(&Icon::Tomato);
        assert!(atlas.validate().unwrap_err().to_string().contains("Tomato"));
    }
}
