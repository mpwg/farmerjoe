//! Unit meshes shared by the entire valley. Sizes are diameters, except tube radii.
use bytemuck::{Pod, Zeroable};
use glam::{EulerRot, Mat3, Vec3};

type P = [f32; 3];
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    p: P,
    n: P,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Instance {
    x: [f32; 4],
    y: [f32; 4],
    z: [f32; 4],
    c: [f32; 4],
}
pub const BALL: usize = 0;
pub const BOX: usize = 1;
pub const TUBE: usize = 2;
pub const TRI: usize = 3;
pub const SHADE: usize = 4;
pub const SMALL: usize = 5;
pub const KINDS: usize = 6;
#[derive(Default)]
pub struct Scene {
    pub sets: [Vec<Instance>; KINDS],
    pub time: f32,
}
pub fn rgb(c: u32) -> P {
    [
        (c >> 16 & 255) as f32 / 255.,
        (c >> 8 & 255) as f32 / 255.,
        (c & 255) as f32 / 255.,
    ]
}
impl Scene {
    pub fn ground(&mut self) {
        let [w, h, d, _] = crate::level::view().ground;
        self.add(
            SHADE,
            [0., h, 0.],
            Mat3::from_diagonal(Vec3::new(w, 1., d)),
            0x91c44c,
            -3.,
        )
    }
    pub fn clear(&mut self) {
        for batch in &mut self.sets {
            batch.clear()
        }
    }
    fn add(&mut self, kind: usize, p: P, m: Mat3, c: u32, flag: f32) {
        let [r, g, b] = rgb(c);
        self.sets[kind].push(Instance {
            x: m.x_axis.extend(p[0]).to_array(),
            y: m.y_axis.extend(p[1]).to_array(),
            z: m.z_axis.extend(p[2]).to_array(),
            c: [r, g, b, flag],
        })
    }
    pub fn ball(&mut self, p: P, s: P, c: u32) {
        let kind = if s[0].max(s[1]).max(s[2]) < 0.44 {
            SMALL
        } else {
            BALL
        };
        self.add(kind, p, Mat3::from_diagonal(s.into()), c, 0.)
    }
    pub fn cube(&mut self, p: P, s: P, c: u32) {
        self.oriented(p, Mat3::from_diagonal(s.into()), c)
    }
    pub fn oriented(&mut self, p: P, basis: Mat3, c: u32) {
        // The shader gives planar faces a narrow painted bevel.
        self.add(BOX, p, basis, c, -4.)
    }
    pub fn rotated(&mut self, p: P, s: P, rx: f32, ry: f32, rz: f32, c: u32) {
        let m = Mat3::from_euler(EulerRot::XYZ, rx, ry, rz) * Mat3::from_diagonal(s.into());
        self.oriented(p, m, c)
    }
    pub fn tube(&mut self, from: P, to: P, r1: f32, r2: f32, c: u32) {
        let d = Vec3::from(to) - Vec3::from(from);
        if d.length_squared() < 0.0000001 {
            return;
        }
        let n = d.normalize();
        let x = n.any_orthonormal_vector();
        self.add(
            TUBE,
            from,
            Mat3::from_cols(x * r1.max(0.00001), d, x.cross(n) * r1.max(0.00001)),
            c,
            1. + r2 / r1.max(0.00001),
        );
    }
    pub fn triangle(&mut self, a: P, b: P, c: P, color: u32) {
        let u = Vec3::from(b) - Vec3::from(a);
        let v = Vec3::from(c) - Vec3::from(a);
        self.add(
            TRI,
            a,
            Mat3::from_cols(u, u.cross(v).normalize_or(Vec3::Y), v),
            color,
            -2.,
        )
    }
    pub fn shade(&mut self, x: f32, z: f32, width: f32, depth: f32) {
        self.add(
            SHADE,
            [x, crate::level::view().ground[3], z],
            Mat3::from_diagonal(Vec3::new(width, 1., depth)),
            0x302b37,
            -1.,
        )
    }
}
pub fn mesh(kind: usize) -> Vec<Vertex> {
    let mut vs = Vec::new();
    let mut v = |p: Vec3, n: Vec3| {
        vs.push(Vertex {
            p: p.into(),
            n: n.into(),
        })
    };
    use std::f32::consts::{PI, TAU};
    let quad = [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)];
    match kind {
        BALL | SMALL => {
            let (cols, rows) = if kind == SMALL { (6, 4) } else { (10, 7) };
            let point = |i: i32, j: i32| {
                let (s, c) = (i as f32 * TAU / cols as f32).sin_cos();
                let (h, r) = ((j as f32 / rows as f32 - 0.5) * PI).sin_cos();
                Vec3::new(c * r, h, s * r)
            };
            for i in 0..cols {
                for j in 0..rows {
                    for (u, w) in quad {
                        let n = point(i + u, j + w);
                        v(n * 0.5, n);
                    }
                }
            }
        }
        BOX => {
            for n in [
                Vec3::X,
                Vec3::Y,
                Vec3::Z,
                Vec3::NEG_X,
                Vec3::NEG_Y,
                Vec3::NEG_Z,
            ] {
                let a = if n.y.abs() > 0.5 { Vec3::X } else { Vec3::Y };
                let b = n.cross(a);
                for (u, w) in quad {
                    let p = n * 0.5 + a * (u as f32 - 0.5) + b * (w as f32 - 0.5);
                    v(p, (n + p * 0.14).normalize());
                }
            }
        }
        TUBE => {
            for i in 0..10 {
                let point = |i: i32| {
                    let (s, c) = (i as f32 * TAU / 10.).sin_cos();
                    Vec3::new(c, 0., s)
                };
                for (u, w) in quad {
                    let n = point(i + u);
                    v(n + Vec3::Y * w as f32, n);
                }
                for n in [Vec3::Y, Vec3::NEG_Y] {
                    let o = n.max(Vec3::ZERO);
                    v(o, n);
                    v(o + point(i), n);
                    v(o + point(i + 1), n);
                }
            }
        }
        TRI => {
            for p in [Vec3::ZERO, Vec3::X, Vec3::Z] {
                v(p, Vec3::Y)
            }
        }
        SHADE => {
            for (u, w) in quad {
                v(Vec3::new(u as f32 - 0.5, 0., w as f32 - 0.5), Vec3::Y)
            }
        }
        _ => unreachable!(),
    }
    vs
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete_primitives() {
        for i in 0..super::KINDS {
            let vs = super::mesh(i);
            assert!(!vs.is_empty() && vs.len().is_multiple_of(3));
            assert!(
                vs.iter()
                    .all(|v| v.p.iter().chain(&v.n).all(|n| n.is_finite()))
            );
        }
    }
}
