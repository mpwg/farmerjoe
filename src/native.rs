// SPDX-License-Identifier: AGPL-3.0-or-later
//! Fenster, Eingaben und Lebenszyklus. Die Spielsitzung überlebt die Android-Surface.
mod files;
mod pacing;
#[cfg(target_os = "macos")]
mod snapshot;

pub use files::Files;
use pacing::Clock;

use crate::{
    app::App,
    draw::{Atlas, Canvas},
    gpu::{Frame, Gpu},
};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use serde::Deserialize;
use std::{sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::{MouseButton, MouseScrollDelta, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, KeyCode, NamedKey, PhysicalKey},
    window::{CursorIcon, Fullscreen, Window, WindowId},
};

#[derive(Deserialize)]
struct Settings {
    version: u32,
    logical_size: [u32; 2],
    minimum_size: [u32; 2],
    snapshot_size: [u32; 2],
    fps: Rates,
}

#[derive(Deserialize)]
struct Rates {
    mac: u32,
    fire: u32,
    redmi: u32,
}

impl Settings {
    fn load(files: &Files) -> Result<Self> {
        let config: Self =
            serde_json::from_slice(&files.read("window.json")?).context("window.json")?;
        ensure!(
            config.version == 1,
            "window.json: Unbekannte Version {}",
            config.version
        );
        for i in 0..2 {
            ensure!(
                config.minimum_size[i] > 0
                    && config.minimum_size[i] <= config.logical_size[i]
                    && config.snapshot_size[i] > 0,
                "window.json: Ungültige Fenstergröße"
            );
        }
        let fps = &config.fps;
        ensure!(
            [fps.mac, fps.fire, fps.redmi]
                .iter()
                .all(|n| (1..=240).contains(n)),
            "window.json: Ungültige Bildrate"
        );
        Ok(config)
    }
}

#[cfg(target_os = "macos")]
pub fn run() -> Result<()> {
    let files = Files::desktop()?;
    let settings = Settings::load(&files)?;
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|s| s == "--snapshot") {
        return snapshot::capture(files, &settings, &args[1..]);
    }
    start(EventLoop::new()?, files, settings)
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    let run = || -> Result<()> {
        let event_loop = EventLoop::builder().with_android_app(app.clone()).build()?;
        let files = Files::android(app)?;
        let settings = Settings::load(&files)?;
        start(event_loop, files, settings)
    };
    if let Err(error) = run() {
        eprintln!("Farmer Joe: {error:#}");
    }
}

fn pixels(size: PhysicalSize<u32>) -> Vec2 {
    Vec2::new(size.width as f32, size.height as f32)
}

fn position(p: PhysicalPosition<f64>) -> Vec2 {
    Vec2::new(p.x as f32, p.y as f32)
}

fn start(event_loop: EventLoop<()>, files: Files, settings: Settings) -> Result<()> {
    let (app, atlas) = App::new(&files)?;
    let mut session = Session {
        files,
        settings,
        app,
        atlas: Some(atlas),
        window: None,
        gpu: None,
        size: Default::default(),
        focused: false,
        occluded: false,
        active: false,
        cursor: None,
        dragging: false,
        clock: Clock::default(),
        error: None,
    };
    event_loop.run_app(&mut session)?;
    session.error.map_or(Ok(()), Err)
}

struct Session {
    files: Files,
    settings: Settings,
    app: App,
    atlas: Option<Atlas>,
    window: Option<Arc<Window>>,
    gpu: Option<Gpu>,
    size: PhysicalSize<u32>,
    focused: bool,
    occluded: bool,
    active: bool,
    cursor: Option<Vec2>,
    dragging: bool,
    clock: Clock,
    error: Option<anyhow::Error>,
}

const MOUSE: u64 = u64::MAX;

impl Session {
    fn resume(&mut self, events: &ActiveEventLoop) -> Result<()> {
        if self.window.is_some() {
            return Ok(());
        }
        let attributes = Window::default_attributes()
            .with_title("Farmer Joe")
            .with_inner_size(LogicalSize::<u32>::from(self.settings.logical_size))
            .with_min_inner_size(LogicalSize::<u32>::from(self.settings.minimum_size));
        let window = Arc::new(events.create_window(attributes)?);
        window.set_cursor(CursorIcon::Default);
        self.focused = window.has_focus();
        self.occluded = false;
        self.window = Some(window.clone());
        self.resize(&window, window.inner_size())
    }

    fn drawable(&self) -> bool {
        self.window.is_some() && self.size.width != 0 && self.size.height != 0 && !self.occluded
    }

    fn update_focus(&mut self) {
        let active = self.focused && self.drawable();
        if active != self.active {
            self.active = active;
            self.clock.reset();
            if !active {
                self.cancel_mouse();
            }
            self.app.focus(active);
            if self.drawable()
                && let Some(window) = &self.window
            {
                window.request_redraw();
            }
        }
    }

    fn cancel_mouse(&mut self) {
        if self.dragging
            && let Some(pos) = self.cursor
        {
            self.app.pointer(MOUSE, pos, TouchPhase::Cancelled);
        }
        self.dragging = false;
        self.cursor = None;
    }

    fn resize(&mut self, window: &Arc<Window>, size: PhysicalSize<u32>) -> Result<()> {
        self.size = size;
        if size.width == 0 || size.height == 0 {
            self.update_focus();
            return Ok(());
        }
        if self.gpu.as_ref().is_some_and(Gpu::lost) {
            self.gpu = None;
        }
        if self.gpu.is_none() {
            let atlas = match self.atlas.take() {
                Some(atlas) => atlas,
                None => Canvas::new(&self.files)?.1,
            };
            let gpu = Gpu::new(Some(window.clone()), atlas)?;
            let rates = &self.settings.fps;
            #[cfg(target_os = "android")]
            let fps = if gpu.is_fire_gpu() {
                rates.fire
            } else {
                rates.redmi
            };
            #[cfg(target_os = "macos")]
            let fps = rates.mac;
            self.clock.set_rate(fps);
            self.gpu = Some(gpu);
        }
        self.gpu
            .as_mut()
            .context("Grafikgerät fehlt")?
            .resize(window, size)?;
        self.app.resize(pixels(size));
        self.update_focus();
        window.request_redraw();
        let display = window
            .current_monitor()
            .and_then(|m| m.refresh_rate_millihertz())
            .map(|rate| format!(" · {} Hz", rate as f64 / 1000.0))
            .unwrap_or_default();
        eprintln!(
            "Farmer Joe · {}×{} px · Faktor {}{display}",
            size.width,
            size.height,
            window.scale_factor()
        );
        Ok(())
    }

    fn redraw(&mut self, window: &Arc<Window>) -> Result<()> {
        if !self.drawable() {
            return Ok(());
        }
        let gpu = self.gpu.as_mut().context("Grafikgerät fehlt")?;
        if gpu.lost() {
            return self.resize(window, window.inner_size());
        }
        if self.active {
            self.app.advance(self.clock.tick());
        }
        let frame = gpu.present(window, self.app.draw());
        if gpu.lost() {
            return self.resize(window, window.inner_size());
        }
        match frame? {
            Frame::Presented if self.active => self.clock.presented(),
            Frame::Reconfigure => self.resize(window, window.inner_size())?,
            Frame::Skipped => self.clock.back_off(),
            Frame::Presented => {}
        }
        Ok(())
    }

    fn handle(
        &mut self,
        events: &ActiveEventLoop,
        window: &Arc<Window>,
        event: WindowEvent,
    ) -> Result<()> {
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => events.exit(),
            WindowEvent::Focused(focused) => {
                self.focused = focused;
                self.update_focus();
            }
            WindowEvent::Occluded(hidden) => {
                self.occluded = hidden;
                self.update_focus();
                if !hidden {
                    window.request_redraw();
                }
            }
            WindowEvent::Resized(size) if size != self.size => self.resize(window, size)?,
            WindowEvent::ScaleFactorChanged { .. } => self.resize(window, window.inner_size())?,
            WindowEvent::RedrawRequested => self.redraw(window)?,
            _ if !self.active => {}
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } if !event.repeat => {
                let key = match (event.logical_key, event.physical_key) {
                    (Key::Named(NamedKey::BrowserBack), _) => KeyCode::Escape,
                    (_, PhysicalKey::Code(code)) => code,
                    _ => return Ok(()),
                };
                let down = event.state.is_pressed();
                if key == KeyCode::F11 {
                    if down {
                        let mode = window
                            .fullscreen()
                            .is_none()
                            .then(|| Fullscreen::Borderless(window.current_monitor()));
                        window.set_fullscreen(mode);
                    }
                } else {
                    self.app.key(key, down);
                }
            }
            WindowEvent::Touch(touch) => {
                self.app
                    .pointer(touch.id, position(touch.location), touch.phase)
            }
            WindowEvent::CursorMoved { position: p, .. } => {
                self.cursor = Some(position(p));
                if self.dragging {
                    self.app.pointer(MOUSE, position(p), TouchPhase::Moved);
                }
            }
            WindowEvent::CursorLeft { .. } => self.cancel_mouse(),
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                if let Some(pos) = self.cursor
                    && state.is_pressed() != self.dragging
                {
                    self.dragging = state.is_pressed();
                    let phase = if self.dragging {
                        TouchPhase::Started
                    } else {
                        TouchPhase::Ended
                    };
                    self.app.pointer(MOUSE, pos, phase);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, lines) => lines,
                    MouseScrollDelta::PixelDelta(p) => (p.y / window.scale_factor() / 40.0) as f32,
                };
                if lines.is_finite() {
                    self.app.zoom(1.1_f32.powf(lines.clamp(-6., 6.)));
                }
            }
            WindowEvent::PinchGesture { delta, .. } if delta.is_finite() => {
                self.app.zoom((1.0 + delta as f32).clamp(0.5, 2.0));
            }
            _ => {}
        }
        Ok(())
    }

    fn fail(&mut self, events: &ActiveEventLoop, error: anyhow::Error) {
        self.error = Some(error);
        events.exit();
    }
}

impl ApplicationHandler for Session {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if let Err(error) = self.resume(events) {
            self.fail(events, error);
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        if let Some(gpu) = &mut self.gpu {
            gpu.suspend();
        }
        self.window = None;
        self.update_focus();
    }

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Some(window) = self.window.clone()
            && window.id() == id
            && let Err(error) = self.handle(events, &window, event)
        {
            self.fail(events, error);
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if self.active
            && let Some(window) = &self.window
        {
            let next = self.clock.next();
            if next > Instant::now() {
                events.set_control_flow(ControlFlow::WaitUntil(next));
                return;
            }
            window.request_redraw();
        }
        events.set_control_flow(ControlFlow::Wait);
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.focused = false;
        self.update_focus();
    }
}
