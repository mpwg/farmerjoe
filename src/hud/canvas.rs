//! All geometry and input use the camera's logical point space.
use super::{
    Canvas, Cmd, Color, Icon,
    layout::{Disc, Widget},
    ui,
};
use crate::{geo::rgb, render::Ink};
use glam::{Vec2, vec2};

pub(super) fn rgba(Color(col): Color, alpha: f32) -> [f32; 4] {
    let [r, g, b] = rgb(col);
    [r, g, b, alpha]
}

pub(super) fn digits(n: u32) -> u32 {
    n.checked_ilog10().unwrap_or_default() + 1
}

impl Canvas {
    pub fn hit(&self, p: Vec2) -> Option<Cmd> {
        self.buttons
            .iter()
            .rev()
            .find(|(pos, half, _)| p.cmpge(*pos - *half).all() && p.cmplt(*pos + *half).all())
            .map(|b| b.2)
    }

    pub(super) fn button(&mut self, pos: Vec2, size: Vec2, cmd: Cmd) {
        self.buttons.push((pos, size * 0.5, cmd))
    }

    fn vert(&mut self, p: Vec2, u: Vec2, data: [f32; 4], c: [f32; 4]) {
        let a = (p / self.size * 2. - Vec2::ONE) * (Vec2::X - Vec2::Y);
        self.strokes.push(Ink {
            a: [a.x, a.y, u.x, u.y],
            b: data,
            c,
        })
    }

    pub(super) fn begin(&mut self, size: Vec2) {
        self.strokes.clear();
        self.buttons.clear();
        self.size = size;
        // The shader samples the landscape under the UI with a full-screen triangle.
        for q in [Vec2::ZERO, Vec2::X * 2., Vec2::Y * 2.] {
            self.vert(q * size, q, [0., 0., -2., 0.], [1.; 4]);
        }
    }

    pub(super) fn shape(&mut self, pos: Vec2, half: Vec2, r: f32, x: Vec2, c: [f32; 4]) {
        let diagonal = Vec2::X - Vec2::Y;
        for corner in [
            -Vec2::ONE,
            diagonal,
            Vec2::ONE,
            -Vec2::ONE,
            Vec2::ONE,
            -diagonal,
        ] {
            let uv = corner * (half + Vec2::ONE);
            self.vert(
                pos + uv.x * x + uv.y * x.perp(),
                uv,
                [half.x, half.y, r.min(half.min_element()), 0.],
                c,
            );
        }
    }

    pub fn rect(&mut self, center: Vec2, size: Vec2, radius: f32, color: Color) {
        self.shape(center, size * 0.5, radius, Vec2::X, rgba(color, 1.))
    }

    pub fn dot(&mut self, pos: Vec2, radius: f32, color: Color) {
        self.shape(pos, Vec2::splat(radius), radius, Vec2::X, rgba(color, 1.))
    }

    pub(super) fn disc(&mut self, origin: Vec2, disc: &Disc) {
        self.shape(
            origin + disc.at,
            Vec2::splat(disc.radius),
            disc.radius,
            Vec2::X,
            rgba(disc.color, disc.alpha),
        )
    }

    pub fn line(&mut self, start: Vec2, end: Vec2, width: f32, color: Color) {
        let dir = end - start;
        self.shape(
            start + dir * 0.5,
            vec2(dir.length() + width, width) * 0.5,
            width * 0.5,
            dir.normalize_or(Vec2::X),
            rgba(color, 1.),
        )
    }

    pub fn poly(&mut self, points: &[Vec2], origin: Vec2, scale: f32, color: Color) {
        for i in 2..points.len() {
            for j in [0, i - 1, i] {
                self.vert(
                    origin + points[j] * scale,
                    Vec2::ZERO,
                    [0., 0., -1., 0.],
                    rgba(color, 1.),
                )
            }
        }
    }

    pub(super) fn number(&mut self, at: Vec2, n: u32, height: f32, col: Color) {
        let font = &ui().theme.numbers;
        let count = digits(n);
        for i in 0..count {
            let digit = (n / 10u32.pow(i) % 10) as u8;
            let center =
                at + Vec2::X * ((count - 1) as f32 * 0.5 - i as f32) * height * font.advance;
            for pair in font.paths[&digit].windows(2) {
                self.line(
                    center + pair[0] * height,
                    center + pair[1] * height,
                    height * font.stroke,
                    col,
                );
            }
        }
    }

    pub(super) fn label(&mut self, origin: Vec2, field: &Widget, n: u32) {
        self.number(origin + field.at, n, field.size, ui().theme.colors.ink);
    }

    pub(super) fn icon(&mut self, origin: Vec2, widget: &Widget, id: Icon) {
        ui().atlas.icon(self, id, origin + widget.at, widget.size)
    }

    pub(super) fn plate(&mut self, at: Vec2, size: Vec2, radius: f32, color: Color) {
        let plate = &ui().theme.plate;
        for layer in &plate.layers {
            self.shape(
                at + layer.offset,
                (size + layer.grow) * 0.5,
                radius + layer.rounding,
                Vec2::X,
                rgba(layer.color, layer.alpha),
            );
        }
        let face = &plate.face;
        self.rect(
            at + face.offset,
            size + face.grow,
            radius + face.rounding,
            color,
        );
    }

    pub(super) fn round(&mut self, at: Vec2, size: f32, id: Icon, color: Color, cmd: Cmd) {
        let style = &ui().theme.round;
        self.plate(at, Vec2::splat(size), size * 0.5, color);
        ui().atlas
            .icon(self, id, at + style.icon_offset, size * style.icon_ratio);
        self.button(at, Vec2::splat(size) + style.touch_growth, cmd);
    }

    pub(super) fn control(
        &mut self,
        origin: Vec2,
        field: &Widget,
        id: Icon,
        color: Color,
        cmd: Cmd,
    ) {
        self.round(origin + field.at, field.size, id, color, cmd)
    }

    pub(super) fn amount(&mut self, at: Vec2, id: Icon, n: u32, cmd: Cmd) {
        let theme = &ui().theme;
        let style = &theme.amount;
        let choice = if digits(n) > style.normal_digits {
            &style.wide
        } else {
            &style.normal
        };
        let size = vec2(choice.width, style.height);
        self.plate(at, size, style.height * 0.5, theme.colors.cream);
        self.icon(at - Vec2::X * choice.width * 0.5, &style.icon_from_left, id);
        self.number(
            at + style.text_offset,
            n,
            choice.text_size,
            theme.colors.ink,
        );
        self.button(at, size + style.touch_growth, cmd);
    }
}
