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

const MOTION: &str = "market/motion.json";

pub struct Transfer {
    pub event: Event,
    pub age: f32,
    pub pos: Vec2,
    pub yaw: f32,
    pub level: usize,
    pub from_stock: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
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
        let (valid, rgb) = match self {
            Part::Box(p, d, r, rgb) => (
                p.is_finite() && d.is_finite() && d.min_element() > 0. && r.is_finite(),
                rgb,
            ),
            Part::Ball(p, d, rgb) => (p.is_finite() && d.is_finite() && d.min_element() > 0., rgb),
            Part::Triangle(a, b, c, rgb) => {
                let area = (b - a).cross(c - a).length_squared();
                (area.is_finite() && area > f32::EPSILON, rgb)
            }
            Part::Tube(a, b, r, s, rgb) => (
                a != b
                    && (a - b).is_finite()
                    && r.is_finite()
                    && s.is_finite()
                    && r > 0.
                    && s >= 0.,
                rgb,
            ),
            Part::Shade(p, d) => return p.is_finite() && d.is_finite() && d.min_element() > 0.,
        };
        valid && rgb <= 0xffffff
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    version: u32,
    units: String,
    time: String,
    angles: String,
    file: String,
    crate_model: String,
    goods: [Product; 7],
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
    festival: Festival,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Product {
    model: String,
    height: f32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Festival {
    bunting: String,
    balloons: [Bouquet; 2],
    rate: f32,
    sway: f32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bouquet {
    model: String,
    anchor: Vec3,
    phase: f32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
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
    basket_swing: Vec2,
    basket_scale: f32,
    shelf: f32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Animation {
    duration: f32,
    handoff: f32,
    stock: Vec3,
    arc: f32,
    coin_height: f32,
    crop_height: f32,
    burst: f32,
    burst_count: u8,
}
struct Art {
    settings: Settings,
    models: Sheet,
}
static ART: OnceLock<Art> = OnceLock::new();
pub fn init() -> Result<()> {
    if ART.get().is_none() {
        let _ = ART.set(load()?);
    }
    Ok(())
}
fn load() -> Result<Art> {
    let cfg: Settings = assets::load(MOTION)?;
    let sheet: Sheet = assets::load(&cfg.file)?;
    validate(&cfg, &sheet)?;
    Ok(Art {
        settings: cfg,
        models: sheet,
    })
}
fn validate(cfg: &Settings, sheet: &Sheet) -> Result<()> {
    ensure!(
        cfg.version == 2 && cfg.units == "m" && cfg.time == "s" && cfg.angles == "rad",
        "{MOTION}: version or units"
    );
    ensure!(
        cfg.layer > 0.
            && cfg.pallet.min_element() > 0.
            && cfg.plant_stride.min_element() > 0.
            && cfg.grip.min_element() > 0.
            && cfg.till_stride.min_element() > 0.
            && cfg.coin_step > 0.
            && cfg.animation.duration > 0.
            && cfg.animation.handoff > 0.
            && cfg.animation.handoff < 1.
            && cfg.animation.stock.is_finite()
            && cfg.animation.arc > 0.
            && cfg.animation.burst > 0.
            && cfg.animation.burst_count > 0,
        "{MOTION}: invalid crate or transfer animation"
    );
    ensure!(
        cfg.shopper.offset > 0.
            && cfg.shopper.exit > 0.
            && cfg.shopper.shelf > 0.
            && cfg.shopper.basket_swing.y > 0.
            && cfg.shopper.basket_scale > 0.
            && cfg.shopper.basket_scale < 1.
            && cfg.shopper.inbound > 0.
            && cfg.shopper.pause >= cfg.animation.duration
            && cfg.shopper.inbound + cfg.shopper.pause < TURNOVER_SECONDS,
        "{MOTION}: invalid shopper motion"
    );
    ensure!(
        cfg.festival.rate > 0. && (0. ..=PI).contains(&cfg.festival.sway),
        "{MOTION}: invalid festival motion"
    );
    for b in &cfg.festival.balloons {
        ensure!(
            b.anchor.is_finite() && b.phase.is_finite(),
            "{MOTION}: invalid balloon anchor or phase for {}",
            b.model
        );
    }
    for product in &cfg.goods {
        ensure!(
            product.height > 0. && product.height.is_finite(),
            "{MOTION}: invalid crate height for {}",
            product.model
        );
    }
    ensure!(
        sheet.version == 1 && sheet.units == "m",
        "{}: version or units",
        cfg.file
    );
    let m = market();
    for key in [
        &m.coop.model,
        &m.counter.model,
        &cfg.crate_model,
        &cfg.festival.bunting,
        &cfg.coin,
        &cfg.locked,
        &cfg.soil,
    ]
    .into_iter()
    .chain(cfg.festival.balloons.iter().map(|b| &b.model))
    .chain(cfg.goods.iter().map(|good| &good.model))
    .chain(&cfg.plant)
    .chain(&cfg.ripe)
    {
        let parts = sheet
            .models
            .get(key)
            .with_context(|| format!("{} missing {key}", cfg.file))?;
        ensure!(
            !key.is_empty() && !parts.is_empty(),
            "{} empty model {key}",
            cfg.file
        );
        for (i, p) in parts.iter().enumerate() {
            ensure!(p.valid(), "{} model {key}, part {i}", cfg.file);
        }
    }
    Ok(())
}
fn art() -> &'static Art {
    ART.get_or_init(|| load().expect(MOTION))
}
pub fn buyer_pos(i: usize) -> Vec2 {
    vec2(
        lanes()[i],
        market().counter.pos.y + art().settings.shopper.offset,
    )
}
pub fn duration() -> f32 {
    art().settings.animation.duration
}
fn model(s: &mut Scene, id: &str, p: Vec2, y: f32, yaw: f32) {
    scaled_model(s, id, p, y, yaw, 1.);
}
fn scaled_model(s: &mut Scene, id: &str, p: Vec2, y: f32, yaw: f32, scale: f32) {
    let (a, b) = yaw.sin_cos();
    let at = |q: Vec3| {
        let q = q * scale;
        [p.x + b * q.x + a * q.z, y + q.y, p.y + b * q.z - a * q.x]
    };
    for part in &art().models.models[id] {
        match *part {
            Part::Box(q, d, r, c) => s.rotated(at(q), (d * scale).into(), r.x, r.y + yaw, r.z, c),
            Part::Ball(q, d, c) => s.ball(at(q), (d * scale).into(), c),
            Part::Triangle(q, v, w, c) => s.triangle(at(q), at(v), at(w), c),
            Part::Tube(q, v, r, t, c) => s.tube(at(q), at(v), r * scale, t * scale, c),
            Part::Shade(q, d) => {
                let [x, _, z] = at(q);
                s.shade(x, z, d.x * scale, d.y * scale)
            }
        }
    }
}
fn box_of(s: &mut Scene, p: Vec2, y: f32, yaw: f32, item: Goods) {
    let cfg = &art().settings;
    model(s, &cfg.crate_model, p, y, yaw);
    model(s, &cfg.goods[item as usize].model, p, y, yaw);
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
fn decorate(s: &mut Scene, p: Vec2, t: f32) {
    let d = &art().settings.festival;
    model(s, &d.bunting, p, 0., 0.);
    for bouquet in &d.balloons {
        let a = bouquet.anchor;
        let swing = (t * d.rate + bouquet.phase).sin() * d.sway;
        model(s, &bouquet.model, p + vec2(a.x, a.z), a.y, swing);
    }
}
fn checkout(s: &mut Scene, g: &Game, t: f32, effects: &[Transfer]) {
    let m = &g.market;
    let c = &market().counter;
    let cfg = &art().settings;
    let v = cfg.till_stride;
    model(s, &c.model, c.pos, 0., 0.);
    if g.festival {
        decorate(s, c.pos, t);
    }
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
        let offset = i as f32 - (c.lanes.len() - 1) as f32 / 2.;
        let p = buyer_pos(i) + vec2(offset * d.fan, d.exit) * f;
        let yaw = if leaving {
            PI * (1. - (f * d.turn).min(1.))
        } else {
            PI + offset * d.facing
        };
        let walk = f32::from(f > 0.);
        let phase = t + i as f32 * d.phase;
        models::customer(s, p.x, p.y, yaw, walk, phase, id as u8);
        if let Some(item) = buyer.item {
            let product = &cfg.goods[item as usize];
            if f == 0. {
                let flying = effects
                    .iter()
                    .filter(|fx| {
                        fx.event == Event::Sold(i, item)
                            && fx.age < duration() * cfg.animation.handoff
                    })
                    .count();
                for layer in 0..usize::from(buyer.quantity).saturating_sub(flying) {
                    box_of(
                        s,
                        vec2(p.x, c.pos.y),
                        d.shelf + product.height * layer as f32,
                        0.,
                        item,
                    )
                }
            } else if leaving {
                let mut arm = d.basket;
                arm.z += d.basket_swing.x * (phase * d.basket_swing.y).sin();
                let center = p + vec2(
                    yaw.cos() * arm.x + yaw.sin() * arm.z,
                    yaw.cos() * arm.z - yaw.sin() * arm.x,
                );
                scaled_model(s, &product.model, center, arm.y, yaw, d.basket_scale);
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
    checkout(s, g, t, effects);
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
                    Goods::Milk | Goods::Carrot | Goods::Bread | Goods::Cabbage => continue,
                };
                let k = (fx.age / (duration() * cfg.animation.handoff)).min(1.);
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
    for (index, f) in effects.iter().enumerate() {
        let k = f.age / duration();
        let lift = (PI * k).sin() * cfg.animation.arc;
        match f.event {
            Event::Sold(i, item) => {
                let end = vec2(lanes()[i], Station::Counter.pos().y);
                let handoff = cfg.animation.handoff;
                if f.age < duration() * handoff {
                    // Pending sales are in delivery order, even while several
                    // crates are in the air on their way to one shopper.
                    let pending = effects[index..]
                        .iter()
                        .filter(|other| other.event == f.event)
                        .count();
                    let layer = usize::from(market.buyers[i].quantity).saturating_sub(pending);
                    let shelf = cfg.shopper.shelf + cfg.goods[item as usize].height * layer as f32;
                    let (start, h, yaw) = if f.from_stock {
                        let source = cfg.animation.stock;
                        (end + vec2(source.x, source.z), source.y, 0.)
                    } else {
                        let (start, h) = grip(f.pos, f.yaw, f.level);
                        (start, h, f.yaw)
                    };
                    let ratio = k / handoff;
                    box_of(
                        s,
                        start.lerp(end, ratio),
                        h + (shelf - h) * ratio + cfg.animation.arc * (PI * ratio).sin(),
                        yaw * (1. - ratio),
                        item,
                    )
                } else {
                    let ratio = (k - handoff) / (1. - handoff);
                    model(
                        s,
                        &cfg.coin,
                        end.lerp(Station::Till.pos(), ratio),
                        cfg.animation.coin_height + cfg.animation.arc * (PI * ratio).sin(),
                        ratio * TAU,
                    );
                }
            }
            Event::Collect(_) => model(
                s,
                &cfg.coin,
                Station::Till.pos().lerp(f.pos, k),
                cfg.animation.coin_height + lift,
                k * TAU,
            ),
            Event::Built(i) => {
                for j in 0..cfg.animation.burst_count {
                    let a = f32::from(j) * TAU / f32::from(cfg.animation.burst_count);
                    let p =
                        Station::Pad(i).pos() + vec2(a.sin(), a.cos()) * k * cfg.animation.burst;
                    model(s, &cfg.coin, p, lift, k * TAU)
                }
            }
            _ => {}
        }
    }
}
