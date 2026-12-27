mod camera;
mod farm;
mod game;
mod geo;
mod hud;
mod icons;
mod market;
mod models;
#[cfg(target_os = "android")]
mod platform;
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod platform;
mod play;
mod render;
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
    let mut app = App {
        play: Play::new(dir)?,
        window: None,
        renderer: None,
        scene: Default::default(),
        cursor: Vec2::ZERO,
        drag: None,
        other: None,
        keys: HashSet::new(),
        last: Instant::now(),
        next: Instant::now(),
        focused: true,
        frames: 0,
        err: None,
        capture: std::env::var("JOE_CAPTURE").ok(),
    };
    events.run_app(&mut app)?;
    if let Some(e) = app.err {
        return Err(e);
    }
    Ok(())
}
struct Drag {
    id: u64,
    start: Vec2,
    pos: Vec2,
    stick: bool,
    moved: bool,
}
struct App {
    play: Play,
    window: Option<Arc<Window>>,
    renderer: Option<render::Renderer>,
    scene: geo::Scene,
    cursor: Vec2,
    drag: Option<Drag>,
    other: Option<(u64, Vec2)>,
    keys: HashSet<KeyCode>,
    last: Instant,
    next: Instant,
    focused: bool,
    frames: u32,
    capture: Option<String>,
    err: Option<anyhow::Error>,
}
impl App {
    fn connect(&mut self, el: &ActiveEventLoop) -> anyhow::Result<()> {
        if self.renderer.is_some() {
            return Ok(());
        }
        let mut attrs = Window::default_attributes()
            .with_title("Farmer Joe’s")
            .with_inner_size(LogicalSize::new(1152., 720.))
            .with_min_inner_size(LogicalSize::new(740., 510.));
        if std::env::var_os("JOE_FULLSCREEN").is_some() {
            attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(None)))
        }
        if std::env::var_os("JOE_SMALL").is_some() {
            attrs = attrs.with_inner_size(LogicalSize::new(808., 542.))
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
    fn touch(&mut self, id: u64, ph: TouchPhase, p: Vec2) {
        let s = self.play.cam.screen;
        match ph {
            TouchPhase::Started => {
                if let Some(d) = self.drag.as_mut() {
                    if self.other.is_none() && !d.stick && self.play.panel == Panel::World {
                        self.other = Some((id, p));
                        d.moved = true
                    }
                    return;
                }
                let stick = self.play.panel == Panel::World && p.distance(hud::stick(s)) < 87.;
                self.drag = Some(Drag {
                    id,
                    start: p,
                    pos: p,
                    moved: false,
                    stick,
                });
                if stick {
                    self.play.stick = ((p - hud::stick(s)) / 48.).clamp_length_max(1.)
                }
            }
            TouchPhase::Moved => {
                let Some(d) = self.drag.as_mut() else { return };
                if let Some((id2, b)) = self.other.as_mut() {
                    let old = d.pos.distance(*b);
                    if *id2 == id {
                        *b = p
                    } else if d.id == id {
                        d.pos = p
                    }
                    if old > 1. {
                        self.play.cam.zoom(
                            (old / d.pos.distance(*b).max(1.)).clamp(0.7, 1.4),
                            (d.pos + *b) * 0.5,
                        )
                    }
                } else if id == d.id {
                    if p.distance(d.start) > 9. {
                        d.moved = true
                    }
                    if d.stick {
                        self.play.stick = ((p - hud::stick(s)) / 48.).clamp_length_max(1.)
                    } else if d.moved && self.play.panel == Panel::World {
                        self.play.cam.shift(p - d.pos)
                    }
                    d.pos = p
                }
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                if self.other.is_some_and(|(key, _)| key == id) {
                    self.other = None;
                    return;
                }
                if self.drag.as_ref().is_some_and(|d| d.id == id) {
                    let d = self.drag.take().unwrap();
                    self.other = None;
                    self.play.stick = Vec2::ZERO;
                    if ph == TouchPhase::Ended && !d.stick && !d.moved && p.distance(d.start) < 15.
                    {
                        self.play.tap(p);
                        self.play.paint()
                    }
                }
            }
        }
    }
    fn pause(&mut self) {
        self.keys.clear();
        self.drag = None;
        self.other = None;
        self.play.interrupt();
        self.focused = false
    }
    fn update(&mut self, el: &ActiveEventLoop) -> anyhow::Result<()> {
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
        if self.focused {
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
        );
        let snap = if self.frames >= 4 {
            self.capture.as_deref()
        } else {
            None
        };
        window.pre_present_notify();
        renderer.draw(self.play.cam, &self.scene, &self.play.hud.strokes, snap)?;
        if snap.is_some() {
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
                            Equal | NumpadAdd => {
                                self.play.cam.zoom(0.85, self.play.cam.screen * 0.5)
                            }
                            Minus | NumpadSubtract => {
                                self.play.cam.zoom(1.17, self.play.cam.screen * 0.5)
                            }
                            _ => {}
                        }
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let p = self.pt(position);
                self.cursor = p;
                self.touch(u64::MAX, TouchPhase::Moved, p)
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => self.touch(
                u64::MAX,
                if state == ElementState::Pressed {
                    TouchPhase::Started
                } else {
                    TouchPhase::Ended
                },
                self.cursor,
            ),
            WindowEvent::MouseWheel { delta, .. } if self.play.panel == Panel::World => {
                let d = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y * 0.12,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 * 0.002,
                };
                self.play.cam.zoom((-d).exp(), self.cursor)
            }
            WindowEvent::PinchGesture { delta, .. } if self.play.panel == Panel::World => {
                self.play.cam.zoom((-delta as f32).exp(), self.cursor)
            }
            WindowEvent::Touch(t) => self.touch(t.id, t.phase, self.pt(t.location)),
            _ => {}
        }
    }
}
