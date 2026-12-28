// SPDX-License-Identifier: AGPL-3.0-or-later
use super::App;
use glam::Vec2;
use std::collections::{HashSet, VecDeque};
use winit::{event::TouchPhase, keyboard::KeyCode};

#[derive(Default, PartialEq)]
enum Gesture {
    #[default]
    Idle,
    Stick,
    Draw,
    Pinch,
}

#[derive(Default)]
pub(super) struct Input {
    pub route: VecDeque<Vec2>,
    pub sketch: VecDeque<Vec2>,
    pub stick: Vec2,
    pub stick_origin: Option<Vec2>,
    keys: HashSet<KeyCode>,
    gesture: Gesture,
    touches: Vec<(u64, Vec2)>,
}
impl Input {
    pub fn cancel_pointer(&mut self) {
        self.gesture = Gesture::Idle;
        self.stick = Vec2::ZERO;
        self.stick_origin = None;
        self.sketch.clear();
        self.touches.clear();
    }
    pub fn direction(&self) -> Vec2 {
        self.keys
            .iter()
            .map(|k| axis(*k))
            .sum::<Vec2>()
            .normalize_or(self.stick)
    }
    fn span(&self) -> Option<f32> {
        if self.touches.len() != 2 {
            return None;
        }
        let dist = self.touches[0].1.distance(self.touches[1].1);
        (dist > f32::EPSILON).then_some(dist)
    }
}
fn axis(key: KeyCode) -> Vec2 {
    use KeyCode::*;
    match key {
        KeyW | ArrowUp => Vec2::NEG_Y,
        KeyS | ArrowDown => Vec2::Y,
        KeyA | ArrowLeft => Vec2::NEG_X,
        KeyD | ArrowRight => Vec2::X,
        _ => Vec2::ZERO,
    }
}

impl App {
    pub fn key(&mut self, key: KeyCode, down: bool) {
        use KeyCode::*;
        if !down {
            self.input.keys.remove(&key);
            return;
        }
        if self.away {
            return;
        }
        if key == Escape {
            self.stop();
            if self.hud.paused() {
                self.hud.back()
            } else {
                self.hud.pause()
            }
            return;
        }
        if self.hud.paused() {
            return;
        }
        match key {
            Equal | NumpadAdd => self.zoom(1.15),
            Minus | NumpadSubtract => self.zoom(1. / 1.15),
            _ if axis(key) != Vec2::ZERO => {
                self.input.keys.insert(key);
            }
            _ => {}
        }
    }
    pub fn pointer(&mut self, id: u64, pos: Vec2, phase: TouchPhase) {
        use TouchPhase::*;
        if self.away {
            return;
        }
        if phase == Cancelled || !pos.is_finite() {
            self.input.cancel_pointer();
            return;
        }
        if phase == Started {
            if self.input.touches.is_empty() {
                if let Some(action) = self.hud.press(pos) {
                    if self.hud.paused() {
                        self.stop();
                    }
                    self.apply(action);
                    return;
                }
                if self.save.control == 0 {
                    self.input.gesture = Gesture::Draw;
                } else {
                    self.input.stick_origin = Some(pos);
                    self.input.gesture = Gesture::Stick;
                }
            } else {
                // Pinching zooms and immediately stops joystick movement.
                self.input.gesture = Gesture::Pinch;
                self.input.stick = Vec2::ZERO;
                self.input.stick_origin = None;
                self.input.sketch.clear();
            }
            self.input.touches.push((id, pos));
        }
        let Some(index) = self.input.touches.iter().position(|&(k, _)| id == k) else {
            return;
        };
        let old = self.input.span();
        self.input.touches[index].1 = pos;
        match self.input.gesture {
            Gesture::Pinch => {
                if phase == Moved
                    && let (Some(a), Some(b)) = (old, self.input.span())
                {
                    self.zoom(b / a);
                }
            }
            Gesture::Stick => {
                let center = self.input.stick_origin.expect("stick has an origin");
                let r = self.hud.joystick_radius(self.canvas.size);
                let d = ((pos - center) / r).clamp_length_max(1.);
                self.input.stick = if d.length() < self.scene.stick_dead_zone {
                    Vec2::ZERO
                } else {
                    d
                };
                if phase == Ended && d.length() < self.scene.stick_dead_zone {
                    let at = self.camera().to_world(pos);
                    if self
                        .save
                        .game
                        .plots
                        .iter()
                        .enumerate()
                        .any(|(i, p)| !p.owned && self.farm.contains(i, at))
                    {
                        self.stop();
                        self.hud.land();
                        return;
                    }
                }
            }
            Gesture::Draw => {
                let at = self.camera().to_world(pos);
                if let Some(i) = self.save.game.owned_at(&self.farm, at) {
                    let at = self.scene.destination(&self.farm, i, at);
                    let route = &mut self.input.sketch;
                    if route
                        .back()
                        .is_none_or(|p| at.distance(*p) >= self.scene.route_spacing)
                    {
                        route.push_back(at);
                    } else if phase == Ended {
                        *route.back_mut().unwrap() = at;
                    }
                }
                if phase == Ended {
                    if !self.input.sketch.is_empty() {
                        self.input.route = std::mem::take(&mut self.input.sketch);
                    } else if self
                        .save
                        .game
                        .plots
                        .iter()
                        .enumerate()
                        .any(|(i, p)| !p.owned && self.farm.contains(i, at))
                    {
                        self.stop();
                        self.hud.land();
                        return;
                    }
                }
            }
            Gesture::Idle => {}
        }
        if phase == Ended {
            self.input.touches.remove(index);
            if self.input.touches.is_empty() {
                self.input.cancel_pointer();
            }
        }
    }
}
