// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;
use serde::Deserialize;

const LAYOUT: &[u8] = include_bytes!("../../assets/hud.json");

#[derive(Deserialize)]
struct Window {
    minimum_size: Vec2,
    logical_size: Vec2,
    snapshot_size: Vec2,
}

fn setup() -> (Hud, Farm, Game, Window) {
    let hud = Hud::new(LAYOUT).unwrap();
    let farm = Farm::parse(include_bytes!("../../assets/farm.json")).unwrap();
    let game = Game::new(&farm);
    let window = serde_json::from_slice(include_bytes!("../../assets/window.json")).unwrap();
    (hud, farm, game, window)
}

fn button(hud: &Hud, target: Target) -> Bounds {
    hud.hits.iter().find(|(_, t)| *t == target).unwrap().0
}

#[test]
fn rejects_broken_layouts() {
    for key in ["top", "bar", "icon", "zoom", "message_seconds"] {
        let mut layout: serde_json::Value = serde_json::from_slice(LAYOUT).unwrap();
        layout["play"][key] = 0.into();
        let data = serde_json::to_vec(&layout).unwrap();
        let Err(error) = Hud::new(&data) else {
            panic!("{key}")
        };
        assert!(format!("{error:#}").contains(key));
    }
}

#[test]
fn controls_fit_small_large_and_portrait_viewports() {
    let (mut hud, farm, game, window) = setup();
    let mut canvas = Canvas::test(window.minimum_size);
    let portrait = Vec2::new(window.snapshot_size.y, window.snapshot_size.x);
    for size in [
        window.minimum_size,
        window.logical_size,
        window.snapshot_size,
        portrait,
    ] {
        canvas.size = size;
        for page in [
            Page::Play,
            Page::Pause,
            Page::Confirm,
            Page::Controls,
            Page::Help { from_pause: false },
            Page::Land(0),
            Page::Capacity,
            Page::Staff(game.current(&farm)),
        ] {
            hud.open(page);
            canvas.vertices.clear();
            hud.draw(&mut canvas, &game, &farm, 2);
            assert!(!hud.hits.is_empty());
            for (i, (a, _)) in hud.hits.iter().enumerate() {
                assert!(
                    a.pos.min_element() >= 0.0 && (a.pos + a.size).cmple(size).all(),
                    "{a:?}"
                );
                assert!(a.contains(a.pos));
                assert!(!a.contains(a.pos + a.size));
                for (b, _) in &hud.hits[i + 1..] {
                    let overlap = (a.pos + a.size).min(b.pos + b.size) - a.pos.max(b.pos);
                    assert!(overlap.min_element() <= 0.0, "{page:?} {a:?} {b:?}");
                }
            }
            let tolerance = size * f32::EPSILON;
            for vertex in &canvas.vertices {
                let p = Vec2::from_array(vertex.pos);
                assert!(
                    p.cmpge(-tolerance).all() && p.cmple(size + tolerance).all(),
                    "{page:?} {p}"
                );
            }
            if page == Page::Play {
                assert_eq!(hud.press(size * 0.5), None);
                let zoom = Action::Zoom(hud.layout.play.zoom);
                let at = button(&hud, Target::Apply(zoom)).center();
                assert_eq!(hud.press(at), Some(zoom));
            } else {
                let outside = button(&hud, Target::Back).pos * 0.5;
                assert_eq!(hud.press(outside), Some(Action::None));
                assert_eq!(hud.page, page);
            }
        }
    }
}

#[test]
fn pause_confirmation_and_controls_consume_one_press() {
    let (mut hud, farm, game, window) = setup();
    let mut canvas = Canvas::test(window.logical_size);
    let mut click = |hud: &mut Hud, target| {
        hud.draw(&mut canvas, &game, &farm, 0);
        let at = button(hud, target).center();
        hud.press(at)
    };
    click(&mut hud, Target::Open(Page::Help { from_pause: false }));
    click(&mut hud, Target::Back);
    assert_eq!(hud.page, Page::Play);
    assert_eq!(
        click(&mut hud, Target::Open(Page::Pause)),
        Some(Action::None)
    );
    assert!(hud.paused());
    click(&mut hud, Target::Open(Page::Help { from_pause: true }));
    click(&mut hud, Target::Back);
    assert_eq!(hud.page, Page::Pause);
    click(&mut hud, Target::Open(Page::Confirm));
    hud.back();
    assert_eq!(hud.page, Page::Pause);
    click(&mut hud, Target::Open(Page::Controls));
    assert_eq!(
        click(&mut hud, Target::Apply(Action::Control(0))),
        Some(Action::Control(0))
    );
    hud.pause();
    click(&mut hud, Target::Open(Page::Controls));
    assert_eq!(
        click(&mut hud, Target::Apply(Action::Control(2))),
        Some(Action::Control(2))
    );
    hud.pause();
    click(&mut hud, Target::Open(Page::Confirm));
    assert_eq!(
        click(&mut hud, Target::Apply(Action::Restart)),
        Some(Action::Restart)
    );
    assert_eq!(hud.press(window.logical_size * 0.5), Some(Action::None));
    hud.welcome(1, 1);
    hud.pause();
    assert!(matches!(hud.page, Page::Welcome { .. }));
    click(&mut hud, Target::Back);
    assert!(!hud.paused());
}

#[test]
fn layout_change_moves_graphics_and_input_together() {
    let (mut original, farm, game, window) = setup();
    let mut canvas = Canvas::test(window.logical_size);
    let mut config: serde_json::Value = serde_json::from_slice(LAYOUT).unwrap();
    config["margin"] = (original.layout.margin * 0.5).into();
    let mut changed = Hud::new(&serde_json::to_vec(&config).unwrap()).unwrap();

    original.draw(&mut canvas, &game, &farm, 0);
    let previous = canvas.vertices.first().unwrap().pos;
    canvas.vertices.clear();
    changed.draw(&mut canvas, &game, &farm, 0);
    assert_ne!(canvas.vertices.first().unwrap().pos, previous);

    let gear = Target::Open(Page::Pause);
    let edge = button(&changed, gear).pos;
    assert_eq!(original.press(edge), None);
    assert_eq!(changed.press(edge), Some(Action::None));
    assert!(changed.paused());
}

#[test]
fn sales_money_and_ownership_gate_purchases() {
    let (mut hud, farm, mut game, window) = setup();
    let mut canvas = Canvas::test(window.logical_size);
    let i = game.current(&farm);
    let next = (0..game.plots.len())
        .find(|&j| game.adjacent(&farm, j) && !game.plots[j].owned)
        .unwrap();
    let cases = [
        (
            Page::Capacity,
            Action::Upgrade,
            farm.levels[game.level + 1].price,
        ),
        (Page::Land(0), Action::Buy(next), farm.plots[next].price),
        (Page::Staff(i), Action::Hire(i, 1), farm.plots[i].wages[1]),
    ];
    for (page, action, cost) in cases {
        hud.open(page);
        let target = Target::Apply(action);
        let mut enabled = |hud: &mut Hud, game: &Game| {
            hud.draw(&mut canvas, game, &farm, 0);
            hud.hits.iter().any(|(_, t)| *t == target)
        };
        game.money = cost - 1;
        assert!(!enabled(&mut hud, &game));
        game.money = cost;
        if page == Page::Staff(i) {
            assert!(!enabled(&mut hud, &game));
            game.plots[i].sold = farm.plots[i].unlock[1];
        }
        assert!(enabled(&mut hud, &game));
        let at = button(&hud, target).center();
        assert_eq!(hud.press(at), Some(action));
        assert!(!hud.paused());
        assert_eq!(hud.press(at), Some(Action::None));
        assert!(match action {
            Action::Buy(j) => game.buy(&farm, j),
            Action::Upgrade => game.upgrade(&farm),
            Action::Hire(j, job) => game.hire(&farm, j, job),
            _ => unreachable!(),
        });
        hud.open(page);
        assert!(!enabled(&mut hud, &game));
    }
}

#[test]
fn staff_menu_offers_the_next_affordable_upgrade_until_maximum_level() {
    let (mut hud, farm, mut game, window) = setup();
    let mut canvas = Canvas::test(window.minimum_size);
    let i = game.current(&farm);
    let job = 1;
    game.plots[i].sold = farm.plots[i].unlock[job];
    game.money = farm.plots[i].wages[job];
    assert!(game.hire(&farm, i, job));
    let action = Action::UpgradeWorker(i, job);
    let target = Target::Apply(action);
    for next in &farm.worker_levels[1..] {
        hud.open(Page::Staff(i));
        game.money = next.price - 1;
        hud.draw(&mut canvas, &game, &farm, 0);
        assert!(!hud.hits.iter().any(|(_, t)| *t == target));
        game.money += 1;
        hud.draw(&mut canvas, &game, &farm, 0);
        let at = button(&hud, target).center();
        assert_eq!(hud.press(at), Some(action));
        assert!(game.upgrade_worker(&farm, i, job));
    }
    hud.open(Page::Staff(i));
    game.money = u64::MAX;
    hud.draw(&mut canvas, &game, &farm, 0);
    assert!(!hud.hits.iter().any(|(_, t)| *t == target));
}
