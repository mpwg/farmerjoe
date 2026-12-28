// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;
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
#[test]
fn joystick_moves_and_stops_for_mouse_and_touch() {
    for (name, id) in [("mouse", u64::MAX), ("touch", 33)] {
        let (_file, mut app) = session(name);
        let center = app.canvas.size * 0.5;
        let radius = app.hud.joystick_radius(app.canvas.size);
        for phase in [Cancelled, Ended] {
            let start = app.save.game.joe;
            let right = center + Vec2::X * radius;
            app.pointer(id, center, Started);
            app.pointer(id, right, Moved);
            app.advance(0.1);
            assert!(app.save.game.joe.x > start.x);
            app.pointer(id, right, phase);
            let stopped = app.save.game.joe;
            app.advance(0.1);
            assert_eq!(app.save.game.joe, stopped);
        }
        // A new gesture can start at another location and release stops immediately.
        let point = app.canvas.size * Vec2::new(0.7, 0.5);
        app.pointer(id, point, Started);
        assert_eq!(app.input.stick_origin, Some(point));
        app.pointer(id, point - Vec2::X * radius, Moved);
        let start = app.save.game.joe;
        app.advance(0.1);
        assert!(app.save.game.joe.x < start.x);
        app.pointer(id, point - Vec2::X * radius, Ended);
        assert_eq!(app.input.stick_origin, None);
    }
}

#[test]
fn joystick_pinch_keyboard_pause_and_focus() {
    let (path, mut app) = session("life");
    let center = app.canvas.size * Vec2::new(0.3, 0.5);
    let radius = app.hud.joystick_radius(app.canvas.size);
    app.pointer(1, center, Started);
    app.pointer(1, center + Vec2::X * radius, Moved);
    let point = app.canvas.size * 0.5;
    app.pointer(2, point, Started);
    let stopped = app.save.game.joe;
    app.advance(0.1);
    assert_eq!(app.save.game.joe, stopped);
    app.pointer(2, point + Vec2::splat(30.), Moved);
    assert!(app.save.zoom > 1.);
    app.pointer(2, point, Ended);
    app.pointer(1, center, Ended);
    app.key(KeyS, true);
    app.advance(0.1);
    assert!(app.save.game.joe.y > stopped.y);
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
    assert_eq!(saved.game.joe, paused.joe);
    app.apply(Action::Restart);
    assert_eq!(app.save.game, Game::new(&app.farm));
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
