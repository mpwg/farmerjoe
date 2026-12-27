use super::*;
use crate::{
    farm::{Crop, Farm, Plot},
    game,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Farmstead {
    gravel: Gravel,
    fence: Fence,
    building_shadow: Shadow,
    plot: Bed,
    rock: Vec<Shape>,
    garden: Garden,
    relic: Vec<Tube>,
    staff: Staff,
    destination: Destination,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Gravel {
    count: u16,
    start_x: f32,
    length: f32,
    rows: Vec<f32>,
    spread: f32,
    height: f32,
    size: Vec3,
    width_variation: f32,
    color: Color,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fence {
    runs: Vec<Run>,
    spacing: f32,
    post: Vec<Shape>,
    rails: Vec<Shape>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    pos: Vec2,
    spans: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bed {
    shadow: Shadow,
    soil: Shape,
    ridge: Shape,
    grid: [u8; 2],
    first: Vec2,
    step: Vec2,
    sprout_scale: f32,
    wheat: Wheat,
    carrot: Carrot,
    cabbage: Cabbage,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wheat {
    wind: Vec2,
    sway_rate: f32,
    sway: f32,
    base: f32,
    tip_base: f32,
    ear_offsets: Vec<Vec2>,
    radii: [f32; 2],
    stalk: Color,
    ear: Vec3,
    golden_at: f32,
    gold: Color,
    green: Color,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Carrot {
    root: Shape,
    leaf: Tube,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cabbage {
    leaf_base: f32,
    leaf: Shape,
    head_base: f32,
    head: Shape,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Garden {
    wild_height: f32,
    wild_color: Color,
    pot: Vec<Tube>,
    seedling_height: f32,
    growth: f32,
    bud_color: Color,
    bloom_color: Color,
    butterfly: Butterfly,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Butterfly {
    drift: f32,
    drift_rate: f32,
    height: f32,
    bob: f32,
    bob_rate: f32,
    wing_size: Vec3,
    wing_color: Color,
    wing_spread: f32,
    flap_rate: f32,
    flap: f32,
    body: Shape,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Staff {
    patrol_rate: f32,
    patrol_width: f32,
    turn_rate: f32,
    turn_angle: f32,
    stride: f32,
    jobs: Vec<Job>,
    lene_slot: usize,
    waiting_yaw: f32,
    waiting_stride: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    model: u8,
    anchor: Anchor,
    offset: Vec2,
    phase: f32,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Anchor {
    Plot(usize),
    Cow,
    Building(String),
    Garden,
}

impl Anchor {
    fn position(&self, farm: &Farm) -> Option<Vec2> {
        match self {
            Self::Plot(i) => farm.plots.get(*i).map(|_| field(*i)),
            Self::Cow => Some(game::cow()),
            Self::Building(id) => scene()
                .buildings
                .iter()
                .find(|b| b.id == *id)
                .map(|b| b.pos),
            Self::Garden => Some(game::garden()),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Destination {
    count: u8,
    spin: f32,
    radius: f32,
    height: f32,
    size: Vec3,
    color: Color,
}

impl Farmstead {
    pub(super) fn validate(&self) -> Result<()> {
        let g = &self.gravel;
        ensure!(
            g.length > 0.
                && !g.rows.is_empty()
                && g.spread >= 0.
                && g.size.min_element() > 0.
                && g.width_variation >= 0.,
            "gravel"
        );
        let f = &self.fence;
        ensure!(
            f.spacing > 0. && !f.post.is_empty() && f.post.iter().chain(&f.rails).all(Shape::valid),
            "fence"
        );
        ensure!(
            self.building_shadow.size.min_element() > 0.,
            "building_shadow"
        );
        let p = &self.plot;
        ensure!(
            p.shadow.size.min_element() > 0.
                && p.soil.valid()
                && p.ridge.valid()
                && !p.grid.contains(&0)
                && p.step.min_element() > 0.
                && p.sprout_scale > 0.
                && p.sprout_scale <= 1.,
            "plot"
        );
        let w = &p.wheat;
        ensure!(
            !w.ear_offsets.is_empty()
                && w.ear_offsets.iter().all(|tip| tip.y > 0.)
                && w.radii.iter().all(|r| *r > 0.)
                && w.ear.min_element() > 0.
                && (0.0..=1.0).contains(&w.golden_at),
            "plot.wheat"
        );
        ensure!(
            p.carrot.root.valid() && p.carrot.leaf.valid(),
            "plot.carrot"
        );
        ensure!(
            p.cabbage.leaf.valid() && p.cabbage.head.valid(),
            "plot.cabbage"
        );
        ensure!(
            !self.rock.is_empty() && self.rock.iter().all(Shape::valid),
            "rock"
        );
        let garden = &self.garden;
        ensure!(
            garden.wild_height > 0.
                && garden.seedling_height > 0.
                && garden.growth >= 0.
                && !garden.pot.is_empty()
                && garden.pot.iter().all(Tube::valid),
            "garden"
        );
        let b = &garden.butterfly;
        ensure!(
            b.wing_size.min_element() > 0. && b.wing_size.x > b.flap.abs() && b.body.valid(),
            "garden.butterfly"
        );
        ensure!(
            !self.relic.is_empty() && self.relic.iter().all(Tube::valid),
            "relic"
        );
        let farm = Farm::default();
        ensure!(
            self.staff.jobs.len() == farm.staff.len() && self.staff.lene_slot < farm.staff.len(),
            "staff"
        );
        for (i, job) in self.staff.jobs.iter().enumerate() {
            ensure!(
                job.model > 0 && usize::from(job.model) <= farm.staff.len(),
                "staff.jobs[{i}].model"
            );
            ensure!(
                job.anchor.position(&farm).is_some(),
                "staff.jobs[{i}].anchor"
            );
        }
        let d = &self.destination;
        ensure!(
            d.count > 0 && d.radius > 0. && d.size.min_element() > 0.,
            "destination"
        );
        Ok(())
    }

    pub(super) fn draw(&self, s: &mut Scene, g: &Game, m: &Motion, t: f32, random: &mut Random) {
        self.gravel.draw(s, random);
        self.fence.draw(s);
        for b in &scene().buildings {
            self.building_shadow.draw(s, b.pos);
            models::building(s, b.pos.x, b.pos.y, b.model, t);
        }
        for (i, plot) in g.farm.plots.iter().enumerate() {
            self.plot.draw(s, field(i), *plot, t);
        }
        for part in &self.rock {
            part.ball(s, on_ground(game::rock()));
        }
        let cow = game::cow();
        let fox = game::fox();
        models::cow(s, cow.x, cow.y, t);
        models::fox(s, fox.x, fox.y, t);
        self.garden.draw(s, g, t);
        let relic = if g.relic {
            game::relic_home()
        } else {
            game::relic()
        };
        for part in &self.relic {
            part.draw(s, on_ground(relic));
        }
        self.staff.draw(s, g, t);
        if let Some(q) = m.path.back() {
            let d = &self.destination;
            for i in 0..d.count {
                let a = t * d.spin + f32::from(i) * TAU / f32::from(d.count);
                s.ball(
                    [q.x + d.radius * a.cos(), d.height, q.y + d.radius * a.sin()],
                    d.size.into(),
                    d.color.0,
                );
            }
        }
    }
}

impl Shadow {
    fn draw(&self, s: &mut Scene, pos: Vec2) {
        let p = pos + self.offset;
        s.shade(p.x, p.y, self.size.x, self.size.y);
    }
}

impl Gravel {
    fn draw(&self, s: &mut Scene, r: &mut Random) {
        for i in 0..usize::from(self.count) {
            let x = r.unit() * self.length + self.start_x;
            let z = self.rows[i % self.rows.len()] + r.unit() * self.spread - self.spread / 2.;
            let mut size = self.size;
            size.x += r.unit() * self.width_variation;
            s.ball([x, self.height, z], size.into(), self.color.0);
        }
    }
}

impl Fence {
    fn draw(&self, s: &mut Scene) {
        for run in &self.runs {
            for i in 0..=run.spans {
                let p = on_ground(run.pos) + Vec3::X * (f32::from(i) * self.spacing);
                for part in &self.post {
                    part.cube(s, p);
                }
                if i < run.spans {
                    for rail in &self.rails {
                        rail.cube(s, p);
                    }
                }
            }
        }
    }
}

impl Bed {
    fn draw(&self, s: &mut Scene, p: Vec2, plot: Plot, t: f32) {
        self.shadow.draw(s, p);
        self.soil.cube(s, on_ground(p));
        for j in 0..self.grid[0] {
            let x = p.x + self.first.x + f32::from(j) * self.step.x;
            self.ridge.ball(s, on_ground(Vec2::new(x, p.y)));
            let (crop, h) = match plot {
                Plot::Empty => continue,
                Plot::Growing(c, h) => (c, h * (1. - self.sprout_scale) + self.sprout_scale),
                Plot::Ready(c) => (c, 1.),
            };
            for r in 0..self.grid[1] {
                let z = p.y + self.first.y + self.step.y * f32::from(r);
                let plant = Vec2::new(x, z);
                match crop {
                    Crop::Wheat => self.wheat.draw(s, plant, h, t),
                    Crop::Carrot => self.carrot.draw(s, on_ground(plant), h),
                    Crop::Cabbage => self.cabbage.draw(s, on_ground(plant), h),
                }
            }
        }
    }
}

impl Wheat {
    fn draw(&self, s: &mut Scene, p: Vec2, h: f32, t: f32) {
        let sway = (p.dot(self.wind) + t * self.sway_rate).sin() * self.sway * h;
        let color = if h >= self.golden_at {
            self.gold
        } else {
            self.green
        };
        for tip in &self.ear_offsets {
            let y = self.tip_base + h * tip.y;
            let u = p.x + sway + h * tip.x;
            s.tube(
                [p.x, self.base, p.y],
                [u, y, p.y],
                self.radii[0],
                self.radii[1],
                self.stalk.0,
            );
            s.ball([u, y, p.y], (self.ear * h).into(), color.0);
        }
    }
}

impl Carrot {
    fn draw(&self, s: &mut Scene, p: Vec3, h: f32) {
        let root = p + self.root.offset;
        s.ball(root.into(), (self.root.size * h).into(), self.root.color.0);
        let leaf = &self.leaf;
        for side in [-1., 1.] {
            let mut tip = leaf.to * h;
            tip.x *= side;
            s.tube(
                (root + leaf.from * h).into(),
                (root + tip).into(),
                leaf.radii[0],
                h * leaf.radii[1],
                leaf.color.0,
            );
        }
    }
}

impl Cabbage {
    fn draw(&self, s: &mut Scene, p: Vec3, h: f32) {
        for side in [-1., 1.] {
            let mut offset = self.leaf.offset * h;
            offset.x *= side;
            s.ball(
                (p + Vec3::Y * self.leaf_base + offset).into(),
                (self.leaf.size * h).into(),
                self.leaf.color.0,
            );
        }
        s.ball(
            (p + Vec3::Y * self.head_base + self.head.offset * h).into(),
            (self.head.size * h).into(),
            self.head.color.0,
        );
    }
}

impl Garden {
    fn draw(&self, s: &mut Scene, g: &Game, t: f32) {
        if !g.found {
            let p = game::flower();
            flower(s, p.x, p.y, self.wild_height, t, self.wild_color.0);
        }
        let p = game::garden();
        for part in &self.pot {
            part.draw(s, on_ground(p));
        }
        if g.planted {
            let color = if g.growth < 1. {
                self.bud_color
            } else {
                self.bloom_color
            };
            flower(
                s,
                p.x,
                p.y,
                self.seedling_height + self.growth * g.growth,
                t,
                color.0,
            );
            if g.growth >= 1. {
                self.butterfly.draw(s, p, t);
            }
        }
    }
}

impl Butterfly {
    fn draw(&self, s: &mut Scene, p: Vec2, t: f32) {
        let x = p.x + self.drift * (t * self.drift_rate).cos();
        let y = self.height + (t * self.bob_rate).sin() * self.bob;
        let mut size = self.wing_size;
        size.x += (t * self.flap_rate).cos() * self.flap;
        for side in [-1., 1.] {
            s.ball(
                [x + side * size.x * self.wing_spread, y, p.y],
                size.into(),
                self.wing_color.0,
            );
        }
        self.body.ball(s, Vec3::new(x, y, p.y));
    }
}

impl Staff {
    fn draw(&self, s: &mut Scene, g: &Game, t: f32) {
        for (job, &hired) in self.jobs.iter().zip(&g.farm.staff) {
            if hired {
                let p = job.anchor.position(&g.farm).expect("validated anchor") + job.offset;
                let x = p.x + (t * self.patrol_rate + job.phase).sin() * self.patrol_width;
                let yaw = (t * self.turn_rate + job.phase).sin() * self.turn_angle;
                models::joe(s, x, p.y, yaw, self.stride, t, job.model);
            }
        }
        if g.found && !g.farm.staff[self.lene_slot] {
            let p = game::lene();
            models::joe(
                s,
                p.x,
                p.y,
                self.waiting_yaw,
                self.waiting_stride,
                t,
                self.jobs[self.lene_slot].model,
            );
        }
    }
}

#[test]
fn staff_must_reference_existing_buildings() -> Result<()> {
    let mut farm = load("valley/farm.json", Farmstead::validate)?;
    farm.staff.jobs[0].anchor = Anchor::Building(String::new());
    assert!(
        farm.validate()
            .unwrap_err()
            .to_string()
            .contains("staff.jobs[0].anchor")
    );
    Ok(())
}
