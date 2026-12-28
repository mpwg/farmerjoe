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
    for _ in 0..4800 {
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
    for (name, id) in [("route-mouse", u64::MAX), ("route-touch", 33)] {
        let (_file, mut app) = session(name);
        app.apply(Action::Control(0));
        app.draw();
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
    let (_file, mut app) = session("water-route");
    app.apply(Action::Control(0));
    app.draw();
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

// Read the centers and horizontal orientation of the quads using a given atlas region.
fn drawn_sprites(app: &mut App, id: &str) -> Vec<(Vec2, bool)> {
    if !app.canvas.has(id) {
        return Vec::new();
    }
    app.canvas.vertices.clear();
    app.canvas.sprite(id, app.canvas.size * 0.5, Vec2::ONE);
    let uv = app.canvas.vertices[0].uv;
    app.draw()
        .as_chunks::<6>()
        .0
        .iter()
        .filter(|quad| quad[0].uv == uv)
        .map(|quad| {
            let first = Vec2::from_array(quad[0].pos);
            let last = Vec2::from_array(quad[2].pos);
            (first.midpoint(last), quad[1].pos[0] < first.x)
        })
        .collect()
}

#[test]
fn joe_faces_all_eight_directions_and_keeps_facing_after_release() {
    let (_file, mut app) = session("joe-facing");
    for (keys, body, mirrored) in [
        (&[KeyS][..], "joe_torso_s", false),
        (&[KeyS, KeyD][..], "joe_torso_se", false),
        (&[KeyD][..], "joe_torso_e", false),
        (&[KeyW, KeyD][..], "joe_torso_ne", false),
        (&[KeyW][..], "joe_torso_n", false),
        (&[KeyW, KeyA][..], "joe_torso_ne", true),
        (&[KeyA][..], "joe_torso_e", true),
        (&[KeyS, KeyA][..], "joe_torso_se", true),
    ] {
        for &key in keys {
            app.key(key, true);
        }
        app.advance(4. * TICK);
        let facing = |app: &mut App| drawn_sprites(app, body).first().map(|quad| quad.1);
        assert_eq!(facing(&mut app), Some(mirrored), "{keys:?}");
        for &key in keys {
            app.key(key, false);
        }
        app.advance(0.25);
        assert_eq!(facing(&mut app), Some(mirrored), "{keys:?}");
    }
    app.focus(false);
    app.focus(true);
    assert!(matches!(
        drawn_sprites(&mut app, "joe_torso_se").as_slice(),
        [(_, true)]
    ));
}

#[test]
fn joe_steps_and_settles_without_walking_against_a_fence() {
    let (_file, mut app) = session("joe-gait");
    let size = app.canvas.size;
    let center = size * 0.5;
    let down = center + Vec2::Y * app.hud.joystick_radius(size);
    let idle = drawn_sprites(&mut app, "joe_boot");
    assert_eq!(idle.len(), 2);
    app.pointer(7, center, Started);
    app.pointer(7, down, Moved);
    app.advance(0.10);
    let steps = drawn_sprites(&mut app, "joe_boot");
    assert_ne!(steps[0].0 - idle[0].0, steps[1].0 - idle[1].0);
    app.pointer(7, down, Ended);
    app.advance(2. * TICK);
    let settling = drawn_sprites(&mut app, "joe_boot");
    assert_ne!(settling, idle);
    app.advance(0.25);
    assert_eq!(drawn_sprites(&mut app, "joe_boot"), idle);

    let lot = app.save.game.current(&app.farm);
    app.save.game.joe.y = app.farm.plots[lot].center.y + app.farm.size.y * 0.5;
    app.key(KeyS, true);
    let stopped = app.save.game.joe;
    app.advance(0.25);
    assert_eq!(app.save.game.joe, stopped);
    assert_eq!(drawn_sprites(&mut app, "joe_boot"), idle);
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
