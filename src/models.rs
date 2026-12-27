//! Low-poly models share the valley's unit meshes. Positions are local metres,
//! either a point in the model or [joint name, offset in that joint's frame].
//! A tube's endpoints can follow different joints, e.g. the knee and the ankle.

mod animation;

use crate::{assets, geo::Scene};
use animation::{Blink, JointSpec, Pose, Rig, Track};
use anyhow::{Context, Result, ensure};
use glam::{EulerRot, Mat3, Vec2, Vec3};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    f32::consts::PI,
    sync::OnceLock,
};

const INDEX: &str = "models/index.json";
static MODELS: OnceLock<Library> = OnceLock::new();

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    id: String,
    path: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    version: u32,
    axes: String,
    angles: String,
    time: String,
    staff: [String; 8],
    customers: [String; 6],
    buildings: [Reference; 5],
    cow: Reference,
    hen: Reference,
    fox: Reference,
    farmer: Reference,
    carrier: Reference,
    customer: Reference,
}

struct Library {
    buildings: Vec<Model>,
    cow: Model,
    hen: Model,
    fox: Model,
    farmer: Model,
    carrier: Model,
    customer: Model,
}

impl Library {
    fn load() -> Result<Self> {
        let index: Index = assets::load(INDEX)?;
        ensure!(
            index.version == 1
                && index.axes == "X,Y up,Z"
                && index.angles == "rad"
                && index.time == "s",
            "{INDEX}: Ungültige Version, Achsen oder Einheiten"
        );
        let mut ids = BTreeSet::new();
        let mut load = |Reference { id, path }: Reference, styles: &[String]| -> Result<_> {
            ensure!(
                !id.is_empty() && ids.insert(id.clone()),
                "{INDEX}: Doppelte oder leere Modellkennung {id}"
            );
            let file =
                assets::load::<ModelFile>(&path).with_context(|| format!("{INDEX}: {id}"))?;
            file.compile(&id, styles)
                .with_context(|| format!("{path}: {id}"))
        };
        Ok(Self {
            buildings: index
                .buildings
                .into_iter()
                .map(|building| load(building, &[]))
                .collect::<Result<_>>()?,
            cow: load(index.cow, &[])?,
            hen: load(index.hen, &[])?,
            fox: load(index.fox, &[])?,
            farmer: load(index.farmer, &index.staff)?,
            carrier: load(index.carrier, &index.staff)?,
            customer: load(index.customer, &index.customers)?,
        })
    }
}

pub fn init() -> Result<()> {
    if MODELS.get().is_none() {
        let _ = MODELS.set(Library::load()?);
    }
    Ok(())
}

fn library() -> &'static Library {
    MODELS.get_or_init(|| Library::load().expect(INDEX))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelFile {
    id: String,
    version: u32,
    units: String,
    heading: f32,
    materials: BTreeMap<String, String>,
    #[serde(default)]
    styles: Vec<Style>,
    #[serde(default)]
    tracks: BTreeMap<String, Track>,
    #[serde(default)]
    joints: BTreeMap<String, JointSpec>,
    blink: Option<Blink<String>>,
    smoke: Option<Smoke>,
    parts: Vec<PartSpec>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Style {
    id: String,
    materials: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct PartSpec {
    #[serde(default)]
    styles: Vec<String>,
    eyes: Option<Eyes>,
    #[serde(flatten)]
    shape: Shape,
}

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Eyes {
    Open,
    Closed,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Location {
    Local(Vec3),
    Joint(String, Vec3),
}

#[derive(Deserialize)]
#[serde(tag = "shape", rename_all = "snake_case", deny_unknown_fields)]
enum Shape {
    Shadow {
        at: Location,
        extent: Vec2,
    },
    Ball {
        at: Location,
        size: Vec3,
        material: String,
        #[serde(default)]
        billboard: Vec3,
    },
    Box {
        at: Location,
        size: Vec3,
        material: String,
        #[serde(default)]
        angles: Vec3,
    },
    Tube {
        from: Location,
        to: Location,
        radii: Vec2,
        material: String,
    },
    Triangle {
        a: Location,
        b: Location,
        c: Location,
        material: String,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Smoke {
    origin: Vec3,
    drift: Vec3,
    rate: f32,
    count: u8,
    diameter: f32,
    cutoff: f32,
    material: String,
}

#[derive(Clone, Copy, PartialEq)]
struct Point {
    joint: usize,
    local: Vec3,
}

enum Geometry {
    Shadow(Point, Vec2),
    Ball(Point, Vec3, u32, Vec3),
    Box(Point, Mat3, u32),
    Tube(Point, Point, Vec2, u32),
    Triangle(Point, Point, Point, u32),
}

struct Part {
    eyes: Option<Eyes>,
    shape: Geometry,
}

struct Model {
    heading: f32,
    rig: Rig,
    styles: Vec<Vec<Part>>,
    smoke: Option<(Smoke, u32)>,
}

type Palette = BTreeMap<String, u32>;

fn palette(materials: BTreeMap<String, String>) -> Result<Palette> {
    materials
        .into_iter()
        .map(|(name, code)| {
            ensure!(
                !name.is_empty()
                    && code.starts_with('#')
                    && code.len() == 7
                    && code[1..].bytes().all(|b| b.is_ascii_hexdigit()),
                "Material {name}: ungültige RGB-Farbe {code}"
            );
            Ok((name, u32::from_str_radix(&code[1..], 16)?))
        })
        .collect()
}

fn color(materials: &Palette, name: &str) -> Result<u32> {
    materials
        .get(name)
        .copied()
        .with_context(|| format!("Unbekanntes Material {name}"))
}

impl ModelFile {
    fn compile(mut self, id: &str, order: &[String]) -> Result<Model> {
        ensure!(
            self.version == 1 && self.units == "m" && self.id == id,
            "Ungültige Kennung, Version oder Einheit"
        );
        ensure!(self.heading.is_finite(), "Ungültige Ausrichtung");
        let materials = palette(self.materials)?;
        if self.styles.is_empty() {
            self.styles.push(Style {
                id: self.id,
                materials: BTreeMap::new(),
            });
        }
        let mut ids = BTreeSet::new();
        for style in &self.styles {
            ensure!(
                !style.id.is_empty() && ids.insert(&style.id),
                "Doppelte oder leere Variante {}",
                style.id
            );
        }
        for (i, part) in self.parts.iter().enumerate() {
            for name in &part.styles {
                ensure!(ids.contains(name), "Teil {i}: unbekannte Variante {name}");
            }
            ensure!(
                part.eyes.is_none() || self.blink.is_some(),
                "Teil {i}: fehlende Augenanimation"
            );
        }
        let mut variants = BTreeMap::new();
        for style in self.styles {
            let mut colors = materials.clone();
            colors.extend(palette(style.materials)?);
            let mut parts = Vec::new();
            for (i, part) in self.parts.iter().enumerate() {
                if part.styles.is_empty() || part.styles.contains(&style.id) {
                    let shape = part
                        .shape
                        .bind(&self.joints, &colors)
                        .with_context(|| format!("Variante {}, Teil {i}", style.id))?;
                    parts.push(Part {
                        eyes: part.eyes,
                        shape,
                    });
                }
            }
            ensure!(!parts.is_empty(), "Leere Variante {}", style.id);
            variants.insert(style.id, parts);
        }
        // Gameplay refers to slots. Only the index decides which appearance
        // fills a slot, so reordering style definitions never changes a save.
        let styles = if order.is_empty() {
            ensure!(variants.len() == 1, "Erwartet genau eine Variante");
            variants.into_values().collect()
        } else {
            order
                .iter()
                .map(|name| {
                    variants.remove(name).with_context(|| {
                        format!("{INDEX}: unbekannte oder doppelte Variante {name}")
                    })
                })
                .collect::<Result<_>>()?
        };
        let smoke = if let Some(s) = self.smoke {
            ensure!(
                s.origin.is_finite()
                    && s.drift.is_finite()
                    && s.count > 0
                    && s.rate.is_finite()
                    && s.rate > 0.
                    && s.diameter.is_finite()
                    && (0. ..s.diameter).contains(&s.cutoff),
                "Ungültige Rauchparameter"
            );
            let paint = color(&materials, &s.material)?;
            Some((s, paint))
        } else {
            None
        };
        let rig = Rig::compile(self.tracks, self.joints, self.blink)?;
        Ok(Model {
            heading: self.heading,
            rig,
            styles,
            smoke,
        })
    }
}

impl Shape {
    fn bind(&self, joints: &BTreeMap<String, JointSpec>, colors: &Palette) -> Result<Geometry> {
        let point = |p: &Location| -> Result<Point> {
            let (joint, local) = match p {
                Location::Local(local) => (0, *local),
                Location::Joint(name, local) => {
                    let index = joints
                        .keys()
                        .position(|k| k == name)
                        .with_context(|| format!("Unbekanntes Gelenk {name}"))?;
                    (index + 1, *local)
                }
            };
            ensure!(local.is_finite(), "Ungültige Position {local}");
            Ok(Point { joint, local })
        };
        Ok(match self {
            Self::Shadow { at, extent } => {
                ensure!(
                    extent.is_finite() && extent.min_element() > 0.,
                    "Ungültige Schattenfläche"
                );
                Geometry::Shadow(point(at)?, *extent)
            }
            Self::Ball {
                at,
                size,
                material,
                billboard,
            } => {
                ensure!(
                    size.is_finite() && size.min_element() > 0. && billboard.is_finite(),
                    "Ungültige Kugel"
                );
                Geometry::Ball(point(at)?, *size, color(colors, material)?, *billboard)
            }
            Self::Box {
                at,
                size,
                material,
                angles,
            } => {
                ensure!(
                    size.is_finite() && size.min_element() > 0. && angles.is_finite(),
                    "Ungültiger Quader"
                );
                let rotation = Mat3::from_euler(EulerRot::XYZ, angles.x, angles.y, angles.z);
                Geometry::Box(
                    point(at)?,
                    rotation * Mat3::from_diagonal(*size),
                    color(colors, material)?,
                )
            }
            Self::Tube {
                from,
                to,
                radii,
                material,
            } => {
                let (from, to) = (point(from)?, point(to)?);
                ensure!(
                    from != to && radii.is_finite() && radii.x > 0. && radii.y >= 0.,
                    "Ungültiger Kegelstumpf"
                );
                Geometry::Tube(from, to, *radii, color(colors, material)?)
            }
            Self::Triangle { a, b, c, material } => {
                let (a, b, c) = (point(a)?, point(b)?, point(c)?);
                ensure!(a != b && b != c && a != c, "Ungültiges Dreieck");
                if a.joint == b.joint && b.joint == c.joint {
                    let area = (b.local - a.local)
                        .cross(c.local - a.local)
                        .length_squared();
                    ensure!(area.is_finite() && area > 0., "Dreieck ohne Fläche");
                }
                Geometry::Triangle(a, b, c, color(colors, material)?)
            }
        })
    }
}

impl Geometry {
    fn draw(&self, scene: &mut Scene, pose: &Pose) {
        let p = |v: Point| pose.point(v.joint, v.local);
        match *self {
            Self::Shadow(at, extent) => {
                let center = p(at);
                scene.shade(center.x, center.z, extent.x, extent.y)
            }
            Self::Ball(at, size, material, billboard) => {
                scene.ball((p(at) + billboard).into(), size.into(), material)
            }
            Self::Box(at, basis, material) => {
                scene.oriented(p(at).into(), pose.basis(at.joint) * basis, material)
            }
            Self::Tube(from, to, radii, material) => {
                scene.tube(p(from).into(), p(to).into(), radii.x, radii.y, material)
            }
            Self::Triangle(a, b, c, material) => {
                scene.triangle(p(a).into(), p(b).into(), p(c).into(), material)
            }
        }
    }
}

impl Model {
    fn draw(&self, scene: &mut Scene, [x, z]: [f32; 2], yaw: f32, walk: f32, t: f32, kind: u8) {
        let variant = usize::from(kind);
        let yaw = self.heading + yaw;
        let pose = self
            .rig
            .sample(Vec3::X * x + Vec3::Z * z, yaw, walk, t, variant as f32);
        let eyes = if pose.blink { Eyes::Closed } else { Eyes::Open };
        for part in &self.styles[variant] {
            if part.eyes.is_none_or(|e| e == eyes) {
                part.shape.draw(scene, &pose);
            }
        }
        if let Some((smoke, paint)) = &self.smoke {
            for i in 0..smoke.count {
                let age = (t * smoke.rate + f32::from(i) / f32::from(smoke.count)).fract();
                let diameter = smoke.diameter * (age * PI).sin();
                if diameter > smoke.cutoff {
                    let at = smoke.origin + smoke.drift * Vec3::new(age * age, age, age);
                    scene.ball(pose.point(0, at).into(), [diameter; 3], *paint);
                }
            }
        }
    }
}

pub fn joe(s: &mut Scene, x: f32, z: f32, yaw: f32, walk: f32, t: f32, kind: u8) {
    library().farmer.draw(s, [x, z], yaw, walk, t, kind);
}
pub fn carrier(s: &mut Scene, x: f32, z: f32, yaw: f32, walk: f32, t: f32, kind: u8) {
    library().carrier.draw(s, [x, z], yaw, walk, t, kind);
}
pub fn customer(s: &mut Scene, x: f32, z: f32, yaw: f32, walk: f32, t: f32, kind: u8) {
    let customer = &library().customer;
    customer.draw(s, [x, z], yaw, walk, t, kind % customer.styles.len() as u8);
}
pub fn cow(s: &mut Scene, x: f32, z: f32, t: f32) {
    library().cow.draw(s, [x, z], 0., 0., t, 0);
}
pub fn hen(s: &mut Scene, x: f32, z: f32, t: f32) {
    library().hen.draw(s, [x, z], 0., 0., t, 0);
}
pub fn fox(s: &mut Scene, x: f32, z: f32, t: f32) {
    library().fox.draw(s, [x, z], 0., 0., t, 0);
}
pub fn building(s: &mut Scene, x: f32, z: f32, kind: u8, t: f32) {
    library().buildings[usize::from(kind)].draw(s, [x, z], 0., 0., t, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(model: &Model, kind: u8, t: f32) -> Vec<f32> {
        let map = crate::level::scene();
        let mut scene = Scene::default();
        model.draw(&mut scene, map.spawn.into(), map.heading, 1., t, kind);
        scene
            .sets
            .iter()
            .flat_map(|batch| bytemuck::cast_slice(batch).iter().copied())
            .collect()
    }

    #[test]
    fn all_styles_produce_finite_repeatable_poses() -> Result<()> {
        let data = Library::load()?;
        for model in data.buildings.iter().chain([
            &data.cow,
            &data.hen,
            &data.fox,
            &data.farmer,
            &data.carrier,
            &data.customer,
        ]) {
            for kind in 0..model.styles.len() as u8 {
                let pose = render(model, kind, 0.);
                assert!(!pose.is_empty() && pose.iter().all(|v| v.is_finite()));
                let next = render(model, kind, 1.);
                assert!(next.iter().all(|v| v.is_finite()));
                assert_eq!(pose, render(model, kind, 0.));
            }
        }
        Ok(())
    }

    #[test]
    fn changed_joint_data_changes_drawn_geometry() -> Result<()> {
        let index = assets::load::<Index>(INDEX)?;
        let mut copy = assets::load::<ModelFile>(&index.farmer.path)?;
        let original = &library().farmer;
        let pose = render(original, 0, 0.);
        assert_ne!(pose, render(original, 0, 1.));
        copy.joints.get_mut("head").unwrap().origin *= 2.;
        let modified = copy.compile(&index.farmer.id, &index.staff)?;
        assert_ne!(pose, render(&modified, 0, 0.));
        assert_eq!(pose, render(original, 0, 0.));
        Ok(())
    }

    #[test]
    fn reject_invalid_geometry_and_missing_references() -> Result<()> {
        let index = assets::load::<Index>(INDEX)?;
        let check = |edit: fn(&mut ModelFile), expected: &str| -> Result<()> {
            let mut file = assets::load::<ModelFile>(&index.farmer.path)?;
            edit(&mut file);
            let error = file
                .compile(&index.farmer.id, &index.staff)
                .err()
                .expect("invalid model");
            assert!(format!("{error:#}").contains(expected), "{error:#}");
            Ok(())
        };
        check(|f| f.materials.clear(), "Material")?;
        check(|f| f.joints.clear(), "Gelenk")?;
        check(|f| f.tracks.clear(), "Animationsspur")?;
        check(
            |f| f.joints.get_mut("head").unwrap().origin.x = f32::INFINITY,
            "head",
        )
    }
}
