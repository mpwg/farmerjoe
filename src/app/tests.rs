// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;
use crate::game::{Field, Load, WATER};
use std::path::{Path, PathBuf};
use winit::{event::TouchPhase::*, keyboard::KeyCode::*};

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn session(name: &str) -> (Temp, App) {
    let temp = Temp(std::env::temp_dir().join(format!(
        "farmerjoe-session-{}-{name}.json",
        std::process::id()
    )));
    let files = Files::local(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"),
        temp.0.clone(),
    );
    let mut app = App::new(&files).unwrap().0;
    app.resize(view("logical_size"));
    app.draw();
    (temp, app)
}
fn view(name: &str) -> Vec2 {
    let config: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../assets/window.json")).unwrap();
    serde_json::from_value(config[name].clone()).unwrap()
}
fn advance_route(app: &mut App) {
    for _ in 0..2400 {
        app.advance(TICK);
        if app.input.route.is_empty() {
            return;
        }
    }
    panic!("Route did not end at {:?}", app.input.route.back());
}
fn swipe(app: &mut App, id: u64, way: &[Vec2]) {
    let pos = |v: &Vec2| app.camera().to_screen(*v);
    let points: Vec<_> = way.iter().map(pos).collect();
    app.pointer(id, points[0], Started);
    for &p in points.iter().skip(1) {
        app.pointer(id, p, Moved);
    }
    app.pointer(id, *points.last().unwrap(), Ended);
    assert!(!app.input.route.is_empty());
}

#[test]
fn drawing_zooming_then_selling_with_mouse_and_touch() {
    for (name, id) in [("mouse", u64::MAX), ("touch", 33)] {
        let (_file, mut app) = session(name);
        let plot = app.save.game.current(&app.farm);
        let ripe = app.save.game.plots[plot]
            .fields
            .iter()
            .enumerate()
            .filter(|&(_, &state)| state == Field::Ripe)
            .map(|(i, _)| app.farm.field(plot, i))
            .collect::<Vec<_>>();
        swipe(&mut app, id, &ripe);
        let target = app.input.route.clone();
        let cam = app.camera();
        let start = cam.to_screen(app.farm.spawn);
        let end = cam.to_screen(app.farm.seeds(plot));
        app.pointer(2, start, Started);
        app.pointer(3, start.midpoint(end), Started);
        app.pointer(3, end, Moved);
        app.pointer(3, end, Ended);
        app.pointer(2, start, Ended);
        assert!(app.save.zoom > 1.);
        assert_eq!(app.input.route, target);
        app.resize(view("minimum_size"));
        advance_route(&mut app);
        assert_eq!(app.save.game.load, Load::Harvest(plot, ripe.len() as u32));
        app.zoom(0.5);
        let stand = app.farm.stand(plot);
        swipe(&mut app, id, &[stand]);
        advance_route(&mut app);
        assert_eq!(
            app.save.game.money,
            app.farm.plots[plot].value * ripe.len() as u64
        );
        assert_eq!(app.save.game.load, Load::Empty);
        let saved = app.save.game.clone();
        for size in [view("minimum_size"), view("snapshot_size")] {
            app.resize(size);
            for _ in 0..3 {
                let v = app.draw();
                assert!(!v.is_empty() && v.iter().all(|v| Vec2::from(v.pos).is_finite()));
            }
        }
        assert_eq!(saved, app.save.game, "Rendering changed the farm");
    }
}

#[test]
fn two_water_runs_cover_five_plants_even_when_the_camera_moves() {
    let (_file, mut app) = session("water");
    let i = app.save.game.current(&app.farm);
    let n = app.farm.columns;
    let well = app.farm.well(i);
    let row: Vec<_> = (0..n).map(|j| app.farm.field(i, j)).collect();
    app.save.game.plots[i].fields[..n].fill(Field::Seeded(0));
    app.zoom(0.54);
    for trip in 0..2 {
        swipe(&mut app, 1, &[well]);
        advance_route(&mut app);
        assert_eq!(app.save.game.load, Load::Water(WATER));
        swipe(&mut app, 1, &row);
        advance_route(&mut app);
        let fields = &app.save.game.plots[i].fields[..n];
        if trip == 0 {
            assert_eq!(fields[2], Field::Seeded(2));
        } else {
            assert!(fields.iter().all(|f| matches!(f, Field::Growing(_))));
        }
        assert_eq!(app.save.game.load, Load::Empty);
    }
}

#[test]
fn tap_joystick_keyboard_pause_cancel_save_and_restart() {
    let (path, mut app) = session("life");
    let p = app.save.game.current(&app.farm);
    let end = app.farm.seeds(p);
    let start = app.farm.well(p);
    app.apply(Action::Control(1));
    app.draw();
    swipe(&mut app, 1, &[start, end]);
    assert_eq!(app.input.route.len(), 1);
    advance_route(&mut app);
    assert!(app.save.game.joe.distance(end) < 0.001);
    app.apply(Action::Control(2));
    app.draw();
    let (center, r) = app.hud.joystick(app.canvas.size);
    for phase in [Cancelled, Ended] {
        let old = app.save.game.joe;
        let right = center + Vec2::X * r;
        app.pointer(1, center, Started);
        app.pointer(1, right, Moved);
        app.advance(0.1);
        assert!(app.save.game.joe.x > old.x);
        app.pointer(1, right, phase);
        let stopped = app.save.game.joe;
        app.advance(0.1);
        assert_eq!(app.save.game.joe, stopped);
    }
    app.key(KeyS, true);
    app.advance(0.1);
    assert!(app.save.game.joe.y > end.y);
    app.key(Escape, true);
    let paused = app.save.game.clone();
    app.advance(0.1);
    app.draw();
    assert_eq!(app.save.game, paused);
    app.key(Escape, true);
    app.key(KeyD, true);
    app.focus(false);
    app.advance(0.1);
    assert_eq!(app.save.game, paused);
    app.focus(true);
    app.advance(0.1);
    assert_eq!(app.save.game.joe, paused.joe);
    let saved = Save::open(path.0.clone(), &app.farm).unwrap();
    assert_eq!(saved.control, 2);
    assert_eq!(saved.game.joe, paused.joe);
    app.apply(Action::Restart);
    assert_eq!(app.save.game, Game::new(&app.farm));
    assert_eq!(app.save.control, 2);
    assert!(app.input.route.is_empty());
}

#[test]
fn all_plots_visible_from_farthest_corner_and_sale_appears_at_its_own_stall() {
    let (_file, mut app) = session("plots");
    let start = app.save.game.current(&app.farm);
    app.save.game.money = app.farm.plots.iter().map(|p| p.price).sum();
    for j in 0..app.farm.plots.len() {
        if j != start {
            app.apply(Action::Buy(j));
        }
        assert!(app.save.game.plots[j].owned);
    }
    app.save.game.plots[start].stock = 1;
    let corners: Vec<_> = app
        .farm
        .plots
        .iter()
        .flat_map(|lot| {
            let half = app.farm.size * 0.5;
            [half, -half, half.with_x(-half.x), half.with_y(-half.y)].map(|v| lot.center + v)
        })
        .collect();
    for &corner in &corners {
        app.save.game.joe = corner;
        app.zoom(f32::EPSILON);
        let cam = app.camera();
        for &p in &corners {
            let screen = cam.to_screen(p);
            assert!(screen.min_element() > 0. && screen.cmplt(cam.size).all());
            assert!(cam.to_world(screen).distance(p) < 0.001);
        }
    }
    app.step();
    assert_eq!(app.anim.sales[0].pos, app.farm.stand(start));
    assert_eq!(app.anim.sales[0].value, app.farm.plots[start].value);
    app.draw();
}

#[test]
fn changing_assets_moves_the_start_and_checks_missing_sprite_references() {
    let (_file, app) = session("data");
    let mut data: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../assets/farm.json")).unwrap();
    let i = app.save.game.current(&app.farm);
    let sprout = app.farm.field(i, 0);
    data["spawn"] = serde_json::to_value(sprout).unwrap();
    let f = Farm::parse(&serde_json::to_vec(&data).unwrap()).unwrap();
    let cam = app
        .scene
        .camera(&Game::new(&f), app.canvas.size, app.save.zoom);
    assert_eq!(cam.to_screen(sprout), app.canvas.size * 0.5);
    assert_eq!(f.field_at(i, cam.to_world(app.canvas.size * 0.5)), Some(0));
    let mut data: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../assets/scene.json")).unwrap();
    data["props"][0][0] = "missing_apple".into();
    let e = Scene::new(&serde_json::to_vec(&data).unwrap(), &f, &app.canvas)
        .err()
        .unwrap();
    let message = format!("{e:#}");
    assert!(message.contains("scene.json") && message.contains("missing_apple"));
}

// Physical sample points in the captured starting view. Deliberately independent
// of the renderer's world-to-screen conversion. The fixtures omit the title bar.
fn press_icon(app: &mut App, name: &str, id: u64) {
    let capture: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../tests/fixtures/mac.json")).unwrap();
    let size: Vec2 = serde_json::from_value(capture["viewport"].clone()).unwrap();
    let point: Vec2 = serde_json::from_value(capture[name].clone()).unwrap();
    let p = point / size * app.canvas.size;
    app.draw();
    app.pointer(id, p, Started);
    app.pointer(id, p, Ended);
    advance_route(app);
}

#[test]
fn clicking_the_sack_badge_fetches_seeds_for_plowed_land() {
    let (_f, mut app) = session("sack");
    app.save.game.plots[0].fields.fill(Field::Plowed);
    press_icon(&mut app, "sack", u64::MAX);
    assert_eq!(app.save.game.load, Load::Seeds(0, 3));
}

#[test]
fn touching_the_bucket_badge_fills_ten_litres() {
    let (_f, mut app) = session("bucket");
    app.resize(view("snapshot_size"));
    app.apply(Action::Control(1));
    press_icon(&mut app, "bucket", 4);
    assert_eq!(app.save.game.load, Load::Water(10));
}

#[test]
fn tapping_the_counter_badge_delivers_to_the_waiting_queue() {
    let (_f, mut app) = session("counter");
    app.save.game.load = Load::Harvest(0, 3);
    press_icon(&mut app, "counter", 3);
    assert_eq!(app.save.game.money, 15);
    assert_eq!(app.save.game.load, Load::Empty);
    assert!(app.save.game.plots[0].customers.is_empty());
}
