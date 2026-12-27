mod assets;
mod bazaar;
mod camera;
mod farm;
mod game;
mod geo;
mod hud;
mod icons;
mod level;
mod market;
mod models;
#[cfg(target_os = "android")]
mod platform;
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod platform;
mod play;
mod render;
mod replay;
mod targeting;
mod world;

use glam::{Vec2, vec2};
use hud::{Cmd, Panel};
use play::Play;
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition},
    event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, Window, WindowId},
};
#[cfg(target_os = "macos")]
pub fn run() -> anyhow::Result<()> {
    let dir = if let Some(path) = std::env::var_os("JOE_SAVE") {
        PathBuf::from(path)
    } else {
        PathBuf::from(std::env::var_os("HOME").ok_or_else(|| anyhow::anyhow!("HOME"))?)
            .join("Library/Application Support/FarmerJoes")
    };
    start(EventLoop::new()?, dir)
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    platform::init(app.clone());
    let dir = app.internal_data_path().expect("private storage");
    let events = EventLoop::builder()
        .with_android_app(app)
        .build()
        .expect("event loop");
    if let Err(e) = start(events, dir) {
        eprintln!("Farmer Joe’s {e:#}")
    }
}
fn start(events: EventLoop<()>, dir: PathBuf) -> anyhow::Result<()> {
    let run = std::env::var_os("JOE_REPLAY").is_some();
    if run {
        anyhow::ensure!(
            std::env::var_os("JOE_SAVE").is_some()
                && std::env::var_os("JOE_CAPTURE").is_some()
                && (!dir.exists() || dir.read_dir()?.next().is_none()),
            "Replay requires JOE_CAPTURE and an empty JOE_SAVE"
        );
    }
    targeting::init()?;
    let mut app = App::new(Play::new(dir)?);
    if run {
        let seq = replay::Sequence::load()?;
        app.capture_after = std::env::var("JOE_FRAME").map_or(Ok(seq.frames()), |s| s.parse())?;
        app.replay = Some(seq);
    }
    events.run_app(&mut app)?;
    if let Some(e) = app.err {
        return Err(e);
    }
    Ok(())
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pointer {
    Touch(u64),
    Left,
    Right,
}
enum Gesture {
    Button(Panel, Cmd),
    World(camera::Camera),
    Stick,
    Pan,
    Pinch { other: Pointer, pos: Vec2 },
    Ignore,
}

struct Drag {
    id: Pointer,
    start: Vec2,
    pos: Vec2,
    gesture: Gesture,
}
struct App {
    play: Play,
    window: Option<Arc<Window>>,
    renderer: Option<render::Renderer>,
    scene: geo::Scene,
    cursor: Vec2,
    drag: Option<Drag>,
    keys: HashSet<KeyCode>,
    last: Instant,
    next: Instant,
    focused: bool,
    frames: u32,
    capture_after: u32,
    replay: Option<replay::Sequence>,
    capture: Option<String>,
    err: Option<anyhow::Error>,
}
impl App {
    fn new(play: Play) -> Self {
        Self {
            play,
            window: None,
            renderer: None,
            scene: Default::default(),
            cursor: Vec2::ZERO,
            drag: None,
            keys: HashSet::new(),
            last: Instant::now(),
            next: Instant::now(),
            focused: true,
            frames: 0,
            replay: None,
            capture_after: if std::env::var_os("JOE_FULLSCREEN").is_some() {
                80
            } else {
                5
            },
            err: None,
            capture: std::env::var("JOE_CAPTURE").ok(),
        }
    }
    fn connect(&mut self, el: &ActiveEventLoop) -> anyhow::Result<()> {
        if self.renderer.is_some() {
            return Ok(());
        }
        let mut attrs = Window::default_attributes()
            .with_title("Farmer Joe’s")
            .with_inner_size(LogicalSize::new(
                level::view().window.x,
                level::view().window.y,
            ))
            .with_min_inner_size(LogicalSize::new(
                level::view().minimum.x,
                level::view().minimum.y,
            ));
        if std::env::var_os("JOE_FULLSCREEN").is_some() {
            attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(None)))
        }
        if std::env::var_os("JOE_SMALL").is_some() {
            attrs = attrs.with_inner_size(LogicalSize::new(
                level::view().small.x,
                level::view().small.y,
            ))
        }
        let window = match self.window.take() {
            Some(w) => w,
            None => Arc::new(el.create_window(attrs)?),
        };
        let s = window.inner_size();
        self.play.cam.resize(s.width.max(1), s.height.max(1));
        self.renderer = Some(pollster::block_on(render::Renderer::new(window.clone()))?);
        window.request_redraw();
        self.window = Some(window);
        self.last = Instant::now();
        self.focused = true;
        Ok(())
    }
    fn pt(&self, p: PhysicalPosition<f64>) -> Vec2 {
        let size = self.window.as_ref().unwrap().inner_size();
        vec2(p.x as f32, p.y as f32) * self.play.cam.screen
            / vec2(size.width.max(1) as f32, size.height.max(1) as f32)
    }
    fn release_stick(&mut self) {
        self.play.origin = None;
        self.play.stick = Vec2::ZERO;
    }
    fn zoom(&mut self, factor: f32, p: Vec2) {
        if self.play.panel == Panel::World && factor != 1. {
            self.play.tracking = false;
            self.play.cam.zoom(factor, p);
        }
    }
    fn touch(&mut self, id: Pointer, ph: TouchPhase, p: Vec2) {
        match ph {
            TouchPhase::Started => {
                if let Some(d) = self.drag.as_mut() {
                    if matches!((d.id, id), (Pointer::Touch(_), Pointer::Touch(_)))
                        && d.id != id
                        && !matches!(d.gesture, Gesture::Pinch { .. })
                    {
                        d.gesture = Gesture::Pinch { other: id, pos: p };
                        self.release_stick();
                    }
                    return;
                }
                // Capture what was underneath the finger when it landed.
                let gesture = match (id, self.play.hud.hit(p), self.play.panel) {
                    (Pointer::Right, ..) => Gesture::Pan,
                    (_, Some(cmd), panel) => Gesture::Button(panel, cmd),
                    (_, None, Panel::World) => Gesture::World(self.play.cam),
                    _ => Gesture::Ignore,
                };
                self.drag = Some(Drag {
                    id,
                    start: p,
                    pos: p,
                    gesture,
                });
            }
            TouchPhase::Moved => {
                let Some(d) = self.drag.as_mut() else { return };
                if let Gesture::Pinch { other, pos } = &mut d.gesture {
                    let old_center = (d.pos + *pos) * 0.5;
                    let old_span = d.pos.distance(*pos);
                    if id == *other {
                        *pos = p;
                    } else if id == d.id {
                        d.pos = p;
                    } else {
                        return;
                    }
                    let center = (d.pos + *pos) * 0.5;
                    if self.play.panel == Panel::World && center != old_center {
                        self.play.tracking = false;
                        self.play.cam.shift(center - old_center);
                        if old_span > 1. {
                            let factor = old_span / d.pos.distance(*pos).max(1.);
                            self.play.cam.zoom(factor.clamp(0.7, 1.4), center);
                        }
                    }
                    return;
                }
                if d.id != id || d.pos == p {
                    return;
                }
                let distance = p.distance(d.start);
                match d.gesture {
                    Gesture::World(_) if distance > targeting::world_slop() => {
                        d.gesture = Gesture::Stick;
                    }
                    Gesture::Button(..) if distance > targeting::button_slop() => {
                        d.gesture = Gesture::Ignore;
                    }
                    _ => {}
                }
                if self.play.panel == Panel::World {
                    match d.gesture {
                        Gesture::Stick => {
                            self.play.origin = Some(d.start);
                            self.play.stick =
                                ((p - d.start) / hud::stick_radius()).clamp_length_max(1.);
                        }
                        Gesture::Pan => {
                            self.play.tracking = false;
                            self.play.cam.shift(p - d.pos);
                        }
                        _ => {}
                    }
                }
                d.pos = p;
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                let Some(d) = self.drag.as_mut() else { return };
                if let Gesture::Pinch { other, pos } = d.gesture {
                    // The remaining finger can start another pinch, but never a tap or walk.
                    if d.id == id {
                        d.id = other;
                        d.pos = pos;
                    } else if other != id {
                        return;
                    }
                    d.gesture = Gesture::Ignore;
                    return;
                }
                if d.id != id {
                    return;
                }
                let d = self.drag.take().unwrap();
                self.release_stick();
                if ph == TouchPhase::Cancelled {
                    return;
                }
                let distance = p.distance(d.start);
                match d.gesture {
                    Gesture::Button(panel, cmd)
                        if panel == self.play.panel && distance <= targeting::button_slop() =>
                    {
                        self.play.command(cmd)
                    }
                    Gesture::World(cam)
                        if self.play.panel == Panel::World
                            && distance <= targeting::world_slop() =>
                    {
                        self.play.world_tap(cam, d.start)
                    }
                    _ => return,
                }
                self.play.paint();
            }
        }
    }
    fn pause(&mut self) {
        self.keys.clear();
        self.drag = None;
        self.release_stick();
        self.play.interrupt();
        self.focused = false
    }
    fn update(&mut self, el: &ActiveEventLoop) -> anyhow::Result<()> {
        if el.exiting() {
            return Ok(());
        }
        let Some(window) = &self.window else {
            return Ok(());
        };
        let Some(renderer) = self.renderer.as_mut() else {
            return Ok(());
        };
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.1);
        self.last = now;
        if let Some(seq) = self.replay.as_mut() {
            seq.advance(&mut self.play, self.frames, dt);
        } else if self.focused {
            use KeyCode::*;
            let held = |a, b| f32::from(self.keys.contains(&a) || self.keys.contains(&b));
            self.play.tick(
                dt,
                vec2(
                    held(KeyD, ArrowRight) - held(KeyA, ArrowLeft),
                    held(KeyS, ArrowDown) - held(KeyW, ArrowUp),
                ),
            )
        }
        self.play.paint();
        world::compose(
            &mut self.scene,
            &self.play.game,
            &self.play.motion,
            self.play.t,
            &self.play.effects,
        );
        let snap = if self.frames >= self.capture_after {
            self.capture.as_deref()
        } else {
            None
        };
        window.pre_present_notify();
        renderer.draw(self.play.cam, &self.scene, &self.play.hud.strokes, snap)?;
        if snap.is_some() {
            if let Some(seq) = self.replay.as_mut() {
                seq.report(&self.play)
            }
            el.exit()
        }
        self.frames = self.frames.wrapping_add(1);
        self.next = now
            + Duration::from_micros(if self.play.panel == Panel::World {
                16_500
            } else {
                33_000
            });
        Ok(())
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if let Err(e) = self.connect(el) {
            self.err = Some(e);
            el.exit()
        }
    }
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.pause();
        self.renderer = None;
        self.window = None
    }
    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.play.save();
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Some(w) = &self.window
            && (self.focused || self.capture.is_some())
        {
            if Instant::now() >= self.next {
                w.request_redraw();
                self.next = Instant::now() + Duration::from_millis(32);
            }
            el.set_control_flow(ControlFlow::WaitUntil(self.next))
        } else {
            el.set_control_flow(ControlFlow::Wait)
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        if self.window.is_none() {
            return;
        }
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Focused(false) => self.pause(),
            WindowEvent::Focused(true) => {
                self.last = Instant::now();
                self.focused = true;
            }
            WindowEvent::Resized(s) if s.width > 0 && s.height > 0 => {
                self.play.cam.resize(s.width, s.height);
                if let Some(r) = &mut self.renderer {
                    r.resize(s.width, s.height)
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.update(el) {
                    self.err = Some(e);
                    el.exit()
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    if event.state == ElementState::Released {
                        self.keys.remove(&k);
                    } else if !event.repeat && self.keys.insert(k) {
                        use KeyCode::*;
                        match k {
                            Escape | BrowserBack => {
                                if self.play.panel == Panel::World {
                                    self.play.command(Cmd::Menu(Panel::Slots))
                                } else {
                                    self.play.command(Cmd::Cancel)
                                }
                            }
                            KeyB => self.play.command(Cmd::Menu(Panel::Book)),
                            KeyM => self.play.command(Cmd::Menu(Panel::Map)),
                            KeyI => self.play.command(Cmd::Menu(Panel::Bag)),
                            F11 => {
                                let w = self.window.as_ref().unwrap();
                                w.set_fullscreen(if w.fullscreen().is_some() {
                                    None
                                } else {
                                    Some(Fullscreen::Borderless(None))
                                })
                            }
                            Equal | NumpadAdd => self.zoom(0.85, self.play.cam.screen * 0.5),
                            Minus | NumpadSubtract => self.zoom(1.17, self.play.cam.screen * 0.5),
                            _ => {}
                        }
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let p = self.pt(position);
                self.cursor = p;
                if let Some(id @ (Pointer::Left | Pointer::Right)) =
                    self.drag.as_ref().map(|d| d.id)
                {
                    self.touch(id, TouchPhase::Moved, p)
                }
            }
            WindowEvent::MouseInput {
                state,
                button: button @ (MouseButton::Left | MouseButton::Right),
                ..
            } => self.touch(
                if button == MouseButton::Left {
                    Pointer::Left
                } else {
                    Pointer::Right
                },
                if state == ElementState::Pressed {
                    TouchPhase::Started
                } else {
                    TouchPhase::Ended
                },
                self.cursor,
            ),
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y * 0.12,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 * 0.002,
                };
                self.zoom((-d).exp(), self.cursor)
            }
            WindowEvent::PinchGesture { delta, .. } => {
                self.zoom((-delta as f32).exp(), self.cursor)
            }
            WindowEvent::Touch(t) => self.touch(Pointer::Touch(t.id), t.phase, self.pt(t.location)),
            _ => {}
        }
    }
}

#[cfg(test)]
mod input_tests {
    use super::*;
    use Pointer::{Left, Right, Touch};
    use TouchPhase::{Cancelled, Ended, Moved, Started};

    fn with_app(test: impl FnOnce(&mut App)) {
        let dir = std::env::temp_dir().join(format!(
            "joe-input-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let mut app = App::new(Play::new(dir.clone()).unwrap());
        test(&mut app);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn drag_starts_at_press_point_and_never_taps_on_release() {
        with_app(|app| {
            let p = app.play.cam.project(assets::controls().swipe, 0.);
            for id in [Touch(7), Left] {
                app.touch(id, Started, p);
                app.touch(id, Moved, p + Vec2::X * level::view().drag_threshold);
                assert_eq!(app.play.origin, None);
                app.touch(id, Moved, p + Vec2::X * hud::stick_radius() * 0.5);
                assert_eq!(app.play.origin, Some(p));
                assert_eq!(app.play.stick, Vec2::X * 0.5);
                app.touch(id, Moved, p + -Vec2::Y * 2. * hud::stick_radius());
                assert_eq!(app.play.stick, -Vec2::Y);
                app.touch(id, Ended, p);
                assert_eq!(app.play.origin, None);
                assert_eq!(app.play.stick, Vec2::ZERO);
                assert!(app.play.motion.path.is_empty());
            }
            app.touch(Left, Started, p);
            app.touch(Left, Ended, p);
            assert!(!app.play.motion.path.is_empty());
        });
    }

    #[test]
    fn pinch_preserves_midpoint_and_consumes_both_fingers() {
        with_app(|app| {
            for (first, last) in [(Touch(1), Touch(2)), (Touch(2), Touch(1))] {
                let p = app.play.cam.screen * 0.5;
                let anchor = app.play.cam.ground(p);
                let width = app.play.cam.width;
                app.touch(Touch(1), Started, p);
                app.touch(Touch(1), Moved, p - Vec2::X * assets::controls().pinch[0]);
                app.touch(Touch(2), Started, p + Vec2::X * assets::controls().pinch[0]);
                assert_eq!(app.play.origin, None);
                assert_eq!(app.play.stick, Vec2::ZERO);
                app.touch(Touch(2), Moved, p + Vec2::X * assets::controls().pinch[1]);
                assert!(!app.play.tracking);
                assert!(app.play.cam.width < width);
                assert!(
                    app.play.cam.project(anchor, 0.).distance(
                        p + Vec2::X
                            * (assets::controls().pinch[1] - assets::controls().pinch[0])
                            * 0.5
                    ) < 0.001
                );
                app.touch(first, Ended, p);
                app.touch(last, Moved, p + assets::controls().cancel);
                assert_eq!(app.play.origin, None);
                app.touch(last, Ended, p);
                assert!(app.play.motion.path.is_empty());
            }
        });
    }

    #[test]
    fn hud_drag_cancel_and_focus_loss_do_not_leave_movement() {
        with_app(|app| {
            let p = app.play.cam.screen * 0.5;
            let button = assets::controls().button;
            app.play.hud.buttons.push((
                button,
                Vec2::splat(assets::controls().button_size),
                Cmd::Menu(Panel::Bag),
            ));
            app.touch(Left, Started, button);
            app.touch(Left, Moved, p);
            assert_eq!(app.play.origin, None);
            app.touch(Left, Ended, button);
            assert_eq!(app.play.panel, Panel::World);
            let anchor = app.play.cam.ground(p);
            app.touch(Right, Started, p);
            app.touch(Right, Moved, p + Vec2::X * assets::controls().pan);
            app.touch(Right, Ended, p);
            assert!(!app.play.tracking);
            assert!(
                app.play
                    .cam
                    .project(anchor, 0.)
                    .distance(p + Vec2::X * assets::controls().pan)
                    < 0.001
            );
            app.touch(Touch(1), Started, p);
            app.touch(Touch(1), Moved, p + Vec2::X * assets::controls().pan);
            app.touch(Touch(1), Cancelled, p);
            assert_eq!(app.play.origin, None);
            assert_eq!(app.play.stick, Vec2::ZERO);
            app.touch(Left, Started, p);
            app.touch(Left, Moved, p + Vec2::X * assets::controls().pan);
            app.pause();
            assert!(app.drag.is_none());
            assert_eq!(app.play.origin, None);
            assert_eq!(app.play.stick, Vec2::ZERO);
        });
    }
}
