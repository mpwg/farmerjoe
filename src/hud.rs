// SPDX-License-Identifier: AGPL-3.0-or-later
//! Screen-space controls. A draw produces both pixels and the hit areas for that frame.

mod layout;
mod menu;
mod play;
#[cfg(all(test, target_os = "macos"))]
mod tests;

use crate::draw::Canvas;
use crate::game::{Farm, Game};
use anyhow::Result;
use glam::Vec2;
use layout::{Bounds, Layout, Painter};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Zoom(f32),
    Control(u8),
    Restart,
    Hire(usize, usize),
    Upgrade,
    Buy(usize),
    None,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Page {
    Play,
    Pause,
    Controls,
    Help { from_pause: bool },
    Confirm,
    Staff(usize),
    Land(usize),
    Capacity,
    Welcome { seconds: u64, earned: u64 },
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Target {
    Open(Page),
    Back,
    Apply(Action),
    Block,
}

pub struct Hud {
    layout: Layout,
    page: Page,
    hits: Vec<(Bounds, Target)>,
    notice: String,
    remaining: f32,
}

impl Hud {
    pub fn new(bytes: &[u8]) -> Result<Self> {
        Ok(Self {
            layout: Layout::parse(bytes)?,
            page: Page::Play,
            hits: Vec::new(),
            notice: String::new(),
            remaining: 0.0,
        })
    }

    pub fn draw(&mut self, canvas: &mut Canvas, game: &Game, farm: &Farm, control: u8) {
        self.hits.clear();
        if canvas.size.min_element() <= 0.0 {
            return;
        }
        let mut ui = Painter::new(canvas, &self.layout, &mut self.hits);
        if self.page == Page::Play {
            let notice = (self.remaining > 0.0).then_some(self.notice.as_str());
            ui.play(game, farm, control, notice);
        } else {
            ui.menu(self.page, game, farm, control);
        }
    }

    pub fn press(&mut self, at: Vec2) -> Option<Action> {
        // Ignore a second contact during a page change, until the new controls appear.
        if self.hits.is_empty() {
            return Some(Action::None);
        }
        let Some(&(_, target)) = self.hits.iter().rev().find(|(area, _)| area.contains(at)) else {
            return self.paused().then_some(Action::None);
        };
        match target {
            Target::Open(page) => self.open(page),
            Target::Back => self.back(),
            Target::Block => {}
            Target::Apply(action) => {
                if self.paused() {
                    self.open(Page::Play);
                }
                return Some(action);
            }
        }
        Some(Action::None)
    }

    fn open(&mut self, page: Page) {
        self.page = page;
        self.hits.clear();
    }

    pub fn back(&mut self) {
        self.open(match self.page {
            Page::Play | Page::Controls | Page::Help { from_pause: true } | Page::Confirm => {
                Page::Pause
            }
            _ => Page::Play,
        });
    }

    pub fn pause(&mut self) {
        if !self.paused() {
            self.open(Page::Pause);
        }
    }

    pub fn paused(&self) -> bool {
        self.page != Page::Play
    }

    pub fn land(&mut self) {
        self.open(Page::Land(0));
    }

    pub fn welcome(&mut self, seconds: u64, earned: u64) {
        self.open(Page::Welcome { seconds, earned });
    }

    pub fn message(&mut self, text: &str) {
        self.notice.clear();
        self.notice.push_str(text);
        self.remaining = self.layout.play.message_seconds;
    }

    pub fn tick(&mut self, dt: f32) {
        self.remaining = (self.remaining - dt).max(0.0);
    }
}

impl Hud {
    pub fn joystick(&self, size: Vec2) -> (Vec2, f32) {
        let scale = (size / self.layout.viewport).min_element();
        let inset = scale * self.layout.play.joystick * 0.5;
        (
            Vec2::new(inset, size.y - inset),
            inset - self.layout.margin * scale,
        )
    }
    pub fn draw_stick(&self, canvas: &mut Canvas, deflection: Vec2) {
        let (p, r) = self.joystick(canvas.size);
        let rim = Vec2::splat(2. * r);
        canvas.disk(p, rim, [76, 49, 21, 145]);
        canvas.disk(p, rim * 0.94, [255, 246, 214, 124]);
        let center = p + deflection * r;
        canvas.disk(center, rim * 0.45, layout::COCOA);
        canvas.disk(center, rim * 0.42, layout::BUTTER);
        canvas.disk(center, rim * 0.32, layout::CREAM);
    }
}
