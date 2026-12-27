use super::*;
use crate::{game::river, level::Bounds};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Vegetation {
    seed: u32,
    forest: Scatter,
    trees: Vec<Planting>,
    tree: Tree,
    meadow: Meadow,
    flower: Flower,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scatter {
    attempts: u16,
    origin: Vec2,
    extent: Vec2,
    clearing: Bounds,
    height: f32,
    height_variation: f32,
}

impl Scatter {
    fn valid(&self) -> bool {
        self.extent.min_element() > 0.
            && self.clearing.0.cmplt(self.clearing.1).all()
            && self.height > 0.
            && self.height_variation >= 0.
    }
    fn sample(&self, random: &mut Random) -> Option<Vec2> {
        let p = self.origin + self.extent * Vec2::new(random.unit(), random.unit());
        (!self.clearing.contains(p)).then_some(p)
    }
    fn height(&self, random: &mut Random) -> f32 {
        self.height + random.unit() * self.height_variation
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Planting {
    pos: Vec2,
    height: f32,
    variant: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tree {
    shade: Shadow,
    trunk: Tube,
    fir: Fir,
    leaves: Vec<Color>,
    crown: Vec<Foliage>,
    fruit: Fruit,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fir {
    every: usize,
    base: f32,
    base_step: f32,
    top: f32,
    top_step: f32,
    radius: f32,
    taper: f32,
    tip_radius: f32,
    colors: Vec<Color>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Foliage {
    offset: Vec3,
    diameter: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fruit {
    leaf_index: usize,
    count: u8,
    angle_step: f32,
    spread: f32,
    bottom: f32,
    step: f32,
    front: f32,
    diameter: f32,
    color: Color,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tuft {
    offset: Vec2,
    flowers: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Meadow {
    scatter: Scatter,
    river_clearance: f32,
    waterfall_clearance: Bounds,
    tuft_every: usize,
    tufts: Vec<Tuft>,
    tuft_height: f32,
    tuft_size: Vec3,
    tuft_color: Color,
    bloom_skip: usize,
    bloom_height: f32,
    bloom_diameter: f32,
    bloom_interval: usize,
    blooms: Vec<Color>,
    patch_height: f32,
    patch_size: Vec3,
    patch_variation: Vec2,
    grasses: Vec<Color>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Flower {
    sway: f32,
    sway_rate: f32,
    sway_phase_per_m: f32,
    stem: Tube,
    leaf: Shape,
    petals: u8,
    spin: f32,
    petal_spread: Vec3,
    petal_diameter: f32,
    heart: Shape,
}

impl Vegetation {
    pub(super) fn validate(&self) -> Result<()> {
        ensure!(self.forest.valid(), "forest");
        for (i, p) in self.trees.iter().enumerate() {
            ensure!(p.height > 0., "trees[{i}].height");
        }
        let tree = &self.tree;
        ensure!(
            tree.shade.size.min_element() > 0. && tree.trunk.valid(),
            "tree.shade/trunk"
        );
        let fir = &tree.fir;
        ensure!(
            fir.every > 0 && !fir.colors.is_empty() && fir.tip_radius >= 0.,
            "tree.fir"
        );
        for j in 0..fir.colors.len() {
            let f = j as f32;
            ensure!(
                fir.radius - fir.taper * f > 0.
                    && fir.top + fir.top_step * f > fir.base + fir.base_step * f,
                "tree.fir[{j}]"
            );
        }
        ensure!(
            !tree.crown.is_empty() && tree.crown.iter().all(|c| c.diameter > 0.),
            "tree.crown"
        );
        ensure!(
            tree.fruit.leaf_index < tree.leaves.len() && tree.fruit.diameter > 0.,
            "tree.fruit"
        );
        let m = &self.meadow;
        ensure!(
            m.scatter.valid()
                && m.river_clearance >= 0.
                && m.waterfall_clearance.0.cmplt(m.waterfall_clearance.1).all(),
            "meadow.scatter"
        );
        ensure!(
            m.tuft_every > 0 && !m.tufts.is_empty() && m.tuft_size.min_element() > 0.,
            "meadow.tuft"
        );
        ensure!(
            m.bloom_skip > 0
                && m.bloom_interval > 0
                && m.bloom_diameter > 0.
                && !m.blooms.is_empty(),
            "meadow.blooms"
        );
        ensure!(
            m.patch_size.min_element() > 0.
                && m.patch_variation.min_element() >= 0.
                && !m.grasses.is_empty(),
            "meadow.patch"
        );
        let flower = &self.flower;
        ensure!(
            flower.stem.valid()
                && flower.leaf.valid()
                && flower.heart.valid()
                && flower.petals > 0
                && flower.petal_diameter > 0.,
            "flower"
        );
        Ok(())
    }

    pub(super) fn draw(&self, s: &mut Scene) -> Random {
        let mut r = Random(self.seed);
        for i in 0..self.forest.attempts {
            if let Some(p) = self.forest.sample(&mut r) {
                self.tree.draw(s, p, self.forest.height(&mut r), i.into());
            }
        }
        for tree in &self.trees {
            self.tree.draw(s, tree.pos, tree.height, tree.variant);
        }
        self.meadow.draw(s, &mut r);
        r
    }
}

impl Tree {
    fn draw(&self, s: &mut Scene, p: Vec2, h: f32, i: usize) {
        let (x, z) = (p.x, p.y);
        let shade = &self.shade;
        s.shade(
            x + h * shade.offset.x,
            z + shade.offset.y,
            h * shade.size.x,
            h * shade.size.y,
        );
        let origin = on_ground(p);
        let trunk = &self.trunk;
        let mut top = trunk.to;
        top.y *= h;
        s.tube(
            (origin + trunk.from).into(),
            (origin + top).into(),
            trunk.radii[0] * h,
            trunk.radii[1] * h,
            trunk.color.0,
        );
        let fir = &self.fir;
        if i.is_multiple_of(fir.every) {
            for (j, color) in fir.colors.iter().enumerate() {
                let f = j as f32;
                s.tube(
                    [x, h * (fir.base + fir.base_step * f), z],
                    [x, h * (fir.top + fir.top_step * f), z],
                    h * (fir.radius - fir.taper * f),
                    fir.tip_radius,
                    color.0,
                );
            }
            return;
        }
        let index = i % self.leaves.len();
        for c in &self.crown {
            s.ball(
                (origin + c.offset * h).into(),
                [c.diameter * h; 3],
                self.leaves[index].0,
            );
        }
        let fruit = &self.fruit;
        if index == fruit.leaf_index {
            for j in 0..fruit.count {
                let n = f32::from(j);
                s.ball(
                    [
                        x + (n * fruit.angle_step).sin() * h * fruit.spread,
                        h * (fruit.bottom + n * fruit.step),
                        z + h * fruit.front,
                    ],
                    [fruit.diameter; 3],
                    fruit.color.0,
                );
            }
        }
    }
}

impl Meadow {
    fn draw(&self, s: &mut Scene, r: &mut Random) {
        for i in 0..usize::from(self.scatter.attempts) {
            let Some(p) = self.scatter.sample(r) else {
                continue;
            };
            if (p.x - river(p.y)).abs() < self.river_clearance
                || self.waterfall_clearance.contains(p)
            {
                continue;
            }
            if i.is_multiple_of(self.tuft_every) {
                let h = self.scatter.height(r);
                for tuft in &self.tufts {
                    let b = p + tuft.offset;
                    s.ball(
                        [b.x, self.tuft_height, b.y],
                        (self.tuft_size * h).into(),
                        self.tuft_color.0,
                    );
                    if tuft.flowers && !i.is_multiple_of(self.bloom_skip) {
                        let color = self.blooms[i / self.bloom_interval % self.blooms.len()];
                        s.ball(
                            [b.x, h * self.bloom_height, b.y],
                            [self.bloom_diameter; 3],
                            color.0,
                        );
                    }
                }
            } else {
                let size = self.patch_size;
                s.ball(
                    [p.x, self.patch_height, p.y],
                    [
                        size.x + r.unit() * self.patch_variation.x,
                        size.y,
                        size.z + r.unit() * self.patch_variation.y,
                    ],
                    self.grasses[i % self.grasses.len()].0,
                );
            }
        }
    }
}

pub fn flower(s: &mut Scene, x: f32, z: f32, h: f32, t: f32, color: u32) {
    let v = &VALLEY.get().expect("world::init").vegetation.flower;
    let base = on_ground(Vec2::new(x, z));
    let mut tip = base + v.stem.to * h;
    tip.x += v.sway * h * (t * v.sway_rate + x * v.sway_phase_per_m).sin();
    s.tube(
        (base + v.stem.from * h).into(),
        tip.into(),
        v.stem.radii[0] * h,
        v.stem.radii[1] * h,
        v.stem.color.0,
    );
    for side in [-1., 1.] {
        let mut offset = v.leaf.offset;
        offset.x *= side;
        s.ball(
            (base + offset * h).into(),
            (v.leaf.size * h).into(),
            v.leaf.color.0,
        );
    }
    for i in 0..v.petals {
        let a = f32::from(i) * TAU / f32::from(v.petals) + v.spin * t;
        let offset = v.petal_spread * h * Vec3::new(a.sin(), a.cos(), a.cos());
        s.ball((tip + offset).into(), [v.petal_diameter * h; 3], color);
    }
    s.ball(
        (tip + v.heart.offset * h).into(),
        (v.heart.size * h).into(),
        v.heart.color.0,
    )
}

#[test]
fn tree_instances_follow_the_loaded_plantings() -> Result<()> {
    let mut vegetation = load("valley/vegetation.json", Vegetation::validate)?;
    let mut s = Scene::default();
    vegetation.draw(&mut s);
    let initial = s.sets[crate::geo::SHADE].len();
    let removed = vegetation.trees.pop().context("trees")?;
    s.clear();
    vegetation.draw(&mut s);
    assert_eq!(s.sets[crate::geo::SHADE].len() + 1, initial);
    vegetation.trees.push(removed);
    vegetation.tree.leaves.clear();
    assert!(vegetation.validate().is_err());
    Ok(())
}
