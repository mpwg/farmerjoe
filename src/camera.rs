use glam::{Vec2, vec2};
// Screen axes in world XZ. The shader receives the very same two basis vectors.
const RIGHT: Vec2 = vec2(0.8, 0.6);
const BACK: Vec2 = vec2(-0.6, 0.8);
pub const SLOPE: f32 = 0.614;
pub const RISE: f32 = 0.789305;
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub center: Vec2,
    pub width: f32,
    pub screen: Vec2,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            center: vec2(0., 0.),
            width: 12.4,
            screen: vec2(1440., 900.),
        }
    }
}
impl Camera {
    pub fn resize(&mut self, w: u32, h: u32) {
        let size = vec2(w.max(1) as f32, h.max(1) as f32);
        self.screen = size * (900. / size.y).min(1440. / size.x);
    }
    pub fn scale(self) -> f32 {
        self.screen.x / self.width
    }
    pub fn project(self, p: Vec2, y: f32) -> Vec2 {
        let d = p - self.center;
        self.screen * 0.5 + vec2(RIGHT.dot(d), BACK.dot(d) * SLOPE - y * RISE) * self.scale()
    }
    pub fn depth(p: Vec2, y: f32) -> f32 {
        BACK.dot(p) * RISE + y * SLOPE
    }
    pub fn ground(self, p: Vec2) -> Vec2 {
        self.center + Self::direction((p - self.screen * 0.5) / self.scale())
    }
    pub fn direction(d: Vec2) -> Vec2 {
        RIGHT * d.x + BACK * (d.y / SLOPE)
    }
    pub fn shift(&mut self, delta: Vec2) {
        self.center -= Self::direction(delta / self.scale());
        self.constrain()
    }
    pub fn constrain(&mut self) {
        self.center = self.center.clamp(vec2(-15., -10.), vec2(15., 10.))
    }
    pub fn zoom(&mut self, factor: f32, p: Vec2) {
        let at = self.ground(p);
        self.width = (self.width * factor).clamp(7.5, 26.);
        self.center += at - self.ground(p);
        self.constrain()
    }
    pub fn focus(&mut self, joe: Vec2, dt: f32) {
        let target = joe - BACK * (0.78 * RISE / SLOPE);
        self.center = self.center.lerp(target, 1. - (-11. * dt).exp());
        self.constrain()
    }
    pub fn data(self) -> [f32; 8] {
        [
            self.center.x,
            self.center.y,
            self.width,
            self.screen.y / self.scale(),
            RIGHT.x,
            RIGHT.y,
            SLOPE,
            RISE,
        ]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_keeps_pick() {
        let mut c = Camera::default();
        for (w, h) in [(1920, 1200), (3456, 2234), (960, 600)] {
            c.resize(w, h);
            let x = vec2(450., 325.);
            let at = c.ground(x);
            c.zoom(0.81, x);
            assert!(c.project(at, 0.).distance(x) < 0.001);
            assert!(c.project(at + Camera::direction(Vec2::X), 0.).y.abs() - x.y < 0.001);
            assert!(c.project(at + Camera::direction(Vec2::Y), 0.).x.abs() - x.x < 0.001);
        }
    }
}
