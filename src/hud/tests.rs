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
