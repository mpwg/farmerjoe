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
    leaves: Vec<[Color; 3]>,
    crown: Vec<Foliage>,
    outer_crown: Vec<Foliage>,
    fruit: Fruit,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fir {
    every: usize,
    tips: u8,
    inset: f32,
    lift: f32,
    turn: f32,
    tiers: Vec<Tier>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tier {
    base: f32,
    top: f32,
    radius: f32,
    colors: [Color; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Foliage {
    offset: Vec3,
    size: Vec3,
    tone: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fruit {
    leaf_index: usize,
    offsets: Vec<Vec3>,
    diameter: f32,
    color: Color,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Blade {
    points: [Vec3; 3],
    color: Color,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Meadow {
    scatter: Scatter,
    river_clearance: f32,
    waterfall_clearance: Bounds,
    blades: Vec<Blade>,
    shrubs: Vec<Planting>,
    leaves: Vec<Shape>,
    blossoms: Vec<Vec3>,
    blooms: Vec<Color>,
    petals: u8,
    radius: f32,
    center: Shape,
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
            fir.every > 0
                && !fir.tiers.is_empty()
                && fir.tips >= 3
                && fir.inset > 0.
                && fir.inset < 1.
                && fir.lift >= 0.,
            "tree.fir"
        );
        for (j, tier) in fir.tiers.iter().enumerate() {
            ensure!(
                tier.radius > 0. && tier.top > tier.base + fir.lift,
                "tree.fir.tiers[{j}]"
            );
        }
        ensure!(
            !tree.crown.is_empty()
                && tree
                    .crown
                    .iter()
                    .chain(&tree.outer_crown)
                    .all(|c| c.size.min_element() > 0. && c.tone < 3),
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
            !m.blades.is_empty()
                && m.blades.iter().all(|blade| {
                    let [a, b, c] = blade.points;
                    (b - a).cross(c - a).length_squared() > 0.
                }),
            "meadow.blades"
        );
        ensure!(
            !m.blooms.is_empty() && m.petals >= 3 && m.radius > 0. && m.center.valid(),
            "meadow.blooms"
        );
        ensure!(
            !m.leaves.is_empty() && m.leaves.iter().all(Shape::valid),
            "meadow.leaves"
        );
        for (i, p) in m.shrubs.iter().enumerate() {
            ensure!(
                p.height > 0. && p.variant < m.blooms.len(),
                "meadow.shrubs[{i}]"
            );
        }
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
                let height = self.forest.height(&mut r);
                if p.y > scene().river.pool[3]
                    && (p.x - river(p.y)).abs() < self.meadow.river_clearance
                {
                    continue;
                }
                self.tree.draw(
                    s,
                    &Planting {
                        pos: p,
                        height,
                        variant: i.into(),
                    },
                    false,
                );
            }
        }
        for tree in &self.trees {
            self.tree.draw(s, tree, true);
        }
        self.meadow.draw(s, &mut r);
        r
    }
}

impl Tree {
    fn draw(&self, s: &mut Scene, tree: &Planting, detailed: bool) {
        let Planting {
            pos: p,
            height: h,
            variant: i,
        } = *tree;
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
            fir.draw(s, tree, detailed);
            return;
        }
        let index = i % self.leaves.len();
        let detail = if detailed { &self.outer_crown[..] } else { &[] };
        for c in self.crown.iter().chain(detail) {
            s.ball(
                (origin + c.offset * h).into(),
                (c.size * h).into(),
                self.leaves[index][c.tone].0,
            );
        }
        let fruit = &self.fruit;
        if detailed && index == fruit.leaf_index {
            for offset in &fruit.offsets {
                s.ball(
                    (origin + offset * h).into(),
                    [fruit.diameter; 3],
                    fruit.color.0,
                );
            }
        }
    }
}

impl Fir {
    // Alternate long, drooping tips with short, raised notches. Each tier
    // shares a peak, so two triangles per tip are enough for its silhouette.
    fn draw(&self, s: &mut Scene, tree: &Planting, detailed: bool) {
        let origin = on_ground(tree.pos);
        let variation = tree.variant / self.every;
        let step = Vec2::from_angle(TAU / (2. * f32::from(self.tips)));
        for (j, tier) in self.tiers.iter().enumerate() {
            let peak = origin + Vec3::Y * tier.top * tree.height;
            let base = origin + Vec3::Y * tier.base * tree.height;
            let color = tier.colors[variation % tier.colors.len()];
            // The distant forest keeps its palette but uses a single cone per tier.
            if !detailed {
                s.tube(
                    base.into(),
                    peak.into(),
                    tier.radius * tree.height,
                    0.,
                    color.0,
                );
                continue;
            }
            let mut arm = Vec2::from_angle((variation as f32 + j as f32) * self.turn)
                * (tier.radius * tree.height);
            let mut tip = base + on_ground(arm);
            for _ in 0..self.tips {
                arm = step.rotate(arm);
                let notch = base + on_ground(arm) * self.inset + Vec3::Y * self.lift * tree.height;
                s.triangle(peak.into(), tip.into(), notch.into(), color.0);
                arm = step.rotate(arm);
                tip = base + on_ground(arm);
                s.triangle(peak.into(), notch.into(), tip.into(), color.0);
            }
        }
    }
}

impl Meadow {
    fn on_road(p: Vec2) -> bool {
        let view = crate::level::view();
        view.roads
            .iter()
            .zip(view.radii)
            .any(|(&[a, b, x, z], radius)| {
                let start = Vec2::new(a, b);
                let delta = Vec2::new(x, z) - start;
                let t = (p - start).dot(delta) / delta.length_squared().max(f32::EPSILON);
                p.distance_squared(start + delta * t.clamp(0., 1.)) <= radius * radius
            })
    }

    fn draw(&self, s: &mut Scene, r: &mut Random) {
        for _ in 0..self.scatter.attempts {
            let Some(p) = self.scatter.sample(r) else {
                continue;
            };
            if (p.x - river(p.y)).abs() < self.river_clearance
                || self.waterfall_clearance.contains(p)
                || Self::on_road(p)
            {
                continue;
            }
            let h = self.scatter.height(r);
            for blade in &self.blades {
                let [a, b, c] = blade.points.map(|v| (on_ground(p) + v * h).into());
                s.triangle(a, b, c, blade.color.0);
            }
        }
        let turn = Vec2::from_angle(TAU / f32::from(self.petals));
        for shrub in &self.shrubs {
            let origin = on_ground(shrub.pos);
            let h = shrub.height;
            let color = self.blooms[shrub.variant];
            for leaf in &self.leaves {
                s.ball(
                    (origin + leaf.offset * h).into(),
                    (leaf.size * h).into(),
                    leaf.color.0,
                );
            }
            for blossom in &self.blossoms {
                let at = origin + blossom * h;
                let mut direction = Vec2::X * self.radius * h;
                for _ in 0..self.petals {
                    let tip = at + on_ground(direction);
                    let side = on_ground(direction.perp()) * 0.5;
                    s.triangle(at.into(), (tip - side).into(), (tip + side).into(), color.0);
                    direction = turn.rotate(direction);
                }
                s.ball(
                    (at + self.center.offset * h).into(),
                    (self.center.size * h).into(),
                    self.center.color.0,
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

#[test]
fn malformed_foliage_is_rejected_before_rendering() -> Result<()> {
    let mut vegetation = load("valley/vegetation.json", Vegetation::validate)?;
    let m = &mut vegetation.meadow;
    m.shrubs[0].variant = m.blooms.len();
    assert!(
        vegetation
            .validate()
            .unwrap_err()
            .to_string()
            .contains("meadow.shrubs[0]")
    );
    vegetation.meadow.shrubs[0].variant = 0;
    vegetation.tree.crown[0].tone = vegetation.tree.leaves[0].len();
    assert!(
        vegetation
            .validate()
            .unwrap_err()
            .to_string()
            .contains("tree.crown")
    );
    Ok(())
}
