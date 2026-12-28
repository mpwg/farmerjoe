// SPDX-License-Identifier: AGPL-3.0-or-later
//! Coordinates the native session. Only simulation ticks change the fields.
mod input;
use crate::{
    draw::{Atlas, Canvas, Vertex},
    game::{Farm, Game, TICK},
    hud::{Action, Hud},
    native::Files,
    save::Save,
    scene::{Animation, Camera, Frame, Scene},
};
use anyhow::Result;
use glam::Vec2;
use input::Input;

pub struct App {
    farm: Farm,
    save: Save,
    scene: Scene,
    hud: Hud,
    canvas: Canvas,
    input: Input,
    anim: Animation,
    accumulator: f32,
    autosave: f32,
    away: bool,
}

impl App {
    pub fn new(files: &Files) -> Result<(Self, Atlas)> {
        let farm = Farm::parse(&files.read("farm.json")?)?;
        let (canvas, atlas) = Canvas::new(files)?;
        let scene = Scene::new(&files.read("scene.json")?, &farm, &canvas)?;
        let hud = Hud::new(&files.read("hud.json")?)?;
        let save = Save::open(files.save_path()?, &farm)?;
        let mut app = Self {
            farm,
            save,
            scene,
            hud,
            canvas,
            input: Input::default(),
            anim: Animation::default(),
            accumulator: 0.,
            autosave: 0.,
            away: false,
        };
        app.resume()?;
        Ok((app, atlas))
    }
    fn resume(&mut self) -> Result<()> {
        let (seconds, income) = self.save.resume(&self.farm)?;
        self.anim.sync(&self.save.game);
        if seconds >= 30 || income > 0 {
            self.hud.welcome(seconds, income);
        }
        Ok(())
    }
    fn store(&mut self) {
        if let Err(err) = self.save.store() {
            eprintln!("{err:#}");
            self.hud.message("Speichern fehlgeschlagen.");
        }
        self.autosave = 0.;
    }
    pub fn focus(&mut self, active: bool) {
        if self.away != active {
            return;
        }
        self.away = !active;
        self.stop();
        if active {
            if let Err(err) = self.resume() {
                eprintln!("{err:#}");
                self.hud
                    .message("Rückkehr konnte nicht gespeichert werden.");
            }
        } else {
            self.store();
        }
    }
    fn stop(&mut self) {
        self.input = Input::default();
        self.accumulator = 0.;
        self.anim.stop_joe();
    }
    pub fn resize(&mut self, size: Vec2) {
        if size != self.canvas.size && size.min_element() > 0. && size.is_finite() {
            self.canvas.size = size;
            self.input.cancel_pointer();
            self.save.zoom = self.scene.clamp_zoom(&self.farm, size, self.save.zoom);
            // Recompute button bounds before the next input, even without a redraw.
            self.canvas.vertices.clear();
            self.hud.draw(
                &mut self.canvas,
                &self.save.game,
                &self.farm,
                self.save.control,
            );
        }
    }
    fn camera(&self) -> Camera {
        self.scene
            .camera(&self.save.game, self.canvas.size, self.save.zoom)
    }
    pub fn zoom(&mut self, factor: f32) {
        if factor > 0. && factor.is_finite() && !self.hud.paused() {
            self.save.zoom =
                self.scene
                    .clamp_zoom(&self.farm, self.canvas.size, self.save.zoom * factor);
        }
    }
    fn apply(&mut self, action: Action) {
        let f = &self.farm;
        let g = &mut self.save.game;
        match action {
            Action::None => return,
            Action::Zoom(factor) => return self.zoom(factor),
            Action::Control(mode) => self.save.control = mode,
            Action::Restart => {
                *g = Game::new(f);
                self.anim = Animation::from_game(g);
                self.save.zoom = 1.;
                self.hud.message("Willkommen auf deinem neuen Hof!");
            }
            Action::Hire(plot, job) => {
                if g.hire(f, plot, job) {
                    self.hud.message(&format!("{} eingestellt.", f.jobs[job]));
                }
            }
            Action::UpgradeWorker(plot, job) => {
                if g.upgrade_worker(f, plot, job) {
                    self.hud
                        .message(&format!("{} läuft jetzt schneller.", f.jobs[job]));
                }
            }
            Action::Buy(plot) => {
                if g.buy(f, plot) {
                    self.hud
                        .message(&format!("{} freigeschaltet!", f.plots[plot].name));
                    // Show the route to the new plot immediately, without teleporting Joe.
                    let reach = (g.joe - f.plots[plot].center).abs() + f.size * 0.5;
                    let visible = (self.canvas.size / (2. * reach)).min_element();
                    self.save.zoom *= (visible / self.camera().unit).min(1.);
                    self.zoom(1.);
                }
            }
            Action::Upgrade => {
                if g.upgrade(f) {
                    self.hud
                        .message(&format!("Du kannst jetzt {} tragen.", g.capacity(f)));
                }
            }
        }
        self.stop();
        self.store();
    }
    pub fn advance(&mut self, dt: f32) {
        if self.away || self.hud.paused() || dt <= 0. || !dt.is_finite() {
            return;
        }
        let dt = dt.min(0.25);
        self.hud.tick(dt);
        self.accumulator += dt;
        while self.accumulator >= TICK {
            self.step();
            self.accumulator -= TICK;
        }
        self.autosave += dt;
        if self.autosave >= 5. {
            self.store();
        }
    }
    fn step(&mut self) {
        let g = &mut self.save.game;
        let f = &self.farm;
        let prev = g.joe;
        let direction = self.input.direction();
        let target = if direction != Vec2::ZERO {
            self.input.route.clear();
            Some(prev + direction * f.speed * TICK)
        } else {
            self.input.route.front().and_then(|&p| g.waypoint(f, p))
        };
        g.step(f, TICK, target);
        if self.input.route.front() == Some(&g.joe) {
            self.input.route.pop_front();
        }
        self.anim.advance(g, f, &self.scene, g.joe - prev, TICK);
    }
    pub fn draw(&mut self) -> &[Vertex] {
        let cam = self.camera();
        let c = &mut self.canvas;
        c.vertices.clear();
        let path = if self.input.sketch.is_empty() {
            &self.input.route
        } else {
            &self.input.sketch
        };
        self.scene.draw(
            c,
            &self.save.game,
            &self.farm,
            cam,
            Frame {
                path,
                animation: &self.anim,
                blend: self.accumulator / TICK,
            },
        );
        if !self.hud.paused()
            && let Some(origin) = self.input.stick_origin
        {
            self.hud.draw_stick(c, origin, self.input.stick);
        }
        self.hud
            .draw(c, &self.save.game, &self.farm, self.save.control);
        &c.vertices
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests;
