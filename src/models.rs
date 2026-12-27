//! Low-poly farm miniatures. All dimensions are in metres, with +Z toward the viewer.

use crate::geo::Scene;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const INK: u32 = 0x312431;
const IVORY: u32 = 0xfff3d9;
const GOLD: u32 = 0xffc444;
const POPPY: u32 = 0xe44437;
const TIMBER: u32 = 0x874631;
const OAK: u32 = 0xc07b43;
const TEAL: u32 = 0x258785;
const GLASS: u32 = 0x75cddb;
const SIDES: [f32; 2] = [-1., 1.];

fn eye(s: &mut Scene, [x, y, z]: [f32; 3], width: f32, blink: bool) {
    let height = if blink { 0.25 } else { 1.32 };
    s.ball([x, y, z], [width, width * height, width], INK);
    if !blink {
        s.ball(
            [x - width * 0.17, y + width * 0.4, z + width * 0.34],
            [width * 0.36; 3],
            0xffffff,
        );
    }
}

pub fn joe(s: &mut Scene, x: f32, z: f32, yaw: f32, walk: f32, t: f32, kind: u8) {
    // Shirt, bib, skin and hair. Each job has a distinct silhouette and palette.
    let (shirt, bib, skin, hair) = match kind {
        1 => (0xffb836, 0x3da76f, 0xb46a44, 0x452a29),
        2 => (0x4a9e70, 0xf29536, 0xffc093, 0xb8522d),
        3 => (0x50bfcb, 0xffeed9, 0xd88757, 0x5c3326),
        4 => (0xb66ccc, 0x713e91, 0xffc8a4, 0xe79a36),
        5 => (0x4f9cbc, 0xfff7e9, 0xd98b5e, 0x502f2b),
        6 => (0xf27c8e, 0xa53a62, 0x975736, 0x30222b),
        7 => (0xffd054, 0x337c87, 0xffbc8d, 0x795044),
        _ => (POPPY, 0x286fc0, 0xffbc89, 0x834025),
    };
    let (sin, cos) = yaw.sin_cos();
    let local = |u: f32, y: f32, v: f32| [x + cos * u + sin * v, y, z + cos * v - sin * u];
    let (stride, lift) = (t * 10.).sin_cos();
    let swing = stride * walk;
    let bob = swing.abs() * 0.06 + (t * 3. + kind as f32).sin() * 0.012;
    let body = |u, y: f32, v| local(u, y + bob, v);

    s.shade(x, z, 0.87, 0.65);
    s.ball(body(0., 0.65, 0.), [0.59, 0.52, 0.56], shirt);
    s.ball(body(0., 0.49, 0.), [0.62, 0.43, 0.6], bib);
    s.rotated(body(0., 0.61, 0.26), [0.32, 0.19, 0.065], 0., yaw, 0., bib);
    for side in SIDES {
        let foot = side * 0.14;
        let step = swing * side * 0.20;
        let up = (lift * side).max(0.) * walk * 0.13;
        s.tube(
            body(foot, 0.42, 0.),
            local(foot, 0.14 + up, step),
            0.133,
            0.109,
            bib,
        );
        s.ball(
            local(foot, 0.112 + up, step + 0.036),
            [0.275, 0.225, 0.29],
            0x643a32,
        );
        s.tube(
            body(side * 0.16, 0.83, 0.092),
            body(side * 0.112, 0.63, 0.258),
            0.046,
            0.045,
            bib,
        );
        s.ball(body(side * 0.115, 0.658, 0.295), [0.068; 3], GOLD);

        let wrist = body(side * 0.357, 0.518 + step.abs() * 0.2, (0.064 - step) * 0.8);
        s.tube(body(side * 0.24, 0.735, 0.), wrist, 0.134, 0.105, shirt);
        s.ball(
            body(side * 0.386, 0.46 + step.abs() * 0.25, 0.064 - step),
            [0.225; 3],
            skin,
        );
    }

    // Tilt the face and hat together so the brim clears the eyes in the game camera.
    let (up, forward) = (0.46 + (t * 2.7).sin() * 0.025).sin_cos();
    let head =
        |u, h: f32, v: f32| body(u, 1.091 + forward * h + up * v, 0.03 + forward * v - up * h);
    s.ball(head(0., 0.02, -0.109), [0.84, 0.81, 0.81], hair);
    s.ball(head(0., 0., 0.), [0.805; 3], skin);
    let blink = (t + kind as f32 * 0.63).rem_euclid(4.1) > 3.96;
    for side in SIDES {
        s.ball(head(side * 0.398, -0.05, 0.), [0.151, 0.19, 0.15], skin);
        s.ball(head(side * 0.336, 0.125, 0.08), [0.144, 0.235, 0.17], hair);
        if matches!(kind, 1 | 3 | 4) {
            s.ball(head(side * 0.406, -0.174, -0.18), [0.24, 0.32, 0.25], hair);
            s.ball(head(side * 0.418, -0.118, -0.088), [0.112; 3], shirt);
        }
        eye(s, head(side * 0.15, 0.038, 0.36), 0.096, blink);
        s.ball(
            head(side * 0.226, -0.067, 0.312),
            [0.113, 0.076, 0.081],
            if matches!(kind, 1 | 6) {
                0xbb5948
            } else {
                0xf48969
            },
        );
        s.tube(
            head(0., -0.155, 0.367),
            head(side * 0.081, -0.12, 0.37),
            0.017,
            0.015,
            0x793329,
        );
    }
    s.ball(head(0., -0.052, 0.392), [0.094, 0.082, 0.086], skin);

    let hat = |h| head(0., h, 0.);
    match kind {
        0 | 2 => {
            let band = if kind == 0 { POPPY } else { shirt };
            let brim = if kind == 0 { 0.602 } else { 0.525 };
            s.tube(hat(0.225), hat(0.281), brim, brim + 0.012, 0xffd15a);
            s.tube(hat(0.277), hat(0.375), 0.396, 0.367, band);
            s.tube(hat(0.374), hat(0.498), 0.37, 0.304, 0xffc542);
            s.tube(hat(0.497), hat(0.523), 0.303, 0.256, 0xffdc73);
            s.tube(
                head(0.284, 0.329, 0.226),
                head(0.513, 0.50, 0.145),
                0.058,
                0.005,
                0x4a9a48,
            );
        }
        5 => {
            s.tube(hat(0.234), hat(0.416), 0.395, 0.375, IVORY);
            for i in -1..=1 {
                s.ball(
                    head(i as f32 * 0.228, if i == 0 { 0.565 } else { 0.505 }, 0.),
                    [0.46, 0.366, 0.59],
                    0xfffbef,
                );
            }
        }
        1 | 4 => {
            s.ball(head(0., 0.26, -0.094), [0.875, 0.572, 0.914], bib);
            s.tube(hat(0.202), hat(0.285), 0.401, 0.419, shirt);
            for side in SIDES {
                s.tube(
                    head(0., 0.324, -0.41),
                    head(side * 0.255, 0.247, -0.49),
                    0.093,
                    0.036,
                    shirt,
                );
            }
        }
        _ => {
            if kind == 6 {
                s.ball(head(0., 0.306, -0.358), [0.47; 3], hair);
            }
            s.tube(hat(0.222), hat(0.296), 0.391, 0.409, shirt);
            s.ball(
                head(0., 0.255, -0.025),
                [0.799, 0.504, 0.766],
                if kind == 3 { TEAL } else { bib },
            );
            s.tube(
                head(0., 0.232, 0.292),
                head(0., 0.279, 0.292),
                0.301,
                0.3,
                shirt,
            );
            s.ball(hat(0.51), [0.105; 3], shirt);
        }
    }
}

pub fn cow(s: &mut Scene, x: f32, z: f32, t: f32) {
    const PATCH: u32 = 0x403640;
    const PINK: u32 = 0xff9a91;
    let p = |u: f32, y, v: f32| [x + u, y, z + v];
    s.shade(x, z, 1.93, 1.14);
    for side in SIDES {
        for end in SIDES {
            let foot = |y| p(end * 0.46, y, side * 0.253);
            s.tube(foot(0.10), foot(0.57), 0.108, 0.135, IVORY);
            s.tube(foot(0.), foot(0.14), 0.13, 0.108, PATCH);
        }
    }
    let flick = (t * 3.4).sin();
    let tail = p(-0.967, 0.497 + 0.073 * flick.abs(), flick * 0.31);
    s.tube(p(-0.678, 0.924, 0.), tail, 0.052, 0.035, IVORY);
    s.ball(tail, [0.146, 0.228, 0.156], PATCH);
    s.ball(p(-0.13, 0.401, 0.), [0.534, 0.39, 0.459], PINK);
    s.ball(p(-0.045, 0.746, 0.), [1.53, 1.018, 1.014], IVORY);
    s.ball(p(-0.45, 0.83, 0.18), [0.73, 0.86, 0.667], PATCH);
    s.ball(p(0.014, 0.978, -0.119), [0.69, 0.66, 0.79], PATCH);
    s.ball(p(0.08, 0.657, 0.394), [0.348, 0.32, 0.248], PATCH);

    let nod = (t * 2.7).sin() * 0.039;
    let head = |u: f32, h: f32, v: f32| p(0.548 + u, 1.035 + h + nod, 0.305 + v);
    s.tube(
        head(0., -0.31, -0.19),
        head(0., -0.253, 0.006),
        0.32,
        0.339,
        POPPY,
    );
    s.tube(
        head(0., -0.533, 0.272),
        head(0., -0.313, 0.243),
        0.112,
        0.057,
        GOLD,
    );
    s.ball(head(0., 0., 0.), [0.954, 0.88, 0.782], IVORY);
    s.ball(head(-0.216, 0.135, 0.104), [0.49, 0.565, 0.525], PATCH);
    s.ball(head(0., -0.101, 0.311), [0.717, 0.416, 0.423], PINK);
    for side in SIDES {
        let ear = head(side * 0.538, 0.204 + (t * 5. + side).sin() * 0.026, 0.);
        s.ball(ear, [0.37, 0.208, 0.25], PATCH);
        s.ball(
            [ear[0], ear[1] + 0.011, ear[2] + 0.067],
            [0.253, 0.146, 0.147],
            PINK,
        );
        s.tube(
            head(side * 0.309, 0.223, 0.),
            head(side * 0.374, 0.515, -0.1),
            0.105,
            0.023,
            0xffd686,
        );
        let eye_pos = head(side * 0.201, 0.18, 0.32);
        s.ball(eye_pos, [0.172, 0.204, 0.113], 0xfffcf4);
        eye(
            s,
            [eye_pos[0], eye_pos[1] + 0.021, eye_pos[2] + 0.049],
            0.108,
            t.rem_euclid(5.) > 4.82,
        );
        s.ball(
            head(side * 0.129, -0.044, 0.493),
            [0.081, 0.082, 0.058],
            0xa04955,
        );
    }
}

pub fn hen(s: &mut Scene, x: f32, z: f32, t: f32) {
    // Two quick pecks, followed by a pause with the head held high.
    let phase = (t * 1.1 + x).rem_euclid(3.8);
    let peck = if phase < 1. {
        (phase * TAU).sin().powi(4)
    } else {
        0.
    };
    let p = |u: f32, y, v: f32| [x + u, y, z + v];
    s.shade(x, z, 0.83, 0.64);
    for side in SIDES {
        let foot = side * 0.117;
        s.tube(p(foot, 0.03, 0.), p(foot, 0.236, 0.), 0.04, 0.034, 0xf3931c);
        s.ball(p(foot, 0.036, 0.041), [0.156, 0.072, 0.189], 0xffa428);
    }
    for i in -1..=1 {
        let k = i as f32;
        s.tube(
            p(0.18, 0.425, -0.123),
            p(
                0.413 + k * 0.087,
                0.783 - k.abs() * 0.088,
                -0.284 + k * 0.081,
            ),
            0.128,
            0.045,
            IVORY,
        );
    }
    s.ball(p(0.02, 0.432, 0.), [0.786, 0.637, 0.68], 0xfff9ea);
    s.ball(p(0.134, 0.423, 0.232), [0.542, 0.376, 0.269], 0xffe6b0);
    let head = |u: f32, h: f32, v: f32| {
        p(
            -0.226 + u - 0.194 * peck,
            0.742 + h - peck * 0.445,
            0.166 + v + peck * 0.167,
        )
    };
    s.ball(head(0., 0., 0.), [0.549; 3], 0xfffcf5);
    for i in -1..=1 {
        let k = i as f32;
        s.ball(
            head(0., 0.269 - k.abs() * 0.036, k * 0.091),
            [0.133, 0.229, 0.161],
            POPPY,
        );
    }
    s.ball(head(0., -0.134, 0.213), [0.126, 0.16, 0.098], POPPY);
    s.tube(
        head(0., -0.003, 0.212),
        head(-0.012, -0.034 - peck * 0.194, 0.387),
        0.112,
        0.013,
        0xffaa18,
    );
    for side in SIDES {
        eye(s, head(side * 0.13, 0.062, 0.219), 0.074, peck > 0.85);
    }
}

pub fn fox(s: &mut Scene, x: f32, z: f32, t: f32) {
    const GINGER: u32 = 0xf66b26;
    const PAW: u32 = 0x593337;
    let p = |u: f32, y, v: f32| [x + u, y, z + v];
    s.shade(x, z, 1.53, 0.931);
    let wag = (t * 3.5).sin();
    let mid = p(-0.846, 0.476 + 0.117 * wag, -0.223 + 0.077 * wag);
    s.tube(p(-0.272, 0.363, -0.207), mid, 0.137, 0.234, GINGER);
    s.ball(mid, [0.517, 0.501, 0.501], GINGER);
    let tip = p(-1.305, 0.913 + 0.231 * wag, -0.271 + 0.185 * wag);
    let join = std::array::from_fn(|i| mid[i] * 0.79 + tip[i] * 0.21);
    s.tube(join, tip, 0.242, 0.025, IVORY);
    for side in SIDES {
        for end in SIDES {
            let leg = |y| p(end * 0.304, y, side * 0.161);
            s.tube(leg(0.071), leg(0.427), 0.077, 0.109, PAW);
            s.ball(leg(0.073), [0.214, 0.146, 0.195], PAW);
        }
    }
    s.ball(p(-0.057, 0.477, 0.), [1.06, 0.676, 0.659], GINGER);
    s.ball(p(0.303, 0.462, 0.115), [0.59, 0.554, 0.617], IVORY);
    let bob = (t * 2.1).sin() * 0.036;
    let head = |u: f32, h: f32, v: f32| p(0.359 + u, 0.87 + h + bob, 0.18 + v);
    for side in SIDES {
        let tip = side * (0.389 + 0.023 * (t * 4. + side).sin());
        s.tube(
            head(side * 0.256, 0.173, -0.052),
            head(tip, 0.637, -0.073),
            0.197,
            0.022,
            PAW,
        );
        s.triangle(
            head(side * 0.135, 0.254, 0.128),
            head(side * 0.409, 0.224, 0.142),
            head(tip, 0.558, -0.004),
            0xffad8b,
        );
    }
    s.ball(head(0., 0., 0.), [0.939, 0.802, 0.759], GINGER);
    for side in SIDES {
        s.tube(
            head(side * 0.147, -0.103, 0.166),
            head(side * 0.563, -0.036, 0.071),
            0.237,
            0.025,
            IVORY,
        );
        s.ball(
            head(side * 0.197, -0.115, 0.197),
            [0.367, 0.351, 0.376],
            IVORY,
        );
        eye(
            s,
            head(side * 0.185, 0.092, 0.329),
            0.105,
            (t + 1.6).rem_euclid(4.2) > 4.,
        );
    }
    s.ball(head(0., -0.089, 0.342), [0.467, 0.321, 0.386], IVORY);
    s.ball(head(0., -0.009, 0.508), [0.159, 0.118, 0.119], INK);
}

pub fn building(s: &mut Scene, x: f32, z: f32, kind: u8, t: f32) {
    match kind {
        1 => mill(s, x, z, t),
        3 => market(s, x, z),
        4 => barn(s, x, z),
        _ => cottage(s, x, z, kind == 2, t),
    }
}

fn door(s: &mut Scene, x: f32, z: f32, paint: u32) {
    s.cube([x, 0.845, z], [1.038, 1.69, 0.21], TIMBER);
    s.cube([x, 0.838, z + 0.086], [0.845, 1.496, 0.13], paint);
    for side in SIDES {
        s.cube(
            [x + side * 0.46, 0.845, z + 0.154],
            [0.103, 1.67, 0.072],
            IVORY,
        );
    }
    s.cube([x, 1.696, z + 0.15], [1.126, 0.124, 0.143], IVORY);
    s.cube([x, 1.229, z + 0.166], [0.5, 0.42, 0.035], IVORY);
    s.cube([x, 1.229, z + 0.19], [0.405, 0.322, 0.04], GLASS);
    s.cube([x, 1.229, z + 0.213], [0.048, 0.35, 0.019], IVORY);
    s.cube([x, 0.547, z + 0.16], [0.59, 0.61, 0.046], paint);
    s.ball([x + 0.306, 0.767, z + 0.203], [0.128; 3], GOLD);
    s.cube([x, 0.095, z + 0.196], [1.14, 0.19, 0.461], 0xe9c098);
}

fn flower_window(s: &mut Scene, x: f32, z: f32) {
    s.cube([x, 1.22, z], [0.769, 0.896, 0.125], TIMBER);
    s.cube([x, 1.22, z + 0.074], [0.62, 0.735, 0.058], GLASS);
    s.cube([x, 1.22, z + 0.115], [0.065, 0.744, 0.036], IVORY);
    s.cube([x, 1.22, z + 0.112], [0.636, 0.063, 0.036], IVORY);
    for side in SIDES {
        s.cube(
            [x + side * 0.48, 1.22, z + 0.049],
            [0.187, 0.891, 0.116],
            TEAL,
        );
    }
    s.cube([x, 0.706, z + 0.161], [0.916, 0.241, 0.306], 0xbe5432);
    s.cube([x, 0.814, z + 0.167], [0.985, 0.093, 0.351], 0xe67b47);
    for (i, color) in [GOLD, 0xff6694, POPPY, IVORY].into_iter().enumerate() {
        let u = x - 0.334 + i as f32 * 0.218;
        s.ball([u, 0.874, z + 0.199], [0.29, 0.235, 0.256], 0x57a53f);
        s.ball([u + 0.024, 0.965, z + 0.246], [0.164; 3], color);
    }
}

fn chimney(s: &mut Scene, x: f32, z: f32, t: f32) {
    s.cube([x, 3.257, z], [0.477, 1.323, 0.519], 0xb5573a);
    s.cube([x, 3.827, z], [0.55, 0.133, 0.61], IVORY);
    s.cube([x, 3.952, z], [0.626, 0.156, 0.683], 0x974330);
    s.cube([x, 4.031, z], [0.385, 0.024, 0.416], 0x562e31);
    for i in 0..3 {
        let age = (t * 0.434 + i as f32 / 3.).fract();
        let size = 0.367 * (age * PI).sin();
        if size > 0.01 {
            s.ball(
                [x + age * age * 0.813, 4.049 + age * 1.52, z + age * 0.101],
                [size; 3],
                0xffefd7,
            );
        }
    }
}

fn cottage(s: &mut Scene, x: f32, z: f32, bakery: bool, t: f32) {
    let wall = if bakery { 0xffb875 } else { 0xffdc94 };
    let (roof, tiles) = if bakery {
        (0x215d69, [0x358e93, 0x3c9b9b, 0x2e818e, 0x358e93])
    } else {
        (0xa13332, [0xdb4431, 0xe55035, 0xc9382e, 0xd94731])
    };
    s.shade(x, z, 4.75, 3.77);
    s.cube([x, 1.086, z], [3.62, 2.172, 2.54], wall);
    s.cube([x, 0.206, z], [3.697, 0.412, 2.613], 0xcf8359);
    s.cube([x, 0.407, z], [3.76, 0.118, 2.674], IVORY);
    s.cube([x, 2.04, z], [3.764, 0.155, 2.644], TIMBER);

    for side in SIDES {
        let end = x + side * 1.81;
        s.triangle(
            [end, 2.156, z - side * 1.303],
            [end, 3.184, z],
            [end, 2.156, z + side * 1.303],
            wall,
        );
        s.cube([end, 1.23, z], [0.113, 0.972, 1.024], TIMBER);
        s.cube([end + side * 0.044, 1.23, z], [0.081, 0.799, 0.868], GLASS);
        s.cube([end + side * 0.081, 1.23, z], [0.08, 0.8, 0.067], IVORY);
        s.cube([end + side * 0.08, 1.23, z], [0.08, 0.07, 0.89], IVORY);
        for corner in SIDES {
            s.cube(
                [x + side * 1.751, 1.199, z + corner * 1.219],
                [0.168, 1.655, 0.167],
                TIMBER,
            );
        }
        let pitch = side * 0.6435011;
        s.rotated(
            [x, 2.675, z + side * 0.75],
            [4.024, 0.18, 1.904],
            pitch,
            0.,
            0.,
            roof,
        );
        s.cube([x, 2.099, z + side * 1.463], [4.081, 0.159, 0.183], TIMBER);
        // Stagger the joints, cutting a half tile at each end of alternate courses.
        for row in 0..4 {
            let v = 0.375 * (row as f32 + 0.5);
            let stagger = row % 2;
            for col in 0..8 + stagger {
                let edge = col as f32 * 0.5 - 2. - stagger as f32 * 0.25;
                let left = edge.max(-2.);
                let right = (edge + 0.5).min(2.);
                let u = (left + right) * 0.5;
                let paint = tiles[(col + row * 3 + col / 3) % 4];
                s.rotated(
                    [x + u, 3.391 - v * 0.75, z + side * v],
                    [right - left - 0.014, 0.116, 0.45],
                    pitch * 1.099,
                    0.,
                    0.,
                    paint,
                );
            }
        }
        s.rotated(
            [x + side * 1.984, 2.709, z + 0.779],
            [0.113, 0.218, 1.976],
            0.6435011,
            0.,
            0.,
            IVORY,
        );
        s.rotated(
            [x + side * 1.984, 2.709, z - 0.779],
            [0.113, 0.218, 1.976],
            -0.6435011,
            0.,
            0.,
            IVORY,
        );
    }
    s.tube(
        [x - 2.067, 3.413, z],
        [x + 2.067, 3.413, z],
        0.114,
        0.114,
        tiles[1],
    );
    chimney(s, x + if bakery { -1.314 } else { 1.314 }, z - 0.409, t);

    if bakery {
        door(s, x - 1.023, z + 1.25, 0xac4c2b);
        bake_shop(s, x + 0.618, z + 1.263);
        return;
    }
    door(s, x, z + 1.25, TEAL);
    for side in SIDES {
        flower_window(s, x + side * 1.145, z + 1.266);
    }
    // A projecting dormer with a round, glazed attic window.
    s.cube([x, 2.776, z + 0.954], [1.101, 0.664, 0.714], wall);
    s.triangle(
        [x - 0.57, 3.102, z + 1.311],
        [x + 0.57, 3.102, z + 1.311],
        [x, 3.573, z + 1.311],
        wall,
    );
    for side in SIDES {
        let cap = [x + side * 0.338, 3.328, z + 0.778];
        s.rotated(cap, [0.933, 0.155, 1.361], 0., 0., -side * 0.665, tiles[1]);
        s.rotated(
            [cap[0], cap[1], z + 1.469],
            [0.947, 0.162, 0.106],
            0.,
            0.,
            -side * 0.665,
            IVORY,
        );
    }
    s.tube(
        [x, 2.919, z + 1.302],
        [x, 2.919, z + 1.378],
        0.293,
        0.293,
        TIMBER,
    );
    s.tube(
        [x, 2.919, z + 1.374],
        [x, 2.919, z + 1.41],
        0.227,
        0.227,
        GLASS,
    );
    s.cube([x, 2.919, z + 1.409], [0.047, 0.468, 0.034], IVORY);
    s.cube([x, 2.919, z + 1.41], [0.468, 0.047, 0.034], IVORY);
}

fn bake_shop(s: &mut Scene, x: f32, z: f32) {
    s.cube([x, 1.148, z], [1.951, 1.287, 0.194], TIMBER);
    s.cube([x, 1.174, z + 0.113], [1.713, 1.027, 0.067], 0x743c2e);
    s.cube([x, 0.718, z + 0.181], [2.033, 0.164, 0.557], OAK);
    for i in -1..=1 {
        let u = x + i as f32 * 0.544;
        s.ball([u, 0.924, z + 0.274], [0.532, 0.326, 0.396], 0xffb344);
        s.rotated(
            [u, 1.048, z + 0.352],
            [0.075, 0.071, 0.176],
            0.39,
            0.,
            0.,
            0xffdf8d,
        );
    }
    for i in -3..=3 {
        let u = x + i as f32 * 0.3;
        let c = if i % 2 == 0 { IVORY } else { 0xf57436 };
        s.rotated([u, 1.795, z + 0.224], [0.3, 0.097, 0.523], 0.401, 0., 0., c);
        s.cube([u, 1.639, z + 0.452], [0.299, 0.164, 0.084], c);
    }
    // A giant loaf on the roof doubles as the baker's trade sign.
    let sign = [x - 0.618, 3.102, z - 0.364];
    s.rotated(sign, [2.307, 0.167, 1.013], 0.6435011, 0., 0., TIMBER);
    s.ball(
        [sign[0], sign[1] + 0.087, sign[2] + 0.112],
        [2.07, 0.795, 0.764],
        0xf59a34,
    );
    for i in -1..=1 {
        s.rotated(
            [
                sign[0] + i as f32 * 0.473,
                sign[1] + 0.371 - (i as f32).abs() * 0.044,
                sign[2] + 0.316,
            ],
            [0.145, 0.098, 0.454],
            0.654,
            -0.307,
            0.,
            0xffe399,
        );
    }
}

fn mill(s: &mut Scene, x: f32, z: f32, t: f32) {
    s.shade(x, z, 3.951, 3.78);
    let at = |y| [x, y, z];
    s.tube(at(0.), at(3.622), 1.354, 0.798, 0xffe6af);
    for (y, r, h, c) in [
        (0., 1.4, 0.329, 0xab5541),
        (0.328, 1.406, 0.093, IVORY),
        (1.791, 1.113, 0.141, TIMBER),
        (3.34, 0.925, 0.203, TIMBER),
    ] {
        s.tube(at(y), at(y + h), r, r, c);
    }
    door(s, x, z + 1.246, TEAL);
    for side in SIDES {
        s.rotated(
            [x + side * 0.733, 2.411, z + 0.607],
            [0.376, 0.635, 0.155],
            0.,
            side * 0.943,
            0.,
            TIMBER,
        );
        s.rotated(
            [x + side * 0.776, 2.411, z + 0.648],
            [0.245, 0.517, 0.158],
            0.,
            side * 0.943,
            0.,
            GLASS,
        );
    }
    s.tube(at(3.539), at(3.668), 1.109, 1.112, 0xa3362e);
    s.tube(at(3.667), at(4.611), 1.125, 0.112, POPPY);
    s.ball(at(4.646), [0.283; 3], GOLD);

    let hub = |v| [x, 2.74, z + v];
    s.tube(hub(0.633), hub(1.663), 0.182, 0.194, TIMBER);
    for i in 0..4 {
        let angle = i as f32 * FRAC_PI_2 - t * 0.568;
        let (sin, cos) = angle.sin_cos();
        // Keep the spar, sail and battens in the same rotating frame.
        let sail =
            |u: f32, r: f32, v: f32| [x + cos * u - sin * r, 2.74 + cos * r + sin * u, z + v];
        s.rotated(
            sail(0., 1.202, 1.564),
            [0.128, 2.379, 0.15],
            0.,
            0.,
            angle,
            TIMBER,
        );
        s.rotated(
            sail(0.277, 1.54, 1.534),
            [0.504, 1.61, 0.078],
            0.,
            0.,
            angle,
            IVORY,
        );
        s.rotated(
            sail(0.523, 1.536, 1.587),
            [0.055, 1.688, 0.09],
            0.,
            0.,
            angle,
            OAK,
        );
        s.rotated(
            sail(0.27, 2.169, 1.577),
            [0.473, 0.217, 0.044],
            0.,
            0.,
            angle,
            POPPY,
        );
        for j in 0..5 {
            s.rotated(
                sail(0.282, 0.74 + j as f32 * 0.4, 1.602),
                [0.587, 0.054, 0.053],
                0.,
                0.,
                angle,
                OAK,
            );
        }
    }
    s.tube(hub(1.619), hub(1.745), 0.303, 0.264, POPPY);
    s.ball(hub(1.739), [0.293; 3], GOLD);
}

fn market(s: &mut Scene, x: f32, z: f32) {
    s.shade(x, z, 4.474, 3.346);
    s.cube([x, 0.083, z], [3.576, 0.166, 2.272], OAK);
    for side in SIDES {
        let u = x + side * 1.615;
        s.cube([u, 1.354, z - 0.736], [0.149, 2.7, 0.141], TIMBER);
        s.cube([u, 1.135, z + 0.874], [0.149, 2.262, 0.141], TIMBER);
        s.rotated(
            [u, 2.486, z - 0.117],
            [0.16, 0.16, 2.26],
            0.293,
            0.,
            0.,
            OAK,
        );
    }
    s.cube([x, 1.491, z - 0.718], [3.224, 0.12, 0.154], OAK);
    for i in -4..=4 {
        let u = x + i as f32 * 0.424;
        let cloth = if i % 2 == 0 { 0xe44143 } else { IVORY };
        s.rotated(
            [u, 2.614, z - 0.117],
            [0.424, 0.155, 2.388],
            0.293,
            0.,
            0.,
            cloth,
        );
        s.cube([u, 2.183, z + 1.026], [0.424, 0.236, 0.152], cloth);
        s.ball([u, 2.068, z + 1.024], [0.423, 0.257, 0.223], cloth);
    }
    // The sunflower medallion follows the slope of the canvas.
    let emblem = |u: f32, h: f32, v: f32| {
        [
            x + u,
            2.617 + h * 0.957 - v * 0.289,
            z - 0.12 + v * 0.957 + h * 0.289,
        ]
    };
    s.tube(
        emblem(0., 0.063, 0.),
        emblem(0., 0.133, 0.),
        0.72,
        0.72,
        0x236e64,
    );
    for i in 0..10 {
        let (sin, cos) = (TAU * i as f32 / 10.).sin_cos();
        s.ball(
            emblem(sin * 0.419, 0.139, cos * 0.419),
            [0.322, 0.267, 0.322],
            GOLD,
        );
    }
    s.tube(
        emblem(0., 0.133, 0.),
        emblem(0., 0.298, 0.),
        0.314,
        0.272,
        0x884325,
    );
    s.cube([x, 0.494, z + 0.767], [3.158, 0.83, 0.656], TIMBER);
    for i in -5..=5 {
        s.cube(
            [x + i as f32 * 0.281, 0.511, z + 1.106],
            [0.258, 0.679, 0.072],
            OAK,
        );
    }
    s.cube([x, 0.857, z + 0.797], [3.462, 0.148, 0.868], 0xeaac5b);
    // Cabbages, eggs, carrots and bread, sorted in open crates.
    for (i, color) in [0x70ba48, IVORY, 0xff861f, 0xeea039]
        .into_iter()
        .enumerate()
    {
        let u = x - 1.17 + i as f32 * 0.78;
        s.cube([u, 0.997, z + 0.822], [0.719, 0.208, 0.745], TIMBER);
        s.cube([u, 1.052, z + 1.184], [0.732, 0.122, 0.075], OAK);
        for k in SIDES {
            let at = u + k * 0.159;
            if i == 2 {
                s.tube(
                    [at, 1.073, z + 1.147],
                    [at, 1.278, z + 0.632],
                    0.044,
                    0.14,
                    color,
                );
                s.ball([at, 1.356, z + 0.551], [0.17, 0.203, 0.243], 0x57ae40);
            } else if i == 3 {
                s.ball([at, 1.167, z + 0.818], [0.314, 0.342, 0.706], color);
            } else {
                for j in SIDES {
                    let dims = if i == 0 {
                        [0.365; 3]
                    } else {
                        [0.244, 0.341, 0.244]
                    };
                    s.ball([at, 1.185, z + 0.841 + j * 0.145], dims, color);
                }
            }
        }
    }
}

fn barn(s: &mut Scene, x: f32, z: f32) {
    const RED: u32 = 0xc23430;
    const SLATE: u32 = 0x385169;
    s.shade(x, z, 4.642, 3.61);
    s.cube([x, 1.067, z], [3.62, 2.134, 2.54], RED);
    for i in -8..=8 {
        s.cube(
            [x + i as f32 * 0.211, 1.041, z + 1.278],
            [0.169, 2.044, 0.039],
            0xe74a34,
        );
    }
    s.cube([x, 0.172, z], [3.74, 0.344, 2.644], TIMBER);
    for side in SIDES {
        for end in SIDES {
            s.cube(
                [x + side * 1.764, 1.067, z + end * 1.224],
                [0.163, 2.134, 0.166],
                IVORY,
            );
        }
        // The break between the two pitches leaves space for the hayloft.
        for (u, height, length, angle) in
            [(1.533, 2.541, 1.562, 0.987), (0.567, 3.45, 1.396, 0.466)]
        {
            let turn = -side * angle;
            s.rotated(
                [x + side * u, height, z],
                [length, 0.216, 3.027],
                0.,
                0.,
                turn,
                SLATE,
            );
            s.rotated(
                [x + side * u, height, z + 1.527],
                [length, 0.156, 0.127],
                0.,
                0.,
                turn,
                IVORY,
            );
            for j in -2..=2 {
                s.rotated(
                    [
                        x + side * (u + angle.sin() * 0.115),
                        height + angle.cos() * 0.115,
                        z + j as f32 * 0.576,
                    ],
                    [length, 0.036, 0.058],
                    0.,
                    0.,
                    turn,
                    0x557388,
                );
            }
        }
        let front = z + side * 1.266;
        let left = [x - 1.125, 3.16, front];
        let right = [x + 1.125, 3.16, front];
        let a = [x - 1.828, 2.11, front];
        let b = [x + 1.828, 2.11, front];
        s.triangle(a, b, left, RED);
        s.triangle(b, right, left, RED);
        s.triangle(left, right, [x, 3.739, front], RED);
    }
    s.cube([x, 3.761, z], [0.197, 0.173, 3.127], SLATE);
    s.cube([x, 2.015, z + 1.344], [3.641, 0.171, 0.157], IVORY);
    s.cube([x, 2.713, z + 1.293], [1.073, 0.992, 0.111], IVORY);
    s.cube([x, 2.713, z + 1.364], [0.873, 0.81, 0.083], 0x5a3031);
    s.cube([x, 2.461, z + 1.458], [0.81, 0.337, 0.303], GOLD);
    for side in SIDES {
        s.cube(
            [x + side * 0.234, 2.46, z + 1.461],
            [0.05, 0.362, 0.32],
            0xba732d,
        );
    }
    s.cube([x, 0.967, z + 1.36], [2.246, 1.934, 0.104], 0x92292d);
    for side in SIDES {
        let center = x + side * 0.529;
        s.cube([center, 0.949, z + 1.438], [1.018, 1.799, 0.085], RED);
        for angle in SIDES {
            s.rotated(
                [center, 0.95, z + 1.496],
                [0.096, 1.974, 0.065],
                0.,
                0.,
                angle * 0.499,
                IVORY,
            );
        }
        s.cube(
            [x + side * 1.065, 0.964, z + 1.504],
            [0.128, 1.913, 0.111],
            IVORY,
        );
        s.cube(
            [x + side * 0.151, 0.994, z + 1.541],
            [0.077, 0.238, 0.084],
            TIMBER,
        );
    }
    s.cube([x, 0.964, z + 1.497], [0.13, 1.913, 0.116], IVORY);
}
