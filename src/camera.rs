use glam::{Vec2, vec2};
pub const SLOPE: f32 = 0.68;
pub const RISE: f32 = 0.7332121;
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub center: Vec2,
    pub width: f32,
    pub screen: Vec2,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            center: vec2(0., 0.3),
            width: 23.,
            screen: vec2(1440., 900.),
        }
    }
}
impl Camera {
    pub fn resize(&mut self, w: u32, h: u32) {
        let size = vec2(w as f32, h as f32);
        self.screen = size * (900. / size.y).min(1440. / size.x);
    }
    pub fn scale(self) -> f32 {
        self.screen.x / self.width
    }
    pub fn project(self, p: Vec2, y: f32) -> Vec2 {
        self.screen * 0.5
            + vec2(
                p.x - self.center.x,
                (p.y - self.center.y) * SLOPE - y * RISE,
            ) * self.scale()
    }
    pub fn ground(self, p: Vec2) -> Vec2 {
        self.center + (p - self.screen * 0.5) / self.scale() / vec2(1., SLOPE)
    }
    pub fn shift(&mut self, delta: Vec2) {
        self.center -= delta / self.scale() / vec2(1., SLOPE);
        self.constrain()
    }
    pub fn constrain(&mut self) {
        self.center = self.center.clamp(vec2(-11., -6.), vec2(11., 8.))
    }
    pub fn zoom(&mut self, factor: f32, p: Vec2) {
        let at = self.ground(p);
        self.width = (self.width * factor).clamp(8., 30.);
        self.center += at - self.ground(p);
        self.constrain()
    }
    pub fn data(self) -> [f32; 4] {
        [
            self.center.x,
            self.center.y,
            self.width,
            self.screen.y / self.scale(),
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
        }
    }
}
