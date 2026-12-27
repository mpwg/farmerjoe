use crate::{
    farm::{Crop, Plot},
    game::*,
    geo::Scene,
    models,
};
use glam::Vec2;
use std::f32::consts::TAU;

struct Random(u32);
impl Random {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
}
fn tree(s: &mut Scene, x: f32, z: f32, h: f32, i: usize) {
    let green = [0x679f3b, 0x459560, 0x86b537, 0x4c9745, 0x317c50][i % 5];
    s.shade(x + h * 0.18, z - 0.18, h * 1.12, h * 0.74);
    s.tube(
        [x, 0., z],
        [x - 0.03, h * 0.68, z],
        0.083 * h,
        0.041 * h,
        0x895335,
    );
    if i.is_multiple_of(3) {
        for j in 0..3 {
            let f = j as f32;
            s.tube(
                [x, h * (0.2 + 0.21 * f), z],
                [x, h * (0.71 + 0.19 * f), z],
                h * (0.315 - 0.058 * f),
                0.025,
                [0x1d7355, 0x348957, 0x68a74b][j],
            );
        }
    } else {
        for (u, y, w) in [(-0.15, 0.565, 0.475), (0.14, 0.59, 0.53), (0., 0.78, 0.51)] {
            s.ball([x + u * h, y * h, z], [w * h, w * h, w * h], green);
        }
        if i % 5 == 2 {
            for j in 0..4 {
                let n = j as f32;
                s.ball(
                    [
                        x + (n * 2.7).sin() * h * 0.22,
                        h * (0.48 + n * 0.09),
                        z + h * 0.22,
                    ],
                    [0.2; 3],
                    0xf4582e,
                )
            }
        }
    }
}
pub fn flower(s: &mut Scene, x: f32, z: f32, h: f32, t: f32, color: u32) {
    let tip = x + 0.075 * h * (t * 2.5 + x).sin();
    s.tube([x, 0., z], [tip, h, z], 0.043 * h, 0.03 * h, 0x459639);
    for a in [-1., 1.] {
        s.ball(
            [x + a * 0.15 * h, 0.44 * h, z],
            [0.4 * h, 0.16 * h, 0.22 * h],
            0x57ab27,
        );
    }
    for i in 0..5 {
        let a = i as f32 * TAU / 5. + 0.1 * t;
        s.ball(
            [
                tip + 0.268 * h * a.sin(),
                h + 0.19 * h * a.cos(),
                z - 0.19 * h * a.cos(),
            ],
            [0.385 * h; 3],
            color,
        );
    }
    s.ball([tip, h + 0.082 * h, z + 0.1 * h], [0.37 * h; 3], 0xffb920)
}
fn river_scene(s: &mut Scene, t: f32) {
    // Winding overlapping stretches with sand and bright shallows on both banks.
    for i in 0..67 {
        let z = i as f32 * 0.44 - 6.1;
        let x = river(z);
        let width = (1. - ((z + 4.4) * 0.46).abs()).max(0.) * 1.43;
        for (r, y, col) in [
            (1.74, 0.004, 0xe4c889),
            (1.485, 0.010, 0x6fded0),
            (1.25, 0.016, 0x31c3ca),
            (0.91, 0.022, 0x24adbf),
        ] {
            s.ball([x, y, z], [2. * (r + width), 0.009, 1.9 + width], col)
        }
        if i % 3 == 0 {
            let a = if i % 2 == 0 { 1. } else { -1. };
            s.ball(
                [x + a * (1.35 + width), 0.09, z],
                [0.46, 0.31, 0.43],
                [0xc1bba4, 0x929889, 0xa3a59b][i % 5 % 3],
            );
        }
    }
    for i in 0..32 {
        let a = i as f32;
        let z = (a * 3.1 + t * 0.86).rem_euclid(21.) - 4.;
        let x = river(z) + 0.91 * (a * 5.7).sin();
        s.ball(
            [x, 0.031, z],
            [0.17 + 0.24 * (t + a).sin().abs(), 0.012, 0.052],
            0x90eeeb,
        )
    }
    for i in 0..13 {
        let a = i as f32;
        let x = 2.92 + 0.52 * a;
        let h = 2.6 + (a * 0.67).sin() * 0.43;
        let z = -6.7 + 0.18 * (a * 1.1).cos();
        s.tube(
            [x, 0., z],
            [x, h, z],
            0.92,
            0.69,
            [0x878189, 0xab9d8b, 0x978e87][i % 3],
        );
        s.ball([x, h, z], [1.68, 0.48, 1.42], 0x74a635);
        if !(4..=8).contains(&i) {
            s.ball([x, 0.59, z + 0.66], [1.45, 1.53, 1.7], 0xa6a198);
        }
    }
    for i in 0..9 {
        let x = 4.78 + i as f32 * 0.283;
        let z = -5.76 + (i as f32 * 8.).cos() * 0.058;
        s.tube(
            [x, 2.88, z - 0.34],
            [x, 0.16, z + 0.63],
            0.2,
            0.259,
            [0x49cbdd, 0x8befef, 0x55dce4][i % 3],
        );
        let f = (i as f32 * 0.72 + t * 1.5).fract();
        s.tube(
            [x, 2.88 - 2.37 * f, z - 0.17 + 0.86 * f],
            [x, 2.54 - 2.37 * f, z - 0.03 + 0.86 * f],
            0.041,
            0.029,
            0xe6ffff,
        );
        s.ball(
            [x, 0.18, z + 0.79 + 0.11 * (t * 3. + i as f32).sin()],
            [0.81, 0.53, 0.85],
            0xc1f9f4,
        );
        s.ball(
            [x + 0.11, 0.66 - 0.4 * f, z + 1.1 + f * 0.3],
            [0.17; 3],
            0xf6fffe,
        );
    }
    let cx = river(BRIDGE);
    for i in -6..=6 {
        let u = i as f32;
        s.cube(
            [
                cx + 0.293 * u,
                0.079 + 0.14 * (1. - (u / 6.).powi(2)),
                BRIDGE,
            ],
            [0.28, 0.17, 1.85],
            if i % 2 == 0 { 0xd5924e } else { 0xe0a560 },
        );
    }
    for a in [-1., 1.] {
        let z = BRIDGE + a * 0.82;
        for i in -1..=1 {
            let x = cx + i as f32 * 1.72;
            s.tube([x, 0., z], [x, 0.81, z], 0.105, 0.105, 0x84442a);
            s.tube([x, 0.77, z], [x, 0.84, z], 0.12, 0.12, 0xf4cb79);
        }
        s.cube([cx, 0.56, z], [3.6, 0.115, 0.1], 0xb96831);
    }
}
fn plot(s: &mut Scene, p: Vec2, plot: Plot, t: f32) {
    let (x, z) = (p.x, p.y);
    s.shade(x, z, 2.55, 2.45);
    s.cube([x, 0.058, z], [2.075, 0.14, 2.01], 0x865036);
    for j in 0..3 {
        let a = x - 0.644 + j as f32 * 0.644;
        s.ball([a, 0.146, z], [0.63, 0.195, 1.94], 0xb37145);
        let (crop, h) = match plot {
            Plot::Empty => continue,
            Plot::Growing(c, h) => (c, h * 0.86 + 0.14),
            Plot::Ready(c) => (c, 1.),
        };
        for r in 0..3 {
            let b = z - 0.65 + 0.645 * r as f32;
            let f = (a + b * 3. + t * 2.3).sin() * 0.066 * h;
            match crop {
                Crop::Wheat => {
                    for side in [-1., 0., 1.] {
                        let y = 0.23 + h * (0.84 - 0.2 * side * side);
                        let u = a + f + side * h * 0.15;
                        let top = if h >= 0.95 { 0xffbc28 } else { 0xb1c430 };
                        s.tube([a, 0.2, b], [u, y, b], 0.042, 0.026, 0xcc9528);
                        s.ball([u, y, b], [0.148 * h, 0.44 * h, 0.17 * h], top);
                    }
                }
                Crop::Carrot => {
                    s.ball([a, 0.24, b], [0.36 * h, 0.52 * h, 0.375 * h], 0xff791c);
                    for side in [-1., 1.] {
                        s.tube(
                            [a, 0.24 + h * 0.16, b],
                            [a + side * 0.16 * h, 0.24 + h * 0.56, b],
                            0.024,
                            h * 0.095,
                            0x479f37,
                        )
                    }
                }
                Crop::Cabbage => {
                    for side in [-1., 1.] {
                        s.ball(
                            [a + side * h * 0.13, 0.23 + h * 0.12, b],
                            [0.33 * h, 0.3 * h, 0.52 * h],
                            0x429247,
                        )
                    }
                    s.ball([a, 0.24 + h * 0.2, b], [0.44 * h; 3], 0x94d344);
                }
            }
        }
    }
}
fn path(s: &mut Scene, a: [f32; 2], b: [f32; 2], r: f32) {
    let d = Vec2::from(a).distance(b.into());
    let n = (d * 1.7).ceil() as usize;
    for i in 0..=n {
        let v = Vec2::from(a).lerp(b.into(), i as f32 / n as f32);
        s.ball([v.x, 0.002, v.y], [r, 0.011, r], 0xdac080);
    }
}
fn fence(s: &mut Scene, x: f32, z: f32, n: usize) {
    for i in 0..=n {
        let x = x + i as f32 * 1.11;
        s.cube([x, 0.355, z], [0.14, 0.79, 0.15], 0xc48648);
        s.cube([x, 0.76, z], [0.18, 0.08, 0.2], 0xffdc92);
        if i < n {
            for y in [0.27, 0.57] {
                s.cube([x + 0.55, y, z], [1.12, 0.115, 0.085], 0xe9b56b)
            }
        }
    }
}
pub fn compose(s: &mut Scene, g: &Game, m: &Motion, t: f32) {
    s.clear();
    let mut r = Random(87);
    s.cube([0., -0.075, 0.], [68., 0.147, 65.], 0x8aba42);
    for i in 0..165 {
        let x = r.unit() * 43. - 21.;
        let z = r.unit() * 33. - 17.;
        if x.abs() < 14.3 && (-7.92..9.3).contains(&z) {
            continue;
        }
        tree(s, x, z, 1.98 + r.unit() * 3.48, i);
    }
    for (i, (x, z, h)) in [
        (-12., -3., 3.8),
        (-10.65, -0.55, 2.75),
        (-5.41, -5.95, 2.85),
        (-0.5, -5.9, 3.8),
        (9.82, -4.75, 3.92),
        (11.9, -2.14, 3.54),
        (12.95, 1.5, 2.9),
        (10.5, 7.88, 2.6),
        (-1.61, 8.94, 2.92),
        (-9.8, 9.21, 3.5),
        (3.93, 8.18, 2.63),
        (-12.0, 2.7, 3.5),
    ]
    .into_iter()
    .enumerate()
    {
        tree(s, x, z, h, i + 1)
    }
    for i in 0..550 {
        let x = r.unit() * 31. - 15.5;
        let z = r.unit() * 19. - 9.;
        if (x - river(z)).abs() < 1.77 || z < -3.2 && x > 3.1 && x < 8.9 {
            continue;
        }
        if i % 4 == 0 {
            let h = r.unit() * 0.24 + 0.18;
            for k in -1..=1 {
                let b = x + 0.18 * k as f32;
                s.ball(
                    [b, 0.12, z - k as f32 * 0.06],
                    [h * 0.6, h, h * 0.52],
                    0x569b38,
                );
                if k != 0 && i % 3 != 0 {
                    s.ball(
                        [b, h * 0.77, z - k as f32 * 0.06],
                        [0.135; 3],
                        [0xffeee0, 0xffdb2d, 0xff7655, 0xff9aba][(i / 8) % 4],
                    )
                }
            }
        } else {
            s.ball(
                [x, 0.001, z],
                [0.28 + r.unit() * 0.3, 0.007, 0.18 + r.unit() * 0.17],
                if i % 2 == 1 { 0x9ac74c } else { 0x79af3d },
            )
        }
    }
    for (a, b, w) in [
        ([-10., -1.89], [1.36, -1.89], 1.28),
        ([-2.77, -2.7], [0., 0.7], 1.55),
        ([1.98, -3.15], [0., 1.], 1.21),
        ([0., 0.66], [-1.28, 4.14], 2.08),
        ([-0.5, 1.], [4.57, 1.69], 1.54),
        ([-10.6, 4.17], [0.9, 4.17], 1.32),
        ([8.24, 1.7], [9.03, -0.2], 1.25),
        ([8.35, 1.7], [12., 5.98], 1.16),
    ] {
        path(s, a, b, w)
    }
    river_scene(s, t);
    for i in 0..65 {
        let x = r.unit() * 11. - 10.;
        let z = if i % 2 == 0 { 4.13 } else { -1.85 } + r.unit() - 0.5;
        s.ball(
            [x, 0.018, z],
            [0.13 + r.unit() * 0.14, 0.025, 0.104],
            0xeccf91,
        );
    }
    fence(s, -8.84, 7.94, 5);
    fence(s, -9.25, 4.91, 3);
    fence(s, -12., 0.74, 2);
    fence(s, 9.58, 4.21, 3);
    fence(s, -3.98, -2.83, 1);
    for (i, pos) in HOUSE.iter().enumerate() {
        models::building(s, pos.x, pos.y, i as u8, t)
    }
    for (i, p) in g.farm.plots.iter().enumerate() {
        plot(s, field(i), *p, t)
    }
    s.ball([ROCK.x, 0.44, ROCK.y], [1.65, 1.55, 1.34], 0x998e84);
    s.ball([ROCK.x, 1.03, ROCK.y], [1.12, 0.54, 1.1], 0x78a535);
    models::cow(s, COW.x, COW.y, t);
    models::hen(s, HEN.x, HEN.y, t);
    models::fox(s, FOX.x, FOX.y, t);
    if !g.found {
        flower(s, FLOWER.x, FLOWER.y, 1.23, t, 0x42a0ff)
    }
    let (x, z) = (GARDEN.x, GARDEN.y);
    s.tube([x, 0., z], [x, 0.24, z], 0.84, 0.93, 0xb85c32);
    s.tube([x, 0.235, z], [x, 0.28, z], 0.82, 0.82, 0x73402b);
    if g.planted {
        flower(
            s,
            x,
            z,
            0.46 + 0.92 * g.growth,
            t,
            if g.growth < 1. { 0x8ad95e } else { 0x3c9bff },
        );
        if g.growth >= 1. {
            let u = x + 0.45 * (t * 2.).cos();
            let y = 1.94 + (t * 3.).sin() * 0.15;
            for a in [-1., 1.] {
                let w = 0.25 + (t * 14.).cos() * 0.14;
                s.ball([u + a * w * 0.65, y, z], [w, 0.48, 0.22], 0xe756a0);
            }
            s.ball([u, y, z + 0.08], [0.09, 0.38, 0.16], 0x492442)
        }
    }
    let p = if g.relic {
        Vec2::new(-1.24, -2.61)
    } else {
        RELIC
    };
    s.tube([p.x, 0., p.y], [p.x, 0.5, p.y], 0.24, 0.43, 0x7f5edf);
    s.tube([p.x, 0.5, p.y], [p.x, 1., p.y], 0.43, 0., 0xc190ff);
    for (i, &hired) in g.farm.staff.iter().enumerate() {
        if hired {
            let v = [
                field(5),
                field(3),
                COW,
                HOUSE[1],
                HOUSE[2],
                HOUSE[3],
                GARDEN,
            ][i];
            let ax = v.x + (t * 1.28 + i as f32).sin() * 0.64;
            models::joe(
                s,
                ax,
                v.y + if i == 2 {
                    1.1
                } else if i < 2 {
                    1.33
                } else {
                    1.87
                },
                (t + i as f32).sin(),
                0.46,
                t,
                i as u8 + 1,
            );
        }
    }
    if g.found && !g.farm.staff[3] {
        models::joe(s, 8.85, -2.45, 0., 0., t, 4)
    }
    if let Some(q) = m.path.back() {
        for i in 0..12 {
            let a = t * 1.8 + i as f32 * TAU / 12.;
            s.ball(
                [q.x + 0.46 * a.cos(), 0.34, q.y + 0.46 * a.sin()],
                [0.138, 0.07, 0.138],
                0xfff2ae,
            )
        }
    }
    models::joe(
        s,
        g.joe[0],
        g.joe[1],
        m.yaw,
        if m.moving { 1. } else { 0. },
        t,
        0,
    );
}
