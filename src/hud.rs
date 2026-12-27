mod canvas;
mod expedition;
mod layout;
use crate::{
    camera::Camera,
    farm::{Action, Crop, ROOM_COST},
    game::*,
    icons::{Color, Icon},
    market::{Goods, PRICES, Station, pads},
    render::Ink,
};
use Icon::*;
use anyhow::Result;
use canvas::{digits, rgba};
use glam::{Vec2, vec2};
use layout::Ui;
use std::sync::OnceLock;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Panel {
    #[default]
    World,
    Tools,
    Book,
    Map,
    Bag,
    House,
    Market,
    Order,
    Worker(usize),
    Sow(usize),
    Recipe(Action),
    Clock,
    Slots,
    Gate,
    Parent,
    Preview,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    Menu(Panel),
    Do(Action),
    Go(Spot),
    Visit(Station),
    Customer(usize),
    Fast(bool),
    Audio,
    Cancel,
    ParentCode(u32),
    Page(i32),
    Choose(u32),
    Backup,
    Import,
    Export,
    Save(bool),
    Retry,
    Look(Spot),
    Celebrate,
}
#[derive(Default)]
pub struct Canvas {
    pub strokes: Vec<Ink>,
    pub buttons: Vec<(Vec2, Vec2, Cmd)>,
    pub size: Vec2,
}

pub struct Overlay<'a> {
    pub cam: Camera,
    pub game: &'a Game,
    pub panel: Panel,
    pub t: f32,
    pub sound: bool,
    pub message: Option<(Icon, f32)>,
    pub origin: Option<Vec2>,
    pub stick: Vec2,
    pub pin: u32,
    pub challenge: (u32, u32),
    pub farms: &'a [(u32, Game)],
    pub index: usize,
    pub slot: u32,
    pub preview: Option<&'a Game>,
    pub restore: bool,
}
pub fn crop(c: Crop) -> Icon {
    match c {
        Crop::Wheat => Wheat,
        Crop::Carrot => Carrot,
        Crop::Cabbage => Cabbage,
    }
}

static HUD: OnceLock<Ui> = OnceLock::new();

pub fn init() -> Result<()> {
    if HUD.get().is_none() {
        let _ = HUD.set(Ui::load()?);
    }
    Ok(())
}

fn ui() -> &'static Ui {
    HUD.get().expect("HUD vor dem Spielstart laden")
}

pub fn stick_radius() -> f32 {
    ui().world.stick.travel
}

fn counters(c: &mut Canvas, g: &Game) {
    const PER_LEVEL: u32 = 10;
    let level = 1 + g.market.sold / PER_LEVEL;
    let progress = (g.market.sold % PER_LEVEL) as f32 / PER_LEVEL as f32;
    let coins = g.farm.coins;
    let style = &ui().world.counters;
    let white = ui().theme.colors.white;
    let background = rgba(style.background, style.alpha);
    let radius = style.height * 0.5;
    let left = style.inset;
    let label = &style.level;
    let bar = &label.progress;
    let length = (level.ilog10() as f32 * bar.extra_digit + bar.first_digit).max(bar.min_width);
    let half = vec2((bar.start.x + length + bar.end_padding) * 0.5, radius);
    c.shape(left + half, half, radius, Vec2::X, background);
    c.icon(left, &label.star, LevelStar);
    let center = left + bar.start + Vec2::X * length * 0.5;
    c.number(
        vec2(center.x, left.y + label.text_y),
        level,
        label.text_size,
        white,
    );
    let track = vec2(length, bar.height);
    c.rect(
        center,
        track + bar.border * 2.,
        bar.height * 0.5 + bar.border,
        bar.outline,
    );
    c.rect(center, track, bar.height * 0.5, bar.track);
    if progress > 0. {
        let filled = vec2(length * progress, bar.height);
        c.rect(
            left + bar.start + Vec2::X * filled.x * 0.5,
            filled,
            bar.height * 0.5,
            bar.fill,
        );
    }

    let wallet = &style.wallet;
    let width =
        wallet.padding + (digits(coins) as f32 * wallet.digit_width).max(wallet.min_text_width);
    let origin = vec2(c.size.x - style.inset.x - width, style.inset.y);
    let half = vec2(width * 0.5, radius);
    c.amount(
        origin + ui().world.shortcuts.clock,
        Glass,
        g.farm.glasses.into(),
        Cmd::Menu(Panel::Clock),
    );
    c.shape(origin + half, half, radius, Vec2::X, background);
    c.icon(origin, &wallet.coin, Coin);
    c.number(
        origin + half + wallet.text_offset,
        coins,
        wallet.text_size,
        white,
    );
}

fn plots(c: &mut Canvas, cam: Camera, g: &Game) {
    let scale = cam.scale();
    let style = &ui().world.harvest;
    if cam.width <= style.max_width_metres {
        for (i, plot) in g.farm.plots.iter().enumerate() {
            let at = cam.project(field(i), style.height_metres);
            if !at.cmpgt(style.inset).all() || !at.cmplt(c.size - style.inset).all() {
                continue;
            }
            let (ic, color) = match plot {
                crate::farm::Plot::Ready(_) => (Basket, ui().theme.colors.mint),
                crate::farm::Plot::Growing(..) => (Glass, ui().theme.colors.cream),
                crate::farm::Plot::Empty => continue,
            };
            c.round(at, style.size, ic, color, Cmd::Go(Spot::Plot(i)));
        }
    }
    let style = &ui().world.plots_metres;
    let margin = style.cull_margin * scale;
    for (i, pad) in pads().into_iter().enumerate() {
        if g.market.open(i) {
            continue;
        }
        let p = cam.project(pad, style.height);
        if p.cmplt(Vec2::splat(-margin)).any() || p.cmpgt(cam.screen + margin).any() {
            continue;
        }
        ui().atlas.icon(
            c,
            style.products[i],
            p + style.crop.at * scale,
            style.crop.size * scale,
        );
        let price = PRICES[i] - g.market.paid[i];
        let offset = vec2(style.coin_per_digit * digits(price) as f32, style.coin_y);
        ui().atlas
            .icon(c, Coin, p + offset * scale, style.coin_size * scale);
        c.number(
            p + style.price.at * scale,
            price,
            style.price.size * scale,
            ui().theme.colors.ink,
        );
    }
}

pub fn goods_icon(good: Goods) -> Icon {
    match good {
        Goods::Eggs => Egg,
        Goods::Tomato => Tomato,
        Goods::Grain => Wheat,
        Goods::Milk => Milk,
        Goods::Carrot => Carrot,
        Goods::Bread => Bread,
        Goods::Cabbage => Cabbage,
    }
}

fn customers(c: &mut Canvas, cam: Camera, g: &Game) {
    let style = &ui().world.customers;
    let colors = &ui().theme.colors;
    for i in 0..g.market.buyers.len() {
        let Some((good, needed)) = g.market.request(i) else {
            continue;
        };
        let at = cam.project(crate::bazaar::buyer_pos(i), 0.) + style.offset;
        if at.cmplt(style.inset).any() || at.cmpgt(c.size - style.inset).any() {
            continue;
        }
        let ready = g.market.available(good, &g.farm) >= usize::from(needed);
        c.round(
            at,
            style.size,
            goods_icon(good),
            if ready { colors.mint } else { colors.cream },
            Cmd::Customer(i),
        );
        let pos = at + style.badge.at;
        c.dot(pos, style.badge.radius, style.badge.color);
        c.number(pos, needed.into(), style.badge.text_size, colors.white);
    }
}

fn next_station(g: &Game) -> Option<Station> {
    let m = &g.market;
    let i = (0..pads().len()).find(|&i| !m.open(i))?;
    Some(if m.load.iter().any(|&item| m.demand(item) > 0) {
        Station::Counter
    } else if m.due > 0 {
        Station::Till
    } else if g.farm.coins >= PRICES[i] - m.paid[i] {
        Station::Pad(i)
    } else if m.open(0) && m.demand(Goods::Tomato) > 0 && m.ripe[0] > 0 {
        Station::Pad(0)
    } else if m.demand(Goods::Eggs) > 0 {
        Station::Coop
    } else {
        return None;
    })
}

fn guide(c: &mut Canvas, cam: Camera, station: Station, t: f32) {
    let arrow = &ui().world.guide;
    let height = &arrow.height_metres;
    let p = cam.project(
        station.pos(),
        match station {
            Station::Coop => height.coop,
            Station::Counter => height.counter,
            Station::Till => height.till,
            Station::Pad(_) => height.pad,
        },
    );
    if p.x < arrow.side_margin
        || p.x > cam.screen.x - arrow.side_margin
        || p.y < 0.
        || p.y > cam.screen.y
    {
        return;
    }
    let at = vec2(p.x, p.y.max(arrow.min_y) + arrow.offset_y) + arrow.bounce.offset(t);
    ui().atlas.decoration(c, Guide, at);
    c.button(
        at + arrow.touch.offset,
        arrow.touch.size,
        Cmd::Visit(station),
    );
}

fn world(c: &mut Canvas, o: &Overlay<'_>) {
    let g = o.game;
    let style = &ui().world;
    let s = o.cam.screen;
    plots(c, o.cam, g);
    customers(c, o.cam, g);
    if let Some(station) = next_station(g) {
        guide(c, o.cam, station, o.t);
    }
    expedition::markers(c, o);
    expedition::shortcuts(c, g);
    counters(c, g);
    c.control(
        s,
        &style.backpack,
        Bag,
        ui().theme.colors.cream,
        Cmd::Menu(Panel::Tools),
    );
    if let Some(origin) = o.origin {
        let stick = &style.stick;
        for layer in &stick.base {
            c.disc(origin, layer);
        }
        let thumb = origin + o.stick * stick.travel;
        for layer in &stick.thumb {
            c.disc(thumb, layer);
        }
    }
}

pub fn paint(c: &mut Canvas, o: Overlay<'_>) {
    let center = o.cam.screen * 0.5;
    c.begin(o.cam.screen);
    if o.panel == Panel::World {
        world(c, &o);
    } else {
        panel(c, &o, center);
    }
    if let Some((ic, remaining)) = o.message {
        let theme = &ui().theme;
        let msg = &theme.message;
        let at = center
            + if o.panel == Panel::World {
                msg.world_offset + (msg.seconds - remaining) * msg.velocity
            } else {
                msg.menu_offset
            };
        let face = if ic == Cross {
            theme.colors.warm
        } else {
            theme.colors.mint
        };
        c.plate(at, msg.size, msg.radius, face);
        ui().atlas.icon(c, ic, at, msg.icon_size);
    }
}

fn panel(c: &mut Canvas, o: &Overlay<'_>, center: Vec2) {
    use Cmd::{Do, Menu};
    let g = o.game;
    let f = &g.farm;
    let panels = &ui().panels;
    let colors = &ui().theme.colors;
    let frame = &panels.frame;
    c.shape(
        center,
        center,
        0.,
        Vec2::X,
        rgba(frame.background, frame.opacity),
    );
    let mut size = frame.size;
    if o.panel == Panel::Gate {
        size.y = frame.gate_height;
    }
    c.plate(center, size, frame.radius, colors.cream);
    let back = match o.panel {
        Panel::Worker(_) => Menu(Panel::House),
        Panel::Preview => Menu(Panel::Parent),
        Panel::Parent | Panel::Gate => Menu(Panel::Slots),
        _ => Cmd::Cancel,
    };
    let top = center - Vec2::Y * size.y * 0.5;
    c.control(top, &frame.close_from_top, Cross, colors.warm, back);
    let badge = match o.panel {
        Panel::Tools => Bag,
        Panel::Book => Book,
        Panel::Map => Map,
        Panel::Bag => Basket,
        Panel::House | Panel::Slots => Home,
        Panel::Worker(_) => Worker,
        Panel::Clock => Glass,
        Panel::Sow(_) => Seed,
        Panel::Recipe(_) => Shovel,
        Panel::Market => Shop,
        Panel::Order => Order,
        _ => Lock,
    };
    c.round(top, frame.badge_size, badge, colors.sun, Cmd::Retry);
    match o.panel {
        Panel::Tools => {
            let p = &panels.tools;
            for (i, (ic, panel, n)) in [
                (Map, Panel::Map, 0),
                (Basket, Panel::Bag, 0),
                (Worker, Panel::House, 0),
                (Order, Panel::Order, u32::from(f.order)),
                (Book, Panel::Book, g.book()),
            ]
            .into_iter()
            .enumerate()
            {
                let at = p.shortcuts.item(center, i);
                c.round(at, p.shortcuts.size, ic, colors.paper, Menu(panel));
                if n > 0 {
                    let pos = at + p.badge.at;
                    c.dot(pos, p.badge.radius, p.badge.color);
                    c.number(pos, n, p.badge.text_size, colors.white);
                }
            }
            c.amount(center + p.day, Sun, f.day, Menu(Panel::Clock));
            c.amount(
                center + p.glasses,
                Glass,
                f.glasses.into(),
                Menu(Panel::Clock),
            );
            c.control(
                center,
                &p.sound,
                if o.sound { Sound } else { Mute },
                colors.paper,
                Cmd::Audio,
            );
            c.control(center, &p.slots, Home, colors.paper, Menu(Panel::Slots));
        }
        Panel::Book => expedition::book(c, g, center),
        Panel::Map => expedition::map(c, g, center),
        Panel::Bag => {
            let p = &panels.bag;
            for (i, (ic, n)) in [
                (Wheat, f.wheat),
                (Carrot, f.carrots),
                (Cabbage, f.cabbage),
                (Milk, f.milk),
                (Egg, f.eggs),
                (Flour, f.flour),
                (Bread, f.bread),
                (Seed, u32::from(g.found && !g.planted)),
            ]
            .into_iter()
            .enumerate()
            {
                let at = p.items.cell(center, i);
                ui().atlas.icon(c, ic, at, p.size);
                c.label(at, &p.count, n);
            }
        }
        Panel::House => {
            let p = &panels.house;
            c.amount(center + p.wallet, Coin, f.coins, Menu(Panel::Bag));
            c.icon(center, &p.bed, Bed);
            c.label(
                center,
                &p.free,
                f.rooms - f.staff.iter().filter(|v| **v).count() as u32,
            );
            c.control(
                center,
                &p.add,
                Plus,
                colors.mint,
                Menu(Panel::Recipe(Action::Room)),
            );
            c.icon(center, &p.new_bed, Bed);
            for (i, ic) in p.jobs.into_iter().enumerate() {
                let at = p.workers.item(center, i);
                c.round(
                    at,
                    p.workers.size,
                    ic,
                    if f.staff[i] {
                        colors.mint
                    } else {
                        colors.paper
                    },
                    Menu(Panel::Worker(i)),
                );
                if f.staff[i] {
                    c.icon(at, &p.hired, Check)
                } else if i == 3 && !g.found {
                    c.icon(at, &p.locked, Flower)
                } else {
                    c.icon(at, &p.coin, Coin);
                    c.label(at, &p.price, f.cost(i))
                }
            }
        }
        Panel::Worker(i) => {
            let p = &panels.worker;
            c.icon(center, &p.portrait, Worker);
            c.icon(center, &p.job, panels.house.jobs[i]);
            c.icon(center, &p.bed, Bed);
            c.icon(center, &p.coin, Coin);
            c.label(center, &p.price, f.cost(i));
            if i == 3 && !g.found {
                c.control(
                    center,
                    &p.action,
                    Flower,
                    colors.sun,
                    Cmd::Look(Spot::Flower),
                )
            } else if f.staff[i] {
                c.icon(center, &p.hired, Check)
            } else {
                c.control(center, &p.action, Check, colors.mint, Do(Action::Hire(i)))
            }
        }
        Panel::Sow(i) => {
            let row = &panels.sow;
            for (j, kind) in [Crop::Wheat, Crop::Carrot, Crop::Cabbage]
                .into_iter()
                .enumerate()
            {
                c.round(
                    row.item(center, j),
                    row.size,
                    crop(kind),
                    colors.paper,
                    Do(Action::Plot(i, kind)),
                )
            }
        }
        Panel::Recipe(a) => {
            let p = &panels.recipe;
            let (ic, n, out, have) = match a {
                Action::Mill => (Wheat, 2, Flour, f.wheat),
                Action::Bake => (Flour, 1, Bread, f.flour),
                _ => (Coin, ROOM_COST, Bed, f.coins),
            };
            c.icon(center, &p.input, ic);
            c.number(
                center + p.count.at,
                n,
                p.count.size,
                if have >= n {
                    colors.ink
                } else {
                    colors.warning
                },
            );
            c.icon(center, &p.arrow, Arrow);
            c.icon(center, &p.output, out);
            c.control(
                center,
                &p.make,
                Check,
                if have >= n { colors.mint } else { colors.warm },
                Do(a),
            );
        }
        Panel::Market => {
            let p = &panels.market;
            c.icon(center, &p.goods, Basket);
            c.icon(center, &p.arrow, Arrow);
            c.amount(center + p.value, Coin, f.sale_value(), Do(Action::Sell));
            c.control(center, &p.sell, Check, colors.mint, Do(Action::Sell));
            c.control(center, &p.order, Order, colors.paper, Menu(Panel::Order));
        }
        Panel::Order => {
            let p = &panels.order;
            c.icon(center, &p.bread, Bread);
            c.icon(center, &p.arrow, Arrow);
            c.amount(
                center + p.reward,
                Coin,
                if f.glasses == 5 { 18 } else { 12 },
                Cmd::Retry,
            );
            if f.glasses < 5 {
                c.icon(center, &p.glass, Glass);
            }
            c.control(
                center,
                &p.action,
                if f.order { Basket } else { Check },
                colors.mint,
                Do(Action::Order),
            );
            if f.order {
                c.icon(center, &p.confirmed, Check);
            }
        }
        Panel::Clock => {
            let p = &panels.clock;
            for i in 0..5 {
                let at = p.glasses.item(center, i as usize);
                c.dot(at, p.slot_radius, p.slot_color);
                if i < f.glasses {
                    ui().atlas.icon(c, Glass, at, p.glasses.size)
                }
            }
            c.amount(center + p.today, Sun, f.day, Cmd::Retry);
            c.icon(center, &p.arrow, Arrow);
            let mut next = f.clone();
            next.act(Action::Skip);
            c.amount(center + p.tomorrow, Sun, next.day, Cmd::Retry);
            c.control(center, &p.skip, Check, colors.mint, Do(Action::Skip));
        }
        Panel::Slots => {
            let p = &panels.slots;
            let start = o.index * 3;
            for (i, (slot, save)) in o.farms.iter().skip(start).take(3).enumerate() {
                let at = p.farms.item(center, i);
                c.round(
                    at,
                    p.farms.size,
                    animal(*slot),
                    if *slot == o.slot {
                        colors.mint
                    } else {
                        colors.paper
                    },
                    Cmd::Choose(*slot),
                );
                c.icon(at, &p.sun, Sun);
                c.label(at, &p.day, save.farm.day);
            }
            if o.index > 0 {
                c.control(center, &p.previous, Back, colors.paper, Cmd::Page(-1))
            }
            if start + 3 < o.farms.len() {
                c.control(center, &p.next, Arrow, colors.paper, Cmd::Page(1))
            }
            c.control(center, &p.gate, Lock, colors.cream, Menu(Panel::Gate));
        }
        Panel::Gate => {
            let p = &panels.gate;
            ui().atlas.decoration(c, GateMath, center);
            c.label(center, &p.left, o.challenge.0);
            c.label(center, &p.right, o.challenge.1);
            c.label(center, &p.answer, o.pin);
            for n in 0..10 {
                let at = p.keys.cell(center, n as usize);
                c.plate(at, p.key_size, p.key_radius, colors.paper);
                c.number(at, n, p.digit_size, colors.ink);
                c.button(at, p.key_size + p.touch_growth, Cmd::ParentCode(n));
            }
            c.control(center, &p.delete, Back, colors.warm, Cmd::ParentCode(10));
            c.control(center, &p.submit, Check, colors.mint, Cmd::ParentCode(11))
        }
        Panel::Parent => {
            let p = &panels.parent;
            for (i, (ic, cmd)) in [
                (Export, Cmd::Export),
                (Import, Cmd::Import),
                (Back, Cmd::Backup),
            ]
            .into_iter()
            .enumerate()
            {
                c.round(
                    p.actions.item(center, i),
                    p.actions.size,
                    ic,
                    colors.paper,
                    cmd,
                )
            }
            c.icon(center, &p.animal, animal(o.slot));
            c.label(center, &p.day, f.day);
        }
        Panel::Preview => {
            let p = &panels.preview;
            if let Some(g2) = o.preview {
                for (n, item) in [g, g2].iter().enumerate() {
                    let at = p.farms.item(center, n);
                    let ic = if n == 0 { animal(o.slot) } else { Import };
                    ui().atlas.icon(c, ic, at + p.animal_offset, p.farms.size);
                    c.icon(at, &p.sun, Sun);
                    c.label(at, &p.day, item.farm.day);
                    c.icon(at, &p.coin, Coin);
                    c.label(at, &p.balance, item.farm.coins);
                    c.icon(at, &p.book, Book);
                    c.label(at, &p.discoveries, item.book());
                }
                c.icon(center, &p.arrow, Arrow);
                if !o.restore {
                    c.control(center, &p.create, Plus, colors.mint, Cmd::Save(false));
                }
                c.control(
                    center,
                    &p.replace,
                    if o.restore { Back } else { Import },
                    colors.warm,
                    Cmd::Save(true),
                );
            }
        }
        Panel::World => unreachable!("world has no menu frame"),
    }
}

fn animal(slot: u32) -> Icon {
    let icons = &ui().panels.slots.animals;
    icons[slot as usize % icons.len()]
}

#[cfg(test)]
mod tests;
