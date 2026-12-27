// SPDX-License-Identifier: AGPL-3.0-or-later
use super::{Canvas, Target};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use serde::Deserialize;

pub type Color = [u8; 4];
pub const COCOA: Color = [79, 45, 28, 255];
pub const BROWN: Color = [115, 73, 44, 255];
pub const FOREST: Color = [40, 100, 65, 255];
pub const CREAM: Color = [255, 246, 213, 255];
pub const BUTTER: Color = [255, 206, 79, 255];
pub const SAND: Color = [244, 224, 179, 255];
pub const BRICK: Color = [151, 59, 38, 255];
const SHADOW: Color = [66, 35, 14, 108];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    version: u8,
    units: String,
    pub(super) viewport: Vec2,
    pub margin: f32,
    pub gap: f32,
    pub inset: f32,
    radius: f32,
    rim: f32,
    shadow: f32,
    pub small: f32,
    pub body: f32,
    pub title: f32,
    pub symbol: f32,
    pub play: PlayLayout,
    pub menu: MenuLayout,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayLayout {
    pub top: f32,
    pub wallet: f32,
    pub plot: f32,
    pub bar: f32,
    pub icon: f32,
    pub shortcut: Vec2,
    pub hint: Vec2,
    pub joystick: f32,
    pub zoom: f32,
    pub message_seconds: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MenuLayout {
    pub width: f32,
    pub padding: f32,
    pub header: f32,
    pub row: f32,
    pub badge: f32,
    pub plots_per_page: usize,
}

impl Layout {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let config: Self = serde_json::from_slice(bytes).context("hud.json")?;
        config.validate().context("hud.json")?;
        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        ensure!(self.version == 1, "version {}", self.version);
        ensure!(self.units == "logical_px", "units {}", self.units);
        let p = &self.play;
        let m = &self.menu;
        ensure!(self.viewport.is_finite(), "viewport");
        ensure!(p.shortcut.is_finite(), "play.shortcut");
        ensure!(p.hint.is_finite(), "play.hint");
        for (key, value) in [
            ("viewport", self.viewport.min_element()),
            ("margin", self.margin),
            ("gap", self.gap),
            ("inset", self.inset),
            ("radius", self.radius),
            ("rim", self.rim),
            ("shadow", self.shadow),
            ("small", self.small),
            ("body", self.body),
            ("title", self.title),
            ("symbol", self.symbol),
            ("play.top", p.top),
            ("play.wallet", p.wallet),
            ("play.plot", p.plot),
            ("play.bar", p.bar),
            ("play.icon", p.icon),
            ("play.shortcut", p.shortcut.min_element()),
            ("play.hint", p.hint.min_element()),
            ("play.joystick", p.joystick),
            ("play.message_seconds", p.message_seconds),
            ("menu.width", m.width),
            ("menu.padding", m.padding),
            ("menu.header", m.header),
            ("menu.row", m.row),
            ("menu.badge", m.badge),
        ] {
            ensure!(value.is_finite() && value > 0.0, "{key} = {value}");
        }
        ensure!(p.zoom.is_finite() && p.zoom > 1.0, "play.zoom");
        let inner = self.viewport - self.margin * 2.0;
        let shortcuts = p.shortcut.x * 3.0 + self.gap * 2.0;
        ensure!(
            p.wallet + p.plot + p.top + self.gap * 2.0 <= inner.x,
            "play.top"
        );
        ensure!(
            p.joystick >= self.margin && shortcuts + p.joystick <= inner.x + self.margin,
            "play.shortcut"
        );
        ensure!(
            p.top * 3.0 + p.hint.y + p.shortcut.y + self.gap * 4.0 < inner.y,
            "play.hint"
        );
        let content = m.width - m.padding * 2.0;
        ensure!(
            m.width <= inner.x && content > (m.header + self.gap) * 2.0 + self.title,
            "menu.width"
        );
        ensure!(
            content > m.row + m.badge + self.gap * 2.0 + self.body
                && m.badge > m.row - self.inset * 2.0 + self.body,
            "menu.badge"
        );
        ensure!(m.plots_per_page > 0, "menu.plots_per_page");
        let rows = (m.plots_per_page as f32 + 1.0).max(5.0);
        ensure!(
            m.padding * 2.0 + m.header + (m.row + self.gap) * rows <= inner.y,
            "menu.row"
        );
        ensure!(
            self.shadow < self.gap && self.shadow < self.margin,
            "shadow"
        );
        ensure!(self.rim < self.radius && self.rim < self.inset, "rim");
        ensure!(
            self.small <= self.body && self.body <= self.title && self.title <= self.symbol,
            "small / body / title / symbol"
        );
        ensure!(
            p.icon < p.top
                && p.icon + self.small + self.rim * 2.0 <= p.shortcut.y
                && p.shortcut.x > p.shortcut.y - self.small,
            "play.icon"
        );
        ensure!(
            p.top + self.inset + self.title <= p.wallet.min(p.plot),
            "play.wallet / plot"
        );
        ensure!(
            p.icon + self.gap + self.body + self.inset * 2.0 <= p.hint.x.min(shortcuts)
                && p.hint.y >= self.inset * 2.0 + p.icon.max(self.body + self.small),
            "play.hint"
        );
        ensure!(
            p.bar + self.body + self.small + self.gap <= p.top,
            "play.bar"
        );
        ensure!(
            self.symbol.max(self.title + self.body) <= m.header
                && self
                    .symbol
                    .max(self.small + self.body)
                    .max(self.gap * 2.0 + self.small)
                    + self.inset * 2.0
                    <= m.row,
            "menu.header / row"
        );
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub pos: Vec2,
    pub size: Vec2,
}

impl Bounds {
    pub fn new(pos: Vec2, size: Vec2) -> Self {
        Self { pos, size }
    }

    pub fn center(self) -> Vec2 {
        self.pos + self.size * 0.5
    }

    pub fn contains(self, point: Vec2) -> bool {
        point.cmpge(self.pos).all() && point.cmplt(self.pos + self.size).all()
    }

    pub fn inset(self, pad: f32) -> Self {
        Self::new(self.pos + pad, self.size - pad * 2.0)
    }

    pub fn left(self, w: f32) -> Self {
        Self::new(self.pos, Vec2::new(w, self.size.y))
    }

    pub fn right(self, w: f32) -> Self {
        self.left(w).shift(Vec2::X * (self.size.x - w))
    }

    pub fn top(self, h: f32) -> Self {
        Self::new(self.pos, Vec2::new(self.size.x, h))
    }

    pub fn bottom(self, h: f32) -> Self {
        self.top(h).shift(Vec2::Y * (self.size.y - h))
    }

    pub fn shift(self, offset: Vec2) -> Self {
        Self::new(self.pos + offset, self.size)
    }

    fn scaled(self, scale: f32) -> Self {
        Self::new(self.pos * scale, self.size * scale)
    }
}

pub struct Painter<'a> {
    canvas: &'a mut Canvas,
    hits: &'a mut Vec<(Bounds, Target)>,
    pub style: &'a Layout,
    pub screen: Bounds,
    scale: f32,
}

impl<'a> Painter<'a> {
    pub fn new(
        canvas: &'a mut Canvas,
        style: &'a Layout,
        hits: &'a mut Vec<(Bounds, Target)>,
    ) -> Self {
        let scale = (canvas.size / style.viewport).min_element();
        let screen = Bounds::new(Vec2::ZERO, canvas.size / scale);
        Self {
            canvas,
            hits,
            style,
            screen,
            scale,
        }
    }

    pub fn hit(&mut self, area: Bounds, target: Target) {
        self.hits.push((area.scaled(self.scale), target));
    }

    pub fn fill(&mut self, area: Bounds, color: Color) {
        self.rect(area, self.style.radius, color);
    }

    pub fn rect(&mut self, area: Bounds, radius: f32, color: Color) {
        let Bounds { pos, size } = area.scaled(self.scale);
        let radius = (radius * self.scale).min(size.min_element() * 0.5);
        self.canvas
            .rect([pos.x, pos.y, size.x, size.y], radius, color);
    }

    pub fn card(&mut self, area: Bounds, color: Color) {
        let l = self.style;
        self.fill(area.shift(Vec2::Y * l.shadow), SHADOW);
        self.fill(area, BROWN);
        self.rect(area.inset(l.rim), l.radius - l.rim, color);
    }

    pub fn icon(&mut self, id: &str, area: Bounds) {
        let size = area.size.min_element() * self.scale;
        self.canvas
            .sprite(id, area.center() * self.scale, Vec2::splat(size));
    }

    pub fn text(&mut self, area: Bounds, text: &str, px: f32, color: Color, align: f32) {
        let target = area.scaled(self.scale);
        let at = target.pos + target.size * Vec2::new(align, 0.5);
        let px = (px * self.scale).min(target.size.y);
        let measured = self.canvas.measure(text, px);
        let px = if measured > target.size.x {
            px * target.size.x / measured
        } else {
            px
        };
        self.canvas.text(text, at, px, color, align);
    }

    pub fn center(&mut self, area: Bounds, text: &str, px: f32, color: Color) {
        self.text(area, text, px, color, 0.5);
    }

    pub fn lines(&mut self, area: Bounds, title: &str, detail: &str, color: Color) {
        let line = area.size.y * 0.5;
        self.text(area.top(line), title, self.style.body, color, 0.0);
        self.text(area.bottom(line), detail, self.style.small, color, 0.0);
    }
}
