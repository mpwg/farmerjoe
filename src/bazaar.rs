//! Loaded local meshes and short-lived visual transfers. Only market.rs moves inventory.
use crate::{
    assets,
    game::{Game, Motion},
    geo::Scene,
    level::market,
    market::{Event, Goods, Market, Station, TURNOVER_SECONDS, lanes},
    models,
};
use anyhow::{Context, Result, ensure};
use glam::{Vec2, Vec3, vec2};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    f32::consts::{PI, TAU},
    sync::OnceLock,
};
pub struct Transfer {
    pub event: Event,
    pub age: f32,
    pub pos: Vec2,
    pub yaw: f32,
    pub level: usize,
}

#[derive(Deserialize)]
struct Sheet {
    version: u32,
    units: String,
    models: BTreeMap<String, Vec<Part>>,
}
#[derive(Deserialize, Clone, Copy)]
enum Part {
    Box(Vec3, Vec3, Vec3, u32),
    Ball(Vec3, Vec3, u32),
    Triangle(Vec3, Vec3, Vec3, u32),
    Tube(Vec3, Vec3, f32, f32, u32),
    Shade(Vec3, Vec2),
}
impl Part {
    fn valid(self) -> bool {
        match self {
            Part::Box(p, d, r, _) => p.is_finite() && d.min_element() > 0. && r.is_finite(),
            Part::Ball(p, d, _) => p.is_finite() && d.min_element() > 0.,
            Part::Triangle(a, b, c, _) => (b - a).cross(c - a).length_squared() > f32::EPSILON,
            Part::Tube(a, b, r, s, _) => a != b && r > 0. && s >= 0.,
            Part::Shade(p, d) => p.is_finite() && d.min_element() > 0.,
        }
    }
}
#[derive(Deserialize)]
struct Settings {
    version: u32,
    units: String,
    time: String,
    angles: String,
    file: String,
    crates: [String; 3],
    coin: String,
    locked: String,
    soil: String,
    plant: [String; 2],
    ripe: [String; 2],
    pallet: Vec3,
    layer: f32,
    plant_stride: Vec2,
    wind: Vec2,
    sway: [f32; 4],
    grip: Vec2,
    wobble: [f32; 4],
    spin: f32,
    till_stride: Vec3,
    coin_step: f32,
    shopper: Shopper,
    animation: Animation,
}
#[derive(Deserialize)]
struct Shopper {
    pause: f32,
    inbound: f32,
    offset: f32,
    fan: f32,
    exit: f32,
    turn: f32,
    facing: f32,
    phase: f32,
    basket: Vec3,
    radius: f32,
    colors: [u32; 3],
    shelf: f32,
}
#[derive(Deserialize)]
struct Animation {
    duration: f32,
    arc: f32,
    coin_height: f32,
    crop_height: f32,
    burst: f32,
}
struct Art {
    settings: Settings,
    models: Sheet,
}
static ART: OnceLock<Art> = OnceLock::new();
pub fn init() -> Result<()> {
    if ART.get().is_some() {
        return Ok(());
    }
    let cfg: Settings = assets::load("market/motion.json")?;
    ensure!(
        cfg.version == 1
            && cfg.units == "m"
            && cfg.time == "s"
            && cfg.angles == "rad"
            && cfg.layer > 0.
            && cfg.animation.duration > 0.
            && cfg.shopper.inbound > 0.
            && cfg.shopper.pause >= cfg.animation.duration
            && cfg.shopper.inbound + cfg.shopper.pause < TURNOVER_SECONDS,
        "market/motion.json: units or motion"
    );
    let sheet: Sheet = assets::load(&cfg.file)?;
    ensure!(
        sheet.version == 1 && sheet.units == "m",
        "{}: version or units",
        cfg.file
    );
    let m = market();
    for key in [
        &m.coop.model,
        &m.counter.model,
        &cfg.coin,
        &cfg.locked,
        &cfg.soil,
    ]
    .into_iter()
    .chain(&cfg.crates)
    .chain(&cfg.plant)
    .chain(&cfg.ripe)
    {
        let parts = sheet
            .models
            .get(key)
            .with_context(|| format!("{} missing {key}", cfg.file))?;
        ensure!(
            !parts.is_empty() && parts.iter().all(|p| p.valid()),
            "{} model {key}",
            cfg.file
        )
    }
    let _ = ART.set(Art {
        settings: cfg,
        models: sheet,
    });
    Ok(())
}
fn art() -> &'static Art {
    ART.get().expect("market assets")
}
pub fn duration() -> f32 {
    art().settings.animation.duration
}
fn model(s: &mut Scene, id: &str, p: Vec2, y: f32, yaw: f32) {
    let (a, b) = yaw.sin_cos();
    let at = |q: Vec3| [p.x + b * q.x + a * q.z, y + q.y, p.y + b * q.z - a * q.x];
    for part in &art().models.models[id] {
        match *part {
            Part::Box(q, d, r, c) => s.rotated(at(q), d.into(), r.x, r.y + yaw, r.z, c),
            Part::Ball(q, d, c) => s.ball(at(q), d.into(), c),
            Part::Triangle(q, v, w, c) => s.triangle(at(q), at(v), at(w), c),
            Part::Tube(q, v, r, t, c) => s.tube(at(q), at(v), r, t, c),
            Part::Shade(q, d) => {
                let [x, _, z] = at(q);
                s.shade(x, z, d.x, d.y)
            }
        }
    }
}
fn box_of(s: &mut Scene, p: Vec2, y: f32, yaw: f32, item: Goods) {
    model(s, &art().settings.crates[item as usize], p, y, yaw)
}
fn tray(n: u8) -> (Vec2, f32) {
    let cfg = &art().settings;
    let v = cfg.pallet;
    let p = market().coop.pos
        + vec2(
            ((n % 3) as f32 - 1.) * v.x,
            (((n / 3) % 2) as f32 - 0.5) * v.z,
        );
    (p, v.y + f32::from(n / 6) * cfg.layer)
}
fn coop(s: &mut Scene, trays: u8, t: f32) {
    let c = &market().coop;
    model(s, &c.model, c.pos, 0., 0.);
    let [dx, dz, rate, phase] = art().settings.sway;
    for (i, p) in c.hens.iter().enumerate() {
        let a = t + i as f32;
        let q = c.pos + *p + vec2(dx * a.sin(), dz * (a * rate).cos());
        models::hen(s, q.x, q.y, t + i as f32 * phase);
    }
    for n in 0..trays {
        let (p, y) = tray(n);
        box_of(s, p, y, 0., Goods::Eggs)
    }
}
fn checkout(s: &mut Scene, m: &Market, t: f32, effects: &[Transfer]) {
    let c = &market().counter;
    let cfg = &art().settings;
    let v = cfg.till_stride;
    model(s, &c.model, c.pos, 0., 0.);
    for i in 0..m.due.div_ceil(2).min(30) {
        let p = c.pos
            + c.till
            + vec2(
                ((i % 3) as f32 - 1.) * v.x,
                if i % 6 < 3 { -v.z / 2. } else { v.z / 2. },
            );
        model(s, &cfg.coin, p, v.y + cfg.coin_step * (i / 6) as f32, 0.)
    }
    let d = &cfg.shopper;
    for (i, buyer) in m.buyers.iter().enumerate() {
        let remaining = m.return_in(buyer);
        let leaving = remaining > d.inbound;
        let depart = TURNOVER_SECONDS - d.pause;
        let f = if leaving {
            ((depart - remaining) / (depart - d.inbound)).max(0.)
        } else {
            remaining / d.inbound
        };
        let id = (i as u32 + buyer.deals.wrapping_sub(u32::from(leaving)) % 6) % 6;
        let lane = lanes()[i];
        let offset = i as f32 - (c.lanes.len() - 1) as f32 / 2.;
        let x = lane + offset * d.fan * f;
        let p = vec2(x, c.pos.y + d.offset + f * d.exit);
        let yaw = if leaving {
            PI * (1. - (f * d.turn).min(1.))
        } else {
            PI + offset * d.facing
        };
        let walk = f32::from(f > 0.);
        models::customer(s, x, p.y, yaw, walk, t + i as f32 * d.phase, id as u8);
        if let Some(item) = buyer.item {
            if f == 0. {
                let flying = effects
                    .iter()
                    .filter(|fx| {
                        matches!(fx.event,Event::Sold(index,_) if index==i)
                            && fx.age < duration() * 0.5
                    })
                    .count();
                for layer in 0..usize::from(buyer.quantity).saturating_sub(flying) {
                    box_of(
                        s,
                        vec2(lane, c.pos.y),
                        d.shelf + cfg.layer * layer as f32,
                        0.,
                        item,
                    )
                }
            } else if leaving {
                let col = d.colors[item as usize];
                let arm = d.basket;
                let center = p + vec2(
                    yaw.cos() * arm.x + yaw.sin() * arm.z,
                    yaw.cos() * arm.z - yaw.sin() * arm.x,
                );
                for dx in [-d.radius, d.radius] {
                    s.ball([center.x + dx, arm.y, center.y], [d.radius * 2.; 3], col)
                }
            }
        }
    }
}
fn fields(s: &mut Scene, m: &Market, t: f32) {
    let d = &art().settings;
    for (i, &pad) in market().pads.iter().enumerate() {
        if !m.open(i) {
            model(s, &d.locked, pad, 0., 0.);
            continue;
        }
        model(s, &d.soil, pad, 0., 0.);
        for n in 0..6 {
            let pos = pad + vec2((n % 3) as f32 - 1., (n / 3) as f32 - 0.5) * d.plant_stride;
            let turn = (t * d.wind.y + n as f32).sin() * d.wind.x;
            model(s, &d.plant[i], pos, 0., turn);
            if n < m.ripe[i] {
                model(s, &d.ripe[i], pos, 0., turn)
            }
        }
    }
}
fn grip(p: Vec2, yaw: f32, level: usize) -> (Vec2, f32) {
    let d = &art().settings;
    (
        p + vec2(yaw.sin(), yaw.cos()) * d.grip.x,
        d.grip.y + d.layer * level as f32,
    )
}
pub fn draw(s: &mut Scene, g: &Game, m: &Motion, t: f32, effects: &[Transfer]) {
    let cfg = &art().settings;
    let market = &g.market;
    coop(s, market.trays, t);
    checkout(s, market, t, effects);
    fields(s, market, t);
    let [x, z] = g.joe;
    let walk = f32::from(m.moving);
    if market.load.is_empty() {
        models::joe(s, x, z, m.yaw, walk, t, 0)
    } else {
        models::carrier(s, x, z, m.yaw, walk, t, 0);
        let [idle, step, rate, lag] = cfg.wobble;
        for (i, &item) in market.load.iter().enumerate() {
            let (mut p, mut y) = grip(g.joe.into(), m.yaw, i);
            let mut yaw = m.yaw;
            if let Some(fx) = effects
                .iter()
                .rev()
                .find(|f| f.level == i + 1 && f.event == Event::Lift(item))
            {
                let (from, h) = match item {
                    Goods::Eggs => tray(market.trays),
                    Goods::Tomato => (Station::Pad(0).pos(), cfg.animation.crop_height),
                    Goods::Grain => (Station::Pad(1).pos(), cfg.animation.crop_height),
                };
                let k = (fx.age / duration() * 2.).min(1.);
                p = from.lerp(p, k);
                y = h + (y - h) * k + cfg.animation.arc * (PI * k).sin();
                yaw *= k;
            }
            let sway = (rate * t - i as f32 * lag).sin() * (idle + step * walk);
            p += vec2(m.yaw.cos(), -m.yaw.sin()) * sway * i as f32;
            box_of(
                s,
                p,
                y,
                yaw + cfg.spin * (rate * t + i as f32 * lag).sin(),
                item,
            )
        }
    }
    for f in effects {
        let k = f.age / duration();
        let lift = (PI * k).sin() * cfg.animation.arc;
        let coin = |s: &mut Scene, a: Vec2, b: Vec2| {
            model(
                s,
                &cfg.coin,
                a.lerp(b, k),
                cfg.animation.coin_height + lift,
                k * TAU,
            )
        };
        match f.event {
            Event::Sold(i, item) => {
                let (start, h) = grip(f.pos, f.yaw, f.level);
                let end = vec2(lanes()[i], Station::Counter.pos().y);
                let ratio = (k * 2.).min(1.);
                if k < 0.5 {
                    box_of(
                        s,
                        start.lerp(end, ratio),
                        h + (cfg.shopper.shelf - h) * ratio
                            + cfg.animation.arc * (PI * ratio).sin(),
                        f.yaw * (1. - ratio),
                        item,
                    )
                } else {
                    model(
                        s,
                        &cfg.coin,
                        end.lerp(Station::Till.pos(), (k - 0.5) * 2.),
                        cfg.animation.coin_height + lift,
                        k * TAU,
                    );
                }
            }
            Event::Pay(i) => coin(s, f.pos, Station::Pad(i).pos()),
            Event::Collect(_) => coin(s, Station::Till.pos(), f.pos),
            Event::Built(i) => {
                for j in 0..10 {
                    let a = j as f32 * TAU / 10.;
                    let p =
                        Station::Pad(i).pos() + vec2(a.sin(), a.cos()) * k * cfg.animation.burst;
                    model(s, &cfg.coin, p, lift, k * TAU)
                }
            }
            _ => {}
        }
    }
}
