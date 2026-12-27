//! The world badge, book and map read the same saved discoveries.
use super::*;

fn clue(g: &Game, spot: Spot) -> Icon {
    match spot {
        Spot::Flower => Flower,
        Spot::Fox => Fox,
        Spot::Relic => Crystal,
        Spot::Garden if !g.planted => Seed,
        Spot::Garden if g.growth < 1. => Sun,
        Spot::Garden => Butterfly,
        _ => Map,
    }
}

pub(super) fn shortcuts(c: &mut Canvas, g: &Game) {
    let ui = ui();
    let p = &ui.world.shortcuts;
    let colors = &ui.theme.colors;
    for (widget, icon, panel) in [
        (&p.map, Map, Panel::Map),
        (&p.storage, Basket, Panel::Bag),
        (&p.market, Shop, Panel::Market),
    ] {
        let origin = if panel == Panel::Market {
            c.size * Vec2::Y
        } else {
            c.size
        };
        c.control(origin, widget, icon, colors.cream, Cmd::Menu(panel));
    }
    let at = p.journal.at;
    let size = Vec2::splat(p.journal.size);
    c.plate(at, size, p.corner, colors.cream);
    ui.atlas.icon(
        c,
        Book,
        at + ui.theme.round.icon_offset,
        p.journal.size * ui.theme.round.icon_ratio,
    );
    c.button(at, size, Cmd::Menu(Panel::Book));
    for n in 0..DISCOVERIES {
        let pos = p.progress.item(at, n as usize);
        c.dot(pos, p.pip_radius, colors.ink);
        c.dot(
            pos,
            p.progress.size * 0.5,
            if n < g.book() {
                colors.mint
            } else {
                colors.paper
            },
        );
    }
    let icon = g
        .next_find()
        .map(|spot| clue(g, spot))
        .unwrap_or(if g.festival { Check } else { Balloons });
    let pos = at + p.next.at;
    c.dot(pos, p.next.size * 0.5, colors.ink);
    c.dot(pos, p.next.size * 0.46, colors.paper);
    ui.atlas
        .icon(c, icon, pos, p.next.size * ui.theme.round.icon_ratio);
    c.button(pos, Vec2::splat(p.next.size), Cmd::Menu(Panel::Book));
}

pub(super) fn markers(c: &mut Canvas, o: &Overlay<'_>) {
    let g = o.game;
    let p = &ui().world.discovery;
    let mut marker = |spot: Spot, height: f32| {
        let at = o.cam.project(spot.pos(), height) + p.bounce.offset(o.t);
        if at.cmpgt(p.min_inset).all() && at.cmplt(c.size - p.max_inset).all() {
            ui().atlas.decoration(c, Pin, at);
            if spot == Spot::Garden && g.planted && g.growth < 1. {
                c.label(at, &p.countdown, g.bloom_left());
            } else {
                c.icon(at, &p.icon, clue(g, spot));
            }
            c.button(at + p.touch.offset, p.touch.size, Cmd::Go(spot));
        }
    };
    if !g.found {
        marker(Spot::Flower, p.flower_height_metres);
    }
    if !g.fox {
        marker(Spot::Fox, p.fox_height_metres);
    }
    if !g.relic {
        marker(Spot::Relic, p.relic_height_metres);
    }
    if g.found && !g.butterfly {
        marker(
            Spot::Garden,
            p.garden_height_metres + g.growth * p.garden_height_metres,
        );
    }
}

pub(super) fn book(c: &mut Canvas, g: &Game, center: Vec2) {
    let ui = ui();
    let p = &ui.panels.book;
    let colors = &ui.theme.colors;
    ui.atlas.decoration(c, AlbumPage, center);
    for (pos, ic, done, target) in [
        (p.waterfall, Waterfall, g.waterfall, Spot::Flower),
        (p.flower, Flower, g.found, Spot::Flower),
        (p.butterfly, Butterfly, g.butterfly, Spot::Garden),
        (p.fox, Fox, g.fox, Spot::Fox),
        (p.relic, Crystal, g.relic, Spot::Relic),
    ] {
        let at = center + pos;
        let cmd = if done {
            Cmd::Look(target)
        } else if target == Spot::Garden && !g.found {
            Cmd::Go(Spot::Flower)
        } else {
            Cmd::Go(target)
        };
        c.round(
            at,
            p.size,
            ic,
            if done { colors.mint } else { p.unknown },
            cmd,
        );
        if done {
            c.icon(at, &p.complete, Check);
        }
    }

    c.icon(center, &p.prize, Balloons);
    let at = center + p.action;
    c.plate(at, p.action_size, p.radius, colors.mint);
    let cmd = if g.festival {
        c.icon(center + p.reward, &p.collected, Check);
        c.icon(at, &p.collected, Map);
        Cmd::Menu(Panel::Map)
    } else {
        c.amount(center + p.reward, Coin, FESTIVAL_COINS, Cmd::Retry);
        if let Some(spot) = g.next_find() {
            c.icon(at, &p.lens, Lens);
            c.icon(at, &p.objective, clue(g, spot));
            Cmd::Go(spot)
        } else {
            c.icon(at, &p.collected, Check);
            Cmd::Celebrate
        }
    };
    c.button(at, p.action_size, cmd);
}

pub(super) fn map(c: &mut Canvas, g: &Game, center: Vec2) {
    let ui = ui();
    let p = &ui.panels.map;
    let colors = &ui.theme.colors;
    ui.atlas.decoration(c, ValleyMap, center);
    c.control(center, &p.home, Home, colors.sun, Cmd::Fast(false));
    c.control(
        center,
        &p.waterfall,
        Waterfall,
        colors.cream,
        Cmd::Fast(true),
    );
    if !g.waterfall {
        c.icon(center, &p.lock, Lock);
    }
    for (marker, icon, done, target) in [
        (&p.flower, Flower, g.found, Spot::Flower),
        (&p.fox, Fox, g.fox, Spot::Fox),
        (&p.relic, Crystal, g.relic, Spot::Relic),
    ] {
        if done {
            c.control(center, marker, icon, colors.mint, Cmd::Look(target));
            c.icon(center + marker.at, &p.complete, Check);
        } else {
            c.control(center, marker, icon, colors.paper, Cmd::Go(target));
        }
    }
    let at = if g.joe[0] > p.valley_start_x_metres {
        p.joe_away
    } else {
        p.joe_home
    };
    ui.atlas.icon(c, Worker, center + at, p.joe_size);
}
