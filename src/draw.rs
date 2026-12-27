// SPDX-License-Identifier: AGPL-3.0-or-later
//! Single-batch sprite, shape and typeset text drawing in physical pixels.
//! No simulation changes are made while building a frame.
mod atlas;
use crate::native::Files;
use anyhow::Result;
pub use atlas::Atlas;
use atlas::Typeface;
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use std::collections::HashMap;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [u8; 4],
}

#[derive(Clone, Copy)]
struct Region {
    min: Vec2,
    max: Vec2,
}
pub type Color = [u8; 4];
pub const WHITE: Color = [255; 4];

pub struct Canvas {
    pub size: Vec2,
    regions: HashMap<String, Region>,
    font: Typeface,
    circle: Region,
    pub vertices: Vec<Vertex>,
}

impl Canvas {
    pub fn new(files: &Files) -> Result<(Self, Atlas)> {
        atlas::load(files)
    }

    #[cfg(all(test, target_os = "macos"))]
    pub fn test(size: Vec2) -> Self {
        let files = Files::local(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"),
            Default::default(),
        );
        let (mut me, _) = Self::new(&files).unwrap();
        me.size = size;
        me
    }
    pub fn has(&self, id: &str) -> bool {
        self.regions.contains_key(id)
    }

    #[inline]
    fn quad(&mut self, r: Region, pos: Vec2, w: Vec2, h: Vec2, color: Color) {
        let make = |p: Vec2, uv: Vec2| Vertex {
            pos: p.to_array(),
            uv: uv.to_array(),
            color,
        };
        let a = make(pos, r.min);
        let b = make(pos + w, Vec2::new(r.max.x, r.min.y));
        let c = make(pos + w + h, r.max);
        let d = make(pos + h, Vec2::new(r.min.x, r.max.y));
        self.vertices.extend_from_slice(&[a, b, c, a, c, d]);
    }
    fn image(&mut self, region: Region, p: Vec2, size: Vec2, color: Color) {
        self.quad(region, p, Vec2::X * size.x, Vec2::Y * size.y, color);
    }

    pub fn sprite(&mut self, id: &str, center: Vec2, size: Vec2) {
        self.paint(id, center, size, 0., WHITE)
    }
    pub fn paint(&mut self, id: &str, center: Vec2, size: Vec2, radians: f32, color: Color) {
        let extent = size.abs().max_element();
        if (center + Vec2::splat(extent)).min_element() < 0.
            || (center - self.size).max_element() > extent
        {
            return;
        }
        if id == "gear" {
            let r = size.min_element();
            let ink = [88, 61, 36, 255];
            for i in 0..8 {
                let v = Vec2::from_angle(std::f32::consts::TAU * (i as f32) / 8.);
                self.disk(center + v * r * 0.36, Vec2::splat(r * 0.215), ink);
            }
            self.disk(center, Vec2::splat(r * 0.74), ink);
            self.disk(center, Vec2::splat(r * 0.34), [255, 234, 184, 255]);
            return;
        }
        let region = self.regions[id];
        let axis = Vec2::from_angle(radians);
        let w = axis * size.x;
        let h = axis.perp() * size.y;
        self.quad(region, center - (w + h) * 0.5, w, h, color);
    }
    pub fn disk(&mut self, at: Vec2, size: Vec2, color: Color) {
        self.image(self.circle, at - size * 0.5, size, color);
    }
    pub fn rect(&mut self, [x, y, w, h]: [f32; 4], radius: f32, color: Color) {
        if w <= 0. || h <= 0. || color[3] == 0 {
            return;
        }
        let r = radius.clamp(0., w.min(h) * 0.5);
        let lo = self.circle.min;
        let hi = self.circle.max;
        let mid = (lo + hi) * 0.5;
        let u = [lo.x, mid.x, mid.x, hi.x];
        let v = [lo.y, mid.y, mid.y, hi.y];
        let xs = [x, x + r, x + w - r, x + w];
        let ys = [y, y + r, y + h - r, y + h];
        for i in 0..3 {
            for j in 0..3 {
                let sz = Vec2::new(xs[i + 1] - xs[i], ys[j + 1] - ys[j]);
                if sz.min_element() <= 0. {
                    continue;
                }
                let uv = Region {
                    min: Vec2::new(u[i], v[j]),
                    max: Vec2::new(u[i + 1], v[j + 1]),
                };
                self.image(uv, Vec2::new(xs[i], ys[j]), sz, color)
            }
        }
    }
    pub fn measure(&self, s: &str, px: f32) -> f32 {
        s.chars().map(|ch| self.font.glyph(ch).advance).sum::<f32>() * px
    }
    pub fn text(&mut self, s: &str, at: Vec2, px: f32, color: Color, align: f32) {
        let mut pen = at - Vec2::X * self.measure(s, px) * align;
        for ch in s.chars() {
            let glyph = self.font.glyph(ch);
            if glyph.size.x > 0. {
                self.image(
                    glyph.region,
                    pen + glyph.offset * px,
                    glyph.size * px,
                    color,
                );
            }
            pen.x += glyph.advance * px;
        }
    }
}
