//! Pick from the same camera as the original press. Local volumes follow
//! their scene anchors, while finger tolerance stays in logical HUD points.
use crate::{
    assets, bazaar,
    camera::Camera,
    game::{self, Game, Spot},
    hud::{Cmd, Panel},
    level::{Bounds, market, scene, view},
    market::Station,
};
use anyhow::{Result, ensure};
use glam::{Vec2, vec2};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Settings {
    version: u8,
    units: String,
    screen_units: String,
    world_slop: f32,
    button_slop: f32,
    min_radius: f32,
    margin: f32,
    customer: Customer,
    cash: Volume,
    crates: Volume,
    henhouse: Volume,
    fence_height: f32,
    pad_surface: f32,
    crops: Volume,
    walls_height: f32,
    roof: Volume,
    mill: Volume,
}

#[derive(Deserialize)]
struct Customer {
    height: f32,
    radii: Vec2,
    at_counter: f32,
}

#[derive(Deserialize, Clone, Copy)]
struct Volume {
    bounds: Bounds,
    height: f32,
}

static DATA: OnceLock<Settings> = OnceLock::new();

fn load() -> Result<Settings> {
    let s: Settings = assets::load("targeting.json")?;
    ensure!(
        s.version == 1 && s.units == "m" && s.screen_units == "hud_points",
        "targeting.json: version / units"
    );
    ensure!(
        s.world_slop > 0. && s.button_slop >= s.world_slop && s.min_radius > 0. && s.margin >= 0.,
        "targeting.json: tap tolerance"
    );
    ensure!(
        s.customer.height > 0.
            && s.customer.radii.min_element() > 0.
            && s.customer.at_counter > 0.
            && s.customer.at_counter <= s.customer.radii.x,
        "targeting.json: customer"
    );
    for (name, v) in [
        ("cash", s.cash),
        ("crates", s.crates),
        ("henhouse", s.henhouse),
        ("crops", s.crops),
        ("roof", s.roof),
        ("mill", s.mill),
    ] {
        ensure!(
            v.bounds.0.cmplt(v.bounds.1).all() && v.height > 0.,
            "targeting.json: {name}"
        );
    }
    ensure!(
        s.fence_height > 0. && s.pad_surface >= 0. && s.walls_height > 0.,
        "targeting.json: fence_height / pad_surface / walls_height"
    );
    Ok(s)
}
pub fn init() -> Result<()> {
    if DATA.get().is_none() {
        let _ = DATA.set(load()?);
    }
    Ok(())
}
fn settings() -> &'static Settings {
    DATA.get_or_init(|| load().expect("targeting.json"))
}
pub fn world_slop() -> f32 {
    settings().world_slop.max(view().drag_threshold)
}
pub fn button_slop() -> f32 {
    settings().button_slop
}

struct Ray {
    ground: Vec2,
    per_height: Vec2,
}
impl Ray {
    fn at(&self, y: f32) -> Vec2 {
        self.ground + self.per_height * y
    }
    // The projected box has three pairs of parallel edges. Test both
    // ground axes and the camera's horizontal axis to include its sides.
    fn hits(&self, origin: Vec2, bounds: Bounds, height: f32) -> bool {
        let mid = origin + (bounds.0 + bounds.1) * 0.5;
        let half = (bounds.1 - bounds.0) * 0.5;
        let offset = self.per_height * (height * 0.5);
        let d = self.ground + offset - mid;
        d.abs().cmple(half + offset.abs()).all()
            && view().right.dot(d).abs() <= view().right.abs().dot(half)
    }
    fn covers(&self, origin: Vec2, v: Volume) -> bool {
        self.hits(origin, v.bounds, v.height)
    }
}

pub fn pick(g: &Game, cam: Camera, p: Vec2) -> Option<Cmd> {
    let s = settings();
    let m = market();
    let ray = Ray {
        ground: cam.ground(p),
        per_height: view().back() * (view().rise() / view().slope),
    };
    let station = g.station_at(cam, p);
    let table = &m.counter;
    if g.market.due > 0
        && (station == Some(Station::Till) || ray.covers(Station::Till.pos(), s.cash))
    {
        return Some(Cmd::Visit(Station::Till));
    }
    let counter = matches!(station, Some(Station::Till | Station::Counter))
        || ray.hits(table.pos, table.block, table.height);
    // Keep the table visible between adjacent bodies. Outside the table
    // the nearest waiting shopper gets the full, forgiving hit area.
    let buyer = &s.customer;
    let width = if counter {
        buyer.at_counter
    } else {
        buyer.radii.x
    };
    if let Some((i, _)) = g
        .market
        .buyers
        .iter()
        .enumerate()
        .filter(|(_, b)| b.away == 0)
        .filter_map(|(i, _)| {
            let d = (p - cam.project(bazaar::buyer_pos(i), buyer.height)).abs() / cam.scale();
            (d.x <= width && d.y <= buyer.radii.y).then_some((i, d.x))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
    {
        return Some(Cmd::Customer(i));
    }
    if counter {
        return Some(Cmd::Visit(Station::Counter));
    }
    let coop = &m.coop;
    if station == Some(Station::Coop)
        || ray.covers(coop.pos, s.crates)
        || ray.covers(coop.pos, s.henhouse)
        || ray.hits(coop.pos, coop.block, s.fence_height)
    {
        return Some(Cmd::Visit(Station::Coop));
    }
    for (i, &pad) in m.pads.iter().enumerate() {
        if station == Some(Station::Pad(i))
            || (ray.at(s.pad_surface) - pad).abs().max_element() <= m.pad_pick
            || (g.market.open(i) && ray.covers(pad, s.crops))
        {
            return Some(Cmd::Visit(Station::Pad(i)));
        }
    }

    // Test the whole tilted bed, including the corners. The half-step
    // between adjacent plots forms their common edge.
    let d = &scene().pick;
    let soil = ray.at(d.plot[0]);
    for i in 0..g.farm.plots.len() {
        if (soil - game::field(i))
            .abs()
            .cmple(scene().field_step * 0.5)
            .all()
        {
            return Some(Cmd::Go(Spot::Plot(i)));
        }
    }
    let nearby = |pos, [h, x, y]: [f32; 3]| {
        let r = (vec2(x, y) * cam.scale() + Vec2::splat(s.margin)).max(Vec2::splat(s.min_radius));
        ((p - cam.project(pos, h)) / r).length_squared() <= 1.
    };
    let [height, radius] = d.lene;
    if g.found && !g.farm.staff[3] && nearby(game::lene(), [height, radius, radius]) {
        return Some(Cmd::Menu(Panel::Worker(3)));
    }
    if let Some(target) = g.pick(cam, p) {
        return Some(match target {
            Spot::Hen => Cmd::Visit(Station::Coop),
            _ => Cmd::Go(target),
        });
    }
    for (spot, area) in [
        (Spot::Cow, d.cow),
        (Spot::Fox, d.fox),
        (Spot::Garden, if g.planted { d.planted } else { d.garden }),
        (Spot::Flower, d.flower),
        (Spot::Relic, d.relic),
    ] {
        if (spot != Spot::Flower || !g.found)
            && (spot != Spot::Relic || !g.relic)
            && nearby(spot.pos(), area)
        {
            return Some(Cmd::Go(spot));
        }
    }
    let half = scene().blocking.house;
    scene()
        .buildings
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            if b.id == "mill" {
                ray.covers(b.pos, s.mill)
            } else {
                ray.hits(b.pos, Bounds(-half, half), s.walls_height) || ray.covers(b.pos, s.roof)
            }
        })
        .max_by(|(_, a), (_, b)| Camera::depth(a.pos, 0.).total_cmp(&Camera::depth(b.pos, 0.)))
        .map(|(i, _)| Cmd::Go(Spot::House(i)))
}
