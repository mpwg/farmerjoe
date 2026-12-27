use glam::{Vec2, vec2};
// Screen axes in world XZ. The shader receives the very same two basis vectors.
use crate::level::{scene, view};
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub center: Vec2,
    pub width: f32,
    pub screen: Vec2,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            center: scene().spawn,
            width: view().width,
            screen: view().canvas,
        }
    }
}
impl Camera {
    pub fn resize(&mut self, w: u32, h: u32) {
        let size = vec2(w.max(1) as f32, h.max(1) as f32);
        self.screen = size * (view().canvas / size).min_element();
    }
    pub fn scale(self) -> f32 {
        self.screen.x / self.width
    }
    pub fn project(self, p: Vec2, y: f32) -> Vec2 {
        let d = p - self.center;
        self.screen * 0.5
            + vec2(
                view().right.dot(d),
                view().back().dot(d) * view().slope - y * view().rise(),
            ) * self.scale()
    }
    pub fn depth(p: Vec2, y: f32) -> f32 {
        view().back().dot(p) * view().rise() + y * view().slope
    }
    pub fn ground(self, p: Vec2) -> Vec2 {
        self.center + Self::direction((p - self.screen * 0.5) / self.scale())
    }
    pub fn direction(d: Vec2) -> Vec2 {
        view().right * d.x + view().back() * (d.y / view().slope)
    }
    pub fn shift(&mut self, delta: Vec2) {
        self.center -= Self::direction(delta / self.scale());
        self.constrain()
    }
    pub fn constrain(&mut self) {
        self.center = self.center.clamp(-view().limits, view().limits)
    }
    pub fn zoom(&mut self, factor: f32, p: Vec2) {
        let at = self.ground(p);
        self.width = (self.width * factor).clamp(view().zoom[0], view().zoom[1]);
        self.center += at - self.ground(p);
        self.constrain()
    }
    pub fn focus(&mut self, joe: Vec2, dt: f32) {
        let target = joe - view().back() * (view().focus * view().rise() / view().slope);
        self.center = self.center.lerp(target, 1. - (-view().lag * dt).exp());
        self.constrain()
    }
    pub fn data(self) -> [[f32; 4]; 12] {
        let v = view();
        let r = &scene().river;
        let [a, b, c, d, e] = v.radii;
        let mut data = [[0.; 4]; 12];
        data[0] = [
            self.center.x,
            self.center.y,
            self.width,
            self.screen.y / self.scale(),
        ];
        data[1] = [v.right.x, v.right.y, v.slope, v.rise()];
        data[2] = v.light;
        data[3] = r.curve;
        data[4] = r.pool;
        data[5..10].copy_from_slice(&v.roads);
        data[10] = [a, b, c, d];
        data[11][0] = e;
        data
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_keeps_pick() {
        let mut c = Camera::default();
        for [w, h] in crate::assets::controls().screens {
            c.resize(w, h);
            let x = crate::assets::controls().zoom_anchor;
            let at = c.ground(x);
            c.zoom(0.81, x);
            assert!(c.project(at, 0.).distance(x) < 0.001);
            assert!((c.project(at + Camera::direction(Vec2::X), 0.).y - x.y).abs() < 0.001);
            assert!((c.project(at + Camera::direction(Vec2::Y), 0.).x - x.x).abs() < 0.001);
        }
    }
}
