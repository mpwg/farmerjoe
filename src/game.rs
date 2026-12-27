use crate::market::{Market, Station};
use crate::{
    camera::Camera,
    farm::{Action, Farm},
};
use anyhow::{Result, ensure};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    fs,
    path::{Path, PathBuf},
};

pub const BRIDGE: f32 = 1.65;
pub fn river(z: f32) -> f32 {
    6.05 + 0.58 * (0.62 * z).sin()
}
pub const FLOWER: Vec2 = vec2(9.05, -1.25);
pub const GARDEN: Vec2 = vec2(3.55, -0.15);
pub const HOUSE: [Vec2; 5] = [
    vec2(2.20, -3.65),
    vec2(-6.20, -5.30),
    vec2(-11.1, -5.30),
    vec2(-4.55, 6.78),
    vec2(-11.90, 6.42),
];
pub const COW: Vec2 = vec2(-8.3, 5.6);
pub const HEN: Vec2 = vec2(-1.85, -3.17);
pub const FOX: Vec2 = vec2(9.5, 2.52);
pub const ROCK: Vec2 = vec2(10.98, -1.55);
pub const RELIC: Vec2 = vec2(11.9, 5.5);
pub fn field(i: usize) -> Vec2 {
    vec2(-12.10 + 2.3 * (i % 2) as f32, -1.32 + 2.18 * (i / 2) as f32)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Flower,
    Garden,
    House(usize),
    Plot(usize),
    Cow,
    Hen,
    Fox,
    Relic,
}
impl Spot {
    pub fn pos(self) -> Vec2 {
        match self {
            Self::Flower => FLOWER,
            Self::Garden => GARDEN,
            Self::House(i) => HOUSE[i],
            Self::Plot(i) => field(i),
            Self::Cow => COW,
            Self::Hen => crate::market::TRAYS,
            Self::Fox => FOX,
            Self::Relic => RELIC,
        }
    }
    fn approach(self) -> Vec2 {
        self.pos()
            + match self {
                Self::House(_) => vec2(0., 2.05),
                Self::Cow => vec2(1.35, 0.),
                Self::Hen => vec2(0., 0.92),
                Self::Fox => vec2(-0.9, 0.),
                Self::Plot(_) => vec2(0., 0.75),
                _ => vec2(0., 0.84),
            }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    version: u32,
    pub farm: Farm,
    #[serde(default)]
    pub market: Market,
    pub joe: [f32; 2],
    pub found: bool,
    pub planted: bool,
    pub growth: f32,
    pub butterfly: bool,
    pub fox: bool,
    pub waterfall: bool,
    pub relic: bool,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            version: 2,
            farm: Farm::default(),
            market: Market::default(),
            joe: [-0.67, 0.35],
            found: false,
            planted: false,
            growth: 0.,
            butterfly: false,
            fox: false,
            waterfall: false,
            relic: false,
        }
    }
}
impl Game {
    pub fn decode(data: &str) -> Result<Self> {
        ensure!(data.len() <= 1024 * 1024, "size");
        let mut g: Self = serde_json::from_str(data)?;
        // The new coop and the long counter occupy previously walkable land.
        if g.version == 1 {
            ensure!(
                g.joe[0].abs() <= 13.8 && (-7.15..=9.0).contains(&g.joe[1]),
                "position"
            );
            if !walkable(g.joe.into()) {
                g.joe = Game::default().joe;
            }
            g.version = 2;
        }
        ensure!(
            g.version == 2
                && g.farm.valid()
                && g.market.valid()
                && walkable(g.joe.into())
                && (!g.planted || g.found)
                && (!g.butterfly || g.growth >= 1.)
                && (0.0..=1.0).contains(&g.growth)
                && (g.planted || g.growth == 0.)
                && (!g.farm.staff[3] || g.found),
            "invalid save"
        );
        Ok(g)
    }
    pub fn book(&self) -> u32 {
        [
            self.found,
            self.butterfly,
            self.fox,
            self.waterfall,
            self.relic,
        ]
        .into_iter()
        .filter(|v| *v)
        .count() as u32
    }
    pub fn tick(&mut self, dt: f32) {
        self.farm.tick(dt);
        self.grow(dt)
    }
    fn grow(&mut self, dt: f32) {
        if self.planted {
            self.growth = (self.growth + dt / 12.).min(1.);
        }
    }
    pub fn action(&mut self, a: Action) -> bool {
        if a == Action::Hire(3) && !self.found {
            return false;
        }
        let ok = self.farm.act(a);
        if ok && a == Action::Skip {
            self.grow(600.);
            self.market.step(600., None, &mut self.farm);
        }
        ok
    }
    pub fn discover(&mut self, s: Spot) -> bool {
        if s.approach().distance(self.joe.into()) > 0.57 {
            return false;
        }
        match s {
            Spot::Flower if !self.found => {
                self.found = true;
                self.waterfall = true
            }
            Spot::Garden if self.found && !self.planted => self.planted = true,
            Spot::Garden if self.growth >= 1. && !self.butterfly => self.butterfly = true,
            Spot::Fox if !self.fox => self.fox = true,
            Spot::Relic if !self.relic => self.relic = true,
            _ => return false,
        }
        true
    }
    pub fn station_at(&self, cam: Camera, p: Vec2) -> Option<Station> {
        let q = cam.ground(p);
        if (q - crate::market::TRAYS)
            .abs()
            .cmple(vec2(1.24, 0.66))
            .all()
            || ((p - cam.project(crate::market::TRAYS, 0.78)) / (cam.scale() * vec2(1.23, 1.18)))
                .length_squared()
                < 1.
        {
            return Some(Station::Coop);
        }
        let table = cam.ground(p + vec2(0., crate::camera::RISE * 0.8 * cam.scale()));
        if (-3.35..=3.22).contains(&table.x) && (table.y - 3.05).abs() < 0.83 {
            return Some(if table.x < -1.78 {
                Station::Till
            } else {
                Station::Counter
            });
        }
        for (i, pad) in crate::market::PADS.iter().enumerate() {
            if (*pad - q).abs().max_element() < 1.30 {
                return Some(Station::Pad(i));
            }
        }
        None
    }
    pub fn pick(&self, cam: Camera, p: Vec2) -> Option<Spot> {
        let mut best = None;
        let mut near = f32::MIN;
        let mut zone = |s: Option<Spot>, pos: Vec2, y: f32, w: f32, h: f32| {
            let r = vec2(w, h) * cam.scale();
            if ((p - cam.project(pos, y)) / r.max(Vec2::splat(27.))).length_squared() <= 1. {
                let d = Camera::depth(pos, y);
                if d >= near {
                    best = s;
                    near = d;
                }
            }
        };
        for (i, q) in HOUSE.iter().enumerate() {
            zone(Some(Spot::House(i)), *q, 1.43, 1.96, 1.94)
        }
        for i in 0..6 {
            zone(Some(Spot::Plot(i)), field(i), 0.19, 1.12, 0.84)
        }
        zone(Some(Spot::Cow), COW, 0.64, 1.25, 1.);
        zone(Some(Spot::Hen), HEN, 0.42, 0.65, 0.6);
        zone(Some(Spot::Fox), FOX, 0.45, 0.76, 0.74);
        zone(
            Some(Spot::Garden),
            GARDEN,
            if self.planted { 0.85 } else { 0.14 },
            1.06,
            if self.planted { 1.35 } else { 0.8 },
        );
        if !self.found {
            zone(Some(Spot::Flower), FLOWER, 0.95, 0.8, 1.04)
        }
        if !self.relic {
            zone(Some(Spot::Relic), RELIC, 0.5, 0.7, 0.8)
        }
        zone(None, ROCK, 0.59, 0.82, 0.88);
        best
    }
}
pub fn walkable(p: Vec2) -> bool {
    if !(p.x.abs() <= 13.8 && (-7.15..=9.0).contains(&p.y)) {
        return false;
    }
    if (p.y - BRIDGE).abs() > 0.68 && (p.x - river(p.y)).abs() < 1.59 {
        return false;
    }
    if p.y < -3.1 && (p.x - 6.15).abs() < 2.72 {
        return false;
    }
    if (-2.96..0.13).contains(&p.x) && (-4.96..-1.10).contains(&p.y)
        || (-3.40..3.34).contains(&p.x) && (2.48..3.67).contains(&p.y)
    {
        return false;
    }
    if p.distance(ROCK) < 0.93 || p.distance(COW) < 0.86 {
        return false;
    }
    !HOUSE.iter().any(|q| {
        let v = (*q - p).abs();
        v.x < 2.02 && v.y < 1.53
    })
}
fn clear(a: Vec2, b: Vec2) -> bool {
    let n = (a.distance(b) * 70.).ceil().max(1.) as usize;
    (1..=n).all(|i| walkable(a.lerp(b, i as f32 / n as f32)))
}
// A small navigation grid keeps routes off the river, even at the widest zoom.
pub fn route(start: Vec2, end: Vec2) -> VecDeque<Vec2> {
    let mut path = VecDeque::new();
    if !walkable(end) {
        return path;
    }
    if clear(start, end) {
        path.push_back(end);
        return path;
    }
    const W: usize = 57;
    const N: usize = W * 35;
    let world = |i: usize| vec2((i % W) as f32 * 0.5 - 14., (i / W) as f32 * 0.5 - 8.);
    let mut parent = [usize::MAX; N];
    let mut q = VecDeque::new();
    for (i, p) in parent.iter_mut().enumerate() {
        let v = world(i);
        if v.distance_squared(start) < 0.85 && clear(start, v) {
            *p = i;
            q.push_back(i);
        }
    }
    while let Some(i) = q.pop_front() {
        let a = world(i);
        if a.distance_squared(end) < 1. && clear(a, end) {
            let mut j = i;
            path.push_front(end);
            loop {
                path.push_front(world(j));
                if parent[j] == j {
                    break;
                }
                j = parent[j]
            }
            let mut from = start;
            let mut smooth = VecDeque::new();
            while !path.is_empty() {
                let k = path.iter().rposition(|v| clear(from, *v)).unwrap_or(0);
                from = path[k];
                smooth.push_back(from);
                path.drain(..=k);
            }
            return smooth;
        }
        for d in [1, -1, 57, -57, 58, -58, 56, -56] {
            let j = i.wrapping_add_signed(d);
            if j < N
                && parent[j] == usize::MAX
                && a.distance_squared(world(j)) < 0.6
                && clear(a, world(j))
            {
                parent[j] = i;
                q.push_back(j);
            }
        }
    }
    path
}
#[derive(Default)]
pub struct Motion {
    pub path: VecDeque<Vec2>,
    pub goal: Option<Spot>,
    pub yaw: f32,
    pub moving: bool,
}
impl Motion {
    pub fn go(&mut self, g: &Game, s: Option<Spot>, dest: Vec2) {
        self.path = route(g.joe.into(), s.map(Spot::approach).unwrap_or(dest));
        self.goal = if self.path.is_empty() { None } else { s };
    }
    pub fn stop(&mut self) {
        self.path.clear();
        self.goal = None;
        self.moving = false;
    }
    pub fn step(&mut self, g: &mut Game, dir: Vec2, dt: f32) -> Option<Spot> {
        let start = Vec2::from(g.joe);
        let mut pos = start;
        let step = dt.min(0.1) * 4.65;
        if dir.length_squared() > 0.01 {
            self.stop();
            let d = dir.clamp_length_max(1.) * step;
            for a in [vec2(d.x, 0.), vec2(0., d.y)] {
                if clear(pos, pos + a) {
                    pos += a
                }
            }
        } else if let Some(&v) = self.path.front() {
            let to = pos.move_towards(v, step);
            if !clear(pos, to) {
                self.stop();
                return None;
            }
            pos = to;
            if pos.distance(v) < 0.001 {
                self.path.pop_front();
            }
        }
        self.moving = start != pos;
        if self.moving {
            self.yaw = (pos.x - start.x).atan2(pos.y - start.y);
            g.joe = pos.into();
        }
        if pos.x > 7.7 && pos.y < 0.2 {
            g.waterfall = true
        }
        if self.path.is_empty()
            && let Some(s) = self.goal.take()
            && s.approach().distance(pos) < 0.05
        {
            return Some(s);
        }
        None
    }
}

pub struct Store {
    dir: PathBuf,
    pub slot: u32,
}
fn durable(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let pending = path.with_extension("pending");
    let mut f = fs::File::create(&pending)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    drop(f);
    fs::rename(pending, path)?;
    Ok(())
}
impl Store {
    pub fn open(dir: PathBuf) -> Result<(Self, Game)> {
        fs::create_dir_all(&dir)?;
        let slot = fs::read_to_string(dir.join("active"))
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let mut s = Self { dir, slot };
        if !s.path(slot).exists() {
            s.slot = s.free()?;
            s.save(&Game::default())?;
            s.select(s.slot)?;
        }
        let g = s.load(s.slot)?;
        Ok((s, g))
    }
    fn path(&self, id: u32) -> PathBuf {
        self.dir.join(format!("hof-{id}.json"))
    }
    fn backup(&self) -> PathBuf {
        self.dir.join(format!("sicherung-{}.json", self.slot))
    }
    pub fn load(&self, id: u32) -> Result<Game> {
        Game::decode(&fs::read_to_string(self.path(id))?)
    }
    pub fn list(&self) -> Vec<u32> {
        (0..1000).take_while(|i| self.path(*i).is_file()).collect()
    }
    pub fn save(&self, g: &Game) -> Result<()> {
        durable(&self.path(self.slot), &serde_json::to_vec(g)?)
    }
    pub fn select(&mut self, id: u32) -> Result<Game> {
        let g = self.load(id)?;
        durable(&self.dir.join("active"), id.to_string().as_bytes())?;
        self.slot = id;
        Ok(g)
    }
    pub fn previous(&self) -> Result<Game> {
        Game::decode(&fs::read_to_string(self.backup())?)
    }
    fn free(&self) -> Result<u32> {
        (0..1000)
            .find(|i| !self.path(*i).exists())
            .ok_or_else(|| anyhow::anyhow!("full"))
    }
    pub fn import(&mut self, g: &Game, replace: bool) -> Result<Game> {
        let data = serde_json::to_vec(g)?;
        Game::decode(std::str::from_utf8(&data)?)?;
        let id = if replace {
            let prior = self.load(self.slot)?;
            durable(&self.backup(), &serde_json::to_vec(&prior)?)?;
            self.slot
        } else {
            self.free()?
        };
        durable(&self.path(id), &data)?;
        if id == self.slot {
            Ok(g.clone())
        } else {
            self.select(id)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_interaction_can_be_reached() {
        let mut g = Game::default();
        let mut m = Motion::default();
        for s in (0..5)
            .map(Spot::House)
            .chain((0..6).map(Spot::Plot))
            .chain([
                Spot::Cow,
                Spot::Hen,
                Spot::Flower,
                Spot::Garden,
                Spot::Fox,
                Spot::Relic,
            ])
        {
            m.go(&g, Some(s), Vec2::ZERO);
            assert!(m.goal.is_some(), "{s:?}");
            assert!(
                (0..800).any(|_| m.step(&mut g, Vec2::ZERO, 0.02) == Some(s)),
                "{s:?}"
            );
        }
    }
    #[test]
    fn find_once_and_grow() {
        let mut g = Game::default();
        let mut m = Motion::default();
        let c = Camera::default();
        assert_eq!(g.pick(c, c.project(FLOWER, 1.)), Some(Spot::Flower));
        assert_ne!(g.pick(c, c.project(ROCK, 0.6)), Some(Spot::Flower));
        assert!(!g.discover(Spot::Flower));
        m.go(&g, Some(Spot::Flower), Vec2::ZERO);
        for _ in 0..300 {
            if let Some(s) = m.step(&mut g, Vec2::ZERO, 0.02) {
                assert!(g.discover(s))
            }
        }
        assert!(g.found && !g.discover(Spot::Flower));
        assert!(g.waterfall);
        let json = serde_json::to_string(&g).unwrap();
        let mut g = Game::decode(&json).unwrap();
        g.joe = Spot::Garden.approach().into();
        assert!(g.discover(Spot::Garden));
        g.tick(13.);
        assert!(g.discover(Spot::Garden));
        assert_eq!(g.book(), 3);
    }
    #[test]
    fn old_farm_keeps_progress_when_the_new_market_blocks_joe() {
        let mut old = serde_json::to_value(Game::default()).unwrap();
        old["version"] = 1.into();
        old["joe"] = serde_json::json!([0.0, 3.0]);
        old["farm"]["coins"] = 114.into();
        old.as_object_mut().unwrap().remove("market");
        let g = Game::decode(&old.to_string()).unwrap();
        assert_eq!(g.farm.coins, 114);
        assert!(walkable(g.joe.into()));
        assert_eq!(g.market.trays, 24);
    }
    #[test]
    fn separate_backup() {
        let d = std::env::temp_dir().join(format!(
            "joe-save-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let (mut store, mut a) = Store::open(d.clone()).unwrap();
        a.farm.coins = 37;
        store.save(&a).unwrap();
        let mut b = Game::default();
        b.farm.coins = 25;
        store.import(&b, true).unwrap();
        store.save(&b).unwrap();
        assert!(Game::decode("{").is_err());
        assert!(store.load(0).unwrap().farm.coins == 25);
        let old = store.previous().unwrap();
        store.import(&old, false).unwrap();
        let (store, c) = Store::open(d.clone()).unwrap();
        assert_eq!(c.farm.coins, 37);
        assert_eq!(store.load(0).unwrap().farm.coins, 25);
        fs::remove_dir_all(d).unwrap()
    }
}
