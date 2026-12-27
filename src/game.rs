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

use crate::level::{market, scene};
pub const DISCOVERIES: u32 = 5;
pub const FESTIVAL_COINS: u32 = 12;
const BLOOM_SECONDS: f32 = 12.;
pub fn bridge() -> f32 {
    scene().river.bridge
}
pub fn river(z: f32) -> f32 {
    let [x, a, k, _] = scene().river.curve;
    x + a * (k * z).sin()
}
pub fn flower() -> Vec2 {
    scene().flower
}
pub fn garden() -> Vec2 {
    scene().garden
}
pub fn house() -> [Vec2; 5] {
    scene().buildings.each_ref().map(|b| b.pos)
}
pub fn cow() -> Vec2 {
    scene().cow
}
pub fn fox() -> Vec2 {
    scene().fox
}
pub fn rock() -> Vec2 {
    scene().rock
}
pub fn relic() -> Vec2 {
    scene().relic
}
pub fn relic_home() -> Vec2 {
    scene().relic_home
}
pub fn lene() -> Vec2 {
    scene().lene
}
pub fn field(i: usize) -> Vec2 {
    let c = scene().field_columns;
    scene().field_origin + scene().field_step * vec2((i % c) as f32, (i / c) as f32)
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
            Self::Flower => flower(),
            Self::Garden => garden(),
            Self::House(i) => house()[i],
            Self::Plot(i) => field(i),
            Self::Cow => cow(),
            Self::Hen => market().coop.pos,
            Self::Fox => fox(),
            Self::Relic => relic(),
        }
    }
    fn approach(self) -> Vec2 {
        self.pos()
            + match self {
                Self::House(_) => scene().approach.house,
                Self::Cow => scene().approach.cow,
                Self::Hen => market().coop.approach,
                Self::Fox => scene().approach.fox,
                Self::Plot(_) => scene().approach.plot,
                _ => scene().approach.find,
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
    #[serde(default)]
    pub festival: bool,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            version: 2,
            farm: Farm::default(),
            market: Market::default(),
            joe: scene().spawn.into(),
            found: false,
            planted: false,
            growth: 0.,
            butterfly: false,
            fox: false,
            waterfall: false,
            relic: false,
            festival: false,
        }
    }
}
impl Game {
    pub fn decode(data: &str) -> Result<Self> {
        ensure!(data.len() <= 1024 * 1024, "size");
        let mut g: Self = serde_json::from_str(data)?;
        // The new coop and the long counter occupy previously walkable land.
        if g.version == 1 {
            ensure!(scene().bounds.contains(g.joe.into()), "position");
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
                && (!g.festival || g.book() == DISCOVERIES)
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
    /// Old farms and out-of-order discoveries use the same route as new ones.
    pub fn next_find(&self) -> Option<Spot> {
        if !self.found || !self.waterfall {
            Some(Spot::Flower)
        } else if !self.planted {
            Some(Spot::Garden)
        } else if !self.fox {
            Some(Spot::Fox)
        } else if !self.relic {
            Some(Spot::Relic)
        } else if !self.butterfly {
            Some(Spot::Garden)
        } else {
            None
        }
    }
    pub fn bloom_left(&self) -> u32 {
        ((1. - self.growth) * BLOOM_SECONDS).ceil() as u32
    }
    pub fn celebrate(&mut self) -> bool {
        if self.festival || self.book() != DISCOVERIES {
            return false;
        }
        self.festival = true;
        self.farm.coins = self.farm.coins.saturating_add(FESTIVAL_COINS);
        true
    }
    pub fn tick(&mut self, dt: f32) {
        self.farm.tick(dt);
        self.grow(dt)
    }
    fn grow(&mut self, dt: f32) {
        if self.planted {
            self.growth = (self.growth + dt / BLOOM_SECONDS).min(1.);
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
        if s.approach().distance(self.joe.into()) > scene().approach.reach {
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
        let m = market();
        let [height, x, y] = m.coop.face;
        if (q - m.coop.pos).abs().cmple(m.coop.pick).all()
            || ((p - cam.project(m.coop.pos, height)) / (cam.scale() * vec2(x, y))).length_squared()
                < 1.
        {
            return Some(Station::Coop);
        }
        let table = cam
            .ground(p + Vec2::Y * crate::level::view().rise() * m.counter.height * cam.scale())
            - m.counter.pos;
        if m.counter.pick.contains(table) {
            return Some(if table.x < m.counter.cash_edge {
                Station::Till
            } else {
                Station::Counter
            });
        }
        m.pads
            .iter()
            .position(|pad| (*pad - q).abs().max_element() < m.pad_pick)
            .map(Station::Pad)
    }
    pub fn pick(&self, cam: Camera, p: Vec2) -> Option<Spot> {
        let mut best = None;
        let mut near = f32::MIN;
        let mut zone = |s: Option<Spot>, pos: Vec2, [y, w, h]: [f32; 3]| {
            let r = vec2(w, h) * cam.scale();
            if ((p - cam.project(pos, y)) / r.max(Vec2::splat(scene().pick.minimum)))
                .length_squared()
                <= 1.
            {
                let d = Camera::depth(pos, y);
                if d >= near {
                    best = s;
                    near = d;
                }
            }
        };
        let d = &scene().pick;
        for (i, q) in house().iter().enumerate() {
            zone(Some(Spot::House(i)), *q, d.house)
        }
        for i in 0..6 {
            zone(Some(Spot::Plot(i)), field(i), d.plot)
        }
        zone(Some(Spot::Cow), cow(), d.cow);
        for pos in market().coop.hens {
            zone(Some(Spot::Hen), market().coop.pos + pos, d.hen)
        }
        zone(Some(Spot::Fox), fox(), d.fox);
        zone(
            Some(Spot::Garden),
            garden(),
            if self.planted { d.planted } else { d.garden },
        );
        if !self.found {
            zone(Some(Spot::Flower), flower(), d.flower)
        }
        if !self.relic {
            zone(Some(Spot::Relic), relic(), d.relic)
        }
        zone(None, rock(), d.rock);
        best
    }
}
pub fn walkable(p: Vec2) -> bool {
    scene().walkable(p)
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
    let step = scene().grid;
    let bounds = scene().bounds;
    let origin = (bounds.0 / step).floor() * step;
    let dims = ((bounds.1 - origin) / step).ceil().as_uvec2() + glam::UVec2::ONE;
    let w = dims.x as usize;
    let n = w * dims.y as usize;
    let stride = w as isize;
    let world = |i: usize| origin + vec2((i % w) as f32, (i / w) as f32) * step;
    let mut parent = vec![usize::MAX; n];
    let mut q = VecDeque::new();
    for (i, p) in parent.iter_mut().enumerate() {
        let v = world(i);
        if v.distance_squared(start) < 3.5 * step * step && clear(start, v) {
            *p = i;
            q.push_back(i);
        }
    }
    while let Some(i) = q.pop_front() {
        let a = world(i);
        if a.distance_squared(end) < 4. * step * step && clear(a, end) {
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
        for d in [
            1,
            -1,
            stride,
            -stride,
            stride + 1,
            -stride - 1,
            stride - 1,
            1 - stride,
        ] {
            let j = i.wrapping_add_signed(d);
            if j < n
                && parent[j] == usize::MAX
                && a.distance_squared(world(j)) < 2.1 * step * step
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
        let step = dt.min(0.1) * scene().speed;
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
        if pos.x > scene().discover_beyond.x && pos.y < scene().discover_beyond.y {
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
        assert_eq!(
            g.pick(c, c.project(flower(), scene().pick.flower[0])),
            Some(Spot::Flower)
        );
        assert_ne!(
            g.pick(c, c.project(rock(), scene().pick.rock[0])),
            Some(Spot::Flower)
        );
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
        old["joe"] = serde_json::json!(market().counter.pos);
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
