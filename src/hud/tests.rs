use super::*;
use crate::{level, market::Goods};

#[test]
fn touching_buttons_share_only_one_hit_at_the_seam() {
    init().unwrap();
    let mut c = Canvas::default();
    let size = ui().panels.gate.key_size + ui().panels.gate.touch_growth;
    let left = ui().panels.gate.keys.first;
    let right = left + Vec2::X * size.x;
    c.button(right, size, Cmd::ParentCode(1));
    c.button(left, size, Cmd::ParentCode(0));
    assert_eq!(c.hit((left + right) * 0.5), Some(Cmd::ParentCode(1)));
    assert_eq!(c.hit(right + Vec2::X * size.x * 0.5), None);
    assert_eq!(c.hit(left + Vec2::Y * size.y * 0.5), None);
}

#[test]
fn guide_prioritizes_delivery_income_and_the_unpaid_balance() {
    let mut g = Game::default();
    assert_eq!(next_station(&g), Some(Station::Coop));
    g.market.load.push(Goods::Eggs);
    g.market.due = PRICES[0];
    assert_eq!(next_station(&g), Some(Station::Counter));
    g.market.load.clear();
    assert_eq!(next_station(&g), Some(Station::Till));
    g.market.due = 0;
    for (i, price) in PRICES.into_iter().enumerate() {
        g.market.paid[i] = price / 2;
        g.farm.coins = price - g.market.paid[i] - 1;
        assert_eq!(next_station(&g), Some(Station::Coop));
        g.farm.coins += 1;
        assert_eq!(next_station(&g), Some(Station::Pad(i)));
        g.market.paid[i] = price;
    }
    assert_eq!(next_station(&g), None);
}

#[test]
fn all_panels_render_with_matching_touch_targets() {
    init().unwrap();
    let mut c = Canvas::default();
    let game = Game::default();
    let farms = [(0, game.clone())];
    let mut cam = Camera::default();
    for size in [level::view().window, level::view().small] {
        cam.resize(size.x as u32, size.y as u32);
        for panel in [
            Panel::World,
            Panel::Tools,
            Panel::Book,
            Panel::Map,
            Panel::Bag,
            Panel::House,
            Panel::Worker(0),
            Panel::Sow(0),
            Panel::Recipe(Action::Mill),
            Panel::Market,
            Panel::Order,
            Panel::Clock,
            Panel::Slots,
            Panel::Gate,
            Panel::Parent,
            Panel::Preview,
        ] {
            paint(
                &mut c,
                Overlay {
                    cam,
                    game: &game,
                    panel,
                    t: 0.,
                    sound: true,
                    message: None,
                    origin: None,
                    stick: Vec2::ZERO,
                    pin: 0,
                    challenge: (1, 1),
                    farms: &farms,
                    index: 0,
                    slot: 0,
                    preview: Some(&game),
                    restore: false,
                },
            );
            assert!(!c.buttons.is_empty());
            for &(pos, half, cmd) in &c.buttons {
                assert!(half.min_element() > 0.);
                assert_eq!(c.hit(pos), Some(cmd), "{panel:?} {size}");
            }
            assert!(
                c.strokes
                    .iter()
                    .all(|v| v.a.iter().chain(&v.b).chain(&v.c).all(|n| n.is_finite()))
            );
            if panel == Panel::World {
                assert_eq!(
                    c.hit(cam.screen + ui().world.backpack.at),
                    Some(Cmd::Menu(Panel::Tools))
                );
                assert!(c.buttons.iter().any(|b| b.2 == Cmd::Visit(Station::Coop)));
            }
        }
    }
}

fn tap_command(p: &mut crate::play::Play, cmd: Cmd) {
    p.paint();
    let at = p
        .hud
        .buttons
        .iter()
        .find(|b| b.2 == cmd)
        .unwrap_or_else(|| panic!("missing {cmd:?} in {:?}", p.panel))
        .0;
    assert_eq!(p.hud.hit(at), Some(cmd));
    p.tap(at);
}

#[test]
fn expedition_from_shortcuts_to_the_saved_festival() {
    use crate::play::Play;
    let dir = std::env::temp_dir().join(format!("joe-expedition-{}", std::process::id()));
    let mut p = Play::new(dir.clone()).unwrap();
    let dt = 1. / 60.;
    p.command(Cmd::Celebrate);
    assert!(!p.game.festival);
    tap_command(&mut p, Cmd::Menu(Panel::Book));
    p.paint();
    assert!(!p.hud.buttons.iter().any(|b| b.2 == Cmd::Celebrate));
    let before = p.game.farm.time;
    p.tick(1., Vec2::ZERO);
    assert_eq!(p.game.farm.time, before);
    tap_command(&mut p, Cmd::Cancel);
    // Take the fox out of order. The book must skip the completed step.
    for (panel, spot) in [
        (Panel::Map, Spot::Fox),
        (Panel::Book, Spot::Flower),
        (Panel::Book, Spot::Garden),
        (Panel::Map, Spot::Relic),
        (Panel::Book, Spot::Garden),
    ] {
        if p.game.planted && spot == Spot::Garden {
            for _ in 0..=p.game.bloom_left() * 60 {
                p.tick(dt, Vec2::ZERO);
            }
        }
        tap_command(&mut p, Cmd::Menu(panel));
        assert_eq!(p.panel, panel);
        if panel == Panel::Book {
            assert_eq!(p.game.next_find(), Some(spot));
            p.paint();
            let button = p.cam.screen * 0.5 + ui().panels.book.action;
            assert_eq!(p.hud.hit(button), Some(Cmd::Go(spot)));
            p.tap(button);
        } else {
            tap_command(&mut p, Cmd::Go(spot));
        }
        assert_eq!(p.motion.goal, Some(spot));
        for _ in 0..600 {
            p.tick(dt, Vec2::ZERO);
            if p.motion.goal.is_none() {
                break;
            }
        }
        assert!(p.motion.goal.is_none());
    }
    assert_eq!(p.game.book(), DISCOVERIES);
    assert_eq!(p.panel, Panel::Book);
    let balance = p.game.farm.coins;
    tap_command(&mut p, Cmd::Celebrate);
    assert_eq!(p.panel, Panel::World);
    assert_eq!(p.game.farm.coins, balance + FESTIVAL_COINS);
    drop(p);
    let mut loaded = Play::new(dir.clone()).unwrap();
    assert!(loaded.game.festival);
    tap_command(&mut loaded, Cmd::Menu(Panel::Book));
    loaded.command(Cmd::Celebrate);
    assert_eq!(loaded.game.farm.coins, balance + FESTIVAL_COINS);
    assert_eq!(loaded.game.next_find(), None);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn legacy_farm_can_only_claim_after_all_finds() {
    let mut old = serde_json::to_value(Game::default()).unwrap();
    old.as_object_mut().unwrap().remove("festival");
    let mut g = Game::decode(&old.to_string()).unwrap();
    assert!(!g.festival && !g.celebrate());
    old["festival"] = true.into();
    assert!(Game::decode(&old.to_string()).is_err());
}

#[test]
fn customer_shortcut_fetches_missing_goods_then_only_serves_that_request() {
    use crate::{bazaar, play::Play, targeting};
    let dir = std::env::temp_dir().join(format!("joe-customer-{}", std::process::id()));
    for (i, quantity) in [2, 3, 1, 1].into_iter().enumerate() {
        let mut p = Play::new(dir.join(i.to_string())).unwrap();
        let cmd = Cmd::Customer(i);
        let body = p.cam.project(bazaar::buyer_pos(i), 1.);
        assert_eq!(targeting::pick(&p.game, p.cam, body), Some(cmd));
        if i == 3 {
            tap_command(&mut p, cmd);
            assert_eq!(p.motion.goal, Some(Spot::Cow));
            p.game.farm.milk = 1;
        } else {
            tap_command(&mut p, cmd);
            for _ in 0..120 {
                p.tick(1. / 60., Vec2::ZERO)
            }
            assert_eq!(p.game.market.load, vec![Goods::Eggs; 6]);
        }
        tap_command(&mut p, cmd);
        for _ in 0..120 {
            p.tick(1. / 60., Vec2::ZERO)
        }
        let m = &p.game.market;
        assert_eq!(m.buyers[i].deals, 1, "buyer {i}");
        assert_eq!(m.sold, quantity);
        assert_eq!(m.due, if i == 3 { 6 } else { 4 * quantity });
        assert_eq!(p.game.farm.milk, 0);
        assert_eq!(m.request(i), None);
    }
    std::fs::remove_dir_all(dir).unwrap();
}
