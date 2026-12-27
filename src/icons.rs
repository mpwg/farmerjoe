//! Wordless farm signs drawn in a 64-unit square centred on the origin.

use crate::hud::Canvas;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Coin,
    Sun,
    Glass,
    Book,
    Map,
    Bag,
    Home,
    Flower,
    Butterfly,
    Fox,
    Seed,
    Wheat,
    Carrot,
    Cabbage,
    Flour,
    Bread,
    Milk,
    Egg,
    Cow,
    Hen,
    Mill,
    Shop,
    Bed,
    Worker,
    Order,
    Check,
    Cross,
    Plus,
    Arrow,
    Lock,
    Sound,
    Mute,
    Waterfall,
    Shovel,
    Basket,
    Star,
    Back,
    Import,
    Export,
}

const INK: u32 = 0x503032;
const EYE: u32 = 0x302032;
const IVORY: u32 = 0xfffaeb;
const WHITE: u32 = 0xffffff;
const BUTTER: u32 = 0xffef93;
const GOLD: u32 = 0xffc634;
const HONEY: u32 = 0xe5891f;
const RED: u32 = 0xef4942;
const ROSE: u32 = 0xff9283;
const LEAF: u32 = 0x80cc44;
const FOREST: u32 = 0x286237;
const MINT: u32 = 0xc3ee69;
const SKY: u32 = 0x69d5ed;
const BLUE: u32 = 0x318bd4;
const NAVY: u32 = 0x263e69;
const WOOD: u32 = 0xb66536;
const OAK: u32 = 0xe79b50;
const SIDES: [i32; 2] = [-1, 1];

// Keep the geometry in local units, including line widths and corner radii.
struct Brush<'a> {
    canvas: &'a mut Canvas,
    x: f32,
    y: f32,
    scale: f32,
}

impl Brush<'_> {
    fn dot(&mut self, x: i32, y: i32, r: i32, color: u32) {
        let s = self.scale;
        self.canvas.dot(
            self.x + x as f32 * s,
            self.y + y as f32 * s,
            r as f32 * s,
            color,
        );
    }

    fn line(&mut self, x: i32, y: i32, a: i32, b: i32, w: i32, color: u32) {
        let s = self.scale;
        self.canvas.line(
            self.x + x as f32 * s,
            self.y + y as f32 * s,
            self.x + a as f32 * s,
            self.y + b as f32 * s,
            w as f32 * s,
            color,
        );
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        let s = self.scale;
        self.canvas.rect(
            self.x + x as f32 * s,
            self.y + y as f32 * s,
            w as f32 * s,
            h as f32 * s,
            r as f32 * s,
            color,
        );
    }

    fn poly<const N: usize>(&mut self, points: [[i32; 2]; N], color: u32) {
        let coords = points.map(|[x, y]| {
            [
                self.x + x as f32 * self.scale,
                self.y + y as f32 * self.scale,
            ]
        });
        self.canvas.poly(&coords, color);
    }

    fn eye(&mut self, x: i32, y: i32) {
        self.rect(x, y, 7, 9, 3, EYE);
        self.dot(x - 1, y - 2, 1, WHITE);
    }

    fn sparkle(&mut self, x: i32, y: i32) {
        self.line(x - 4, y, x + 4, y, 3, WHITE);
        self.line(x, y - 4, x, y + 4, 3, WHITE);
    }
}

pub fn icon(c: &mut Canvas, kind: Icon, x: f32, y: f32, size: f32) {
    use Icon::*;
    let p = &mut Brush {
        canvas: c,
        x,
        y,
        scale: size / 64.,
    };
    match kind {
        Coin => coin(p),
        Sun => sun(p),
        Glass => glass(p),
        Book => book(p),
        Map => map(p),
        Bag => bag(p),
        Home => home(p),
        Flower => flower(p),
        Butterfly => butterfly(p),
        Fox => fox(p),
        Seed => seed(p),
        Wheat => wheat(p),
        Carrot => carrot(p),
        Cabbage => cabbage(p),
        Flour => flour(p),
        Bread => bread(p),
        Milk => milk(p),
        Egg => egg(p),
        Cow => cow(p),
        Hen => hen(p),
        Mill => mill(p),
        Shop => shop(p),
        Bed => bed(p),
        Worker => worker(p),
        Order => order(p),
        Check | Cross | Plus | Arrow => sign(p, kind),
        Lock => lock(p),
        Sound | Mute => sound(p, kind == Mute),
        Waterfall => waterfall(p),
        Shovel => shovel(p),
        Basket => basket(p),
        Star => star(p),
        Back => back(p),
        Import | Export => transfer(p, kind == Import),
    }
}

// Split the five-pointed silhouette into convex pieces.
fn star_face(p: &mut Brush, r: i32, color: u32) {
    let a = r * 2 / 5;
    let b = r * 3 / 5;
    let c = r / 4;
    let d = r * 4 / 5;
    p.poly([[-a, 0], [0, -r], [a, 0]], color);
    p.poly([[-r, -c], [r, -c], [a, c], [-a, c]], color);
    p.poly([[-a, 0], [0, 0], [0, a], [-b, d]], color);
    p.poly([[a, 0], [0, 0], [0, a], [b, d]], color);
}

fn coin(p: &mut Brush) {
    p.rect(0, 0, 58, 62, 29, 0x864117);
    p.rect(0, 0, 52, 56, 26, HONEY);
    p.dot(0, -2, 26, BUTTER);
    p.dot(0, -1, 24, GOLD);
    p.dot(0, -1, 20, 0xce731e);
    p.dot(0, 1, 19, 0xffac20);
    star_face(p, 16, 0xae581c);
    star_face(p, 12, BUTTER);
    p.sparkle(-16, -16);
    p.dot(14, 14, 2, IVORY);
}

fn sun(p: &mut Brush) {
    for (x, y) in [(0, 28), (20, 20), (28, 0), (20, -20)] {
        for s in SIDES {
            p.line(s * x * 6 / 7, s * y * 6 / 7, s * x, s * y, 8, 0xda6417);
            p.line(s * x * 6 / 7, s * y * 6 / 7, s * x, s * y, 4, GOLD);
        }
    }
    p.dot(0, 0, 20, 0xaf501a);
    p.dot(0, 0, 17, HONEY);
    p.dot(0, -2, 15, GOLD);
    p.line(-10, -8, -7, -10, 3, BUTTER);
    p.dot(-6, 0, 2, INK);
    p.dot(6, 0, 2, INK);
    for s in SIDES {
        p.line(0, 8, s * 4, 5, 3, INK);
    }
}

fn glass(p: &mut Brush) {
    for s in SIDES {
        p.poly(
            [
                [-20, s * 24],
                [20, s * 24],
                [18, s * 11],
                [5, -s * 3],
                [-5, -s * 3],
                [-18, s * 11],
            ],
            NAVY,
        );
    }
    for s in SIDES {
        p.poly(
            [
                [-16, s * 23],
                [16, s * 23],
                [14, s * 12],
                [2, -s],
                [-2, -s],
                [-14, s * 12],
            ],
            SKY,
        );
        p.poly(
            [
                [-15, s * 23],
                [10, s * 23],
                [10, s * 12],
                [1, 0],
                [-2, 0],
                [-14, s * 12],
            ],
            0xd7fcfc,
        );
        p.line(-12, s * 17, -11, s * 13, 3, WHITE);
    }
    p.poly([[-11, -14], [12, -14], [1, 0], [-1, 0]], HONEY);
    p.poly([[-10, -14], [9, -14], [-1, -3]], GOLD);
    p.line(0, 0, 0, 7, 3, HONEY);
    p.poly([[-15, 22], [0, 10], [15, 22]], HONEY);
    p.poly([[-14, 22], [0, 10], [6, 22]], GOLD);
    for s in SIDES {
        p.rect(0, s * 25, 48, 13, 6, INK);
        p.rect(0, s * 25, 42, 7, 3, WOOD);
        p.line(-16, s * 25 - 1, 12, s * 25 - 1, 3, OAK);
    }
}

fn book(p: &mut Brush) {
    p.rect(0, 3, 62, 46, 6, INK);
    p.rect(0, 4, 56, 38, 3, RED);
    p.dot(0, 22, 7, INK);
    p.dot(0, 22, 4, WOOD);
    for s in SIDES {
        p.poly(
            [
                [0, -21],
                [13 * s, -26],
                [26 * s, -26],
                [26 * s, 17],
                [0, 22],
            ],
            INK,
        );
        p.poly(
            [
                [s, -18],
                [13 * s, -23],
                [23 * s, -23],
                [23 * s, 15],
                [s, 19],
            ],
            0xeabc76,
        );
        p.poly(
            [
                [s, -18],
                [14 * s, -23],
                [23 * s, -23],
                [23 * s, 11],
                [s, 16],
            ],
            IVORY,
        );
        p.line(s * 6, 7, s * 18, 4, 3, OAK);
        p.line(s * 6, 1, s * 18, -2, 3, OAK);
    }
    p.line(6, -6, 18, -9, 3, OAK);
    p.line(6, -12, 18, -15, 3, OAK);
    p.line(-19, -24, -19, -7, 7, 0xd6463c);
    p.line(-18, -24, -18, -9, 3, RED);
}

fn map(p: &mut Brush) {
    for (x, y, col) in [(-31, 5, 0xa9d865), (-11, -5, 0x6bb85b), (9, 5, 0xaddf73)] {
        p.poly(
            [
                [x, -21 + y],
                [x + 22, -21 - y],
                [x + 22, 21 - y],
                [x, 21 + y],
            ],
            INK,
        );
        p.poly(
            [
                [x + 2, -17 + y],
                [x + 20, -17 - y],
                [x + 20, 17 - y],
                [x + 2, 17 + y],
            ],
            col,
        );
    }
    p.line(-24, 14, -17, 5, 5, BUTTER);
    p.line(-17, 5, -4, 9, 5, BUTTER);
    p.line(-4, 9, 9, 6, 5, BUTTER);
    p.poly([[-5, -10], [24, -10], [10, 12]], INK);
    p.dot(10, -15, 15, INK);
    p.poly([[-1, -12], [21, -12], [10, 6]], RED);
    p.dot(10, -15, 12, RED);
    p.dot(10, -15, 6, IVORY);
    p.dot(4, -22, 2, ROSE);
}

fn bag(p: &mut Brush) {
    p.rect(0, -20, 26, 23, 9, INK);
    p.rect(0, -21, 18, 14, 5, OAK);
    p.rect(0, -20, 11, 11, 3, INK);
    p.rect(0, 12, 62, 29, 9, INK);
    p.rect(0, 12, 56, 22, 6, WOOD);
    p.rect(0, 4, 50, 53, 14, INK);
    p.rect(0, 4, 44, 47, 11, 0x167575);
    p.rect(0, -6, 45, 29, 11, INK);
    p.rect(0, -7, 39, 24, 9, 0x30b4a1);
    p.line(-14, -11, -11, -14, 4, 0x86e7bd);
    p.rect(0, 16, 34, 19, 6, INK);
    p.rect(0, 16, 28, 13, 4, 0x39b6a0);
    for s in SIDES {
        p.rect(s * 11, 2, 8, 15, 3, INK);
        p.rect(s * 11, 2, 4, 11, 2, OAK);
        p.dot(s * 11, 4, 2, GOLD);
    }
    p.line(-6, 15, 6, 15, 3, 0x166265);
    p.dot(5, 16, 2, GOLD);
}

fn home(p: &mut Brush) {
    p.rect(15, -13, 13, 26, 3, INK);
    p.rect(15, -13, 7, 20, 2, OAK);
    p.rect(0, 7, 49, 42, 5, INK);
    p.rect(0, 7, 42, 36, 2, 0xeaa15b);
    p.poly(
        [[-21, -4], [0, -23], [21, -4], [21, 20], [-21, 20]],
        0xffe6a8,
    );
    for (w, col) in [(13, INK), (7, RED)] {
        for s in SIDES {
            p.line(0, -24, 25 * s, -3, w, col);
        }
    }
    p.line(-21, -7, -5, -21, 3, ROSE);
    p.dot(0, -7, 6, INK);
    p.dot(0, -7, 3, SKY);
    p.rect(0, 14, 19, 25, 7, INK);
    p.rect(0, 15, 13, 20, 5, 0x27978b);
    p.dot(3, 15, 2, GOLD);
    p.line(-23, 26, 23, 26, 6, INK);
}

fn flower(p: &mut Brush) {
    let petals = [(0, -19), (18, -6), (11, 15), (-11, 15), (-18, -6)];
    for (x, y) in petals {
        p.dot(x, y, 13, NAVY);
    }
    for (x, y) in petals {
        p.dot(x, y, 10, 0x3167cd);
        p.dot(x, y - 2, 8, 0x4ab3ff);
        p.line(x - 4, y - 4, x - 2, y - 6, 3, 0xacebff);
    }
    p.dot(0, 0, 14, NAVY);
    p.dot(0, 0, 11, HONEY);
    p.dot(0, -2, 9, GOLD);
    p.dot(-3, -5, 3, BUTTER);
}

fn butterfly(p: &mut Brush) {
    for s in SIDES {
        p.line(0, -8, s * 8, -23, 3, INK);
        p.dot(s * 8, -23, 3, INK);
        p.dot(s * 14, 13, 14, INK);
        p.dot(s * 14, 13, 11, 0xac4caa);
        p.dot(s * 15, 11, 8, 0xf278ac);
        p.dot(s * 15, 15, 4, BUTTER);
        p.line(s * 8, 0, s * 18, -10, 28, INK);
        p.line(s * 8, 0, s * 18, -10, 21, 0xe54474);
        p.line(s * 9, -3, s * 18, -12, 16, 0xff818e);
        p.dot(s * 19, -10, 5, BUTTER);
        p.dot(s * 11, -4, 2, IVORY);
    }
    p.rect(0, 7, 12, 30, 6, INK);
    p.line(0, 11, 0, 15, 5, 0xa46065);
    p.dot(0, -5, 8, INK);
    p.dot(-2, -8, 2, IVORY);
}

fn fox(p: &mut Brush) {
    for s in SIDES {
        p.poly([[s * 27, -29], [s * 3, -15], [s * 22, 2]], INK);
        p.poly([[s * 23, -22], [s * 10, -13], [s * 20, -1]], ROSE);
    }
    p.poly(
        [[-31, 8], [-18, -14], [0, -19], [18, -14], [31, 8], [0, 28]],
        INK,
    );
    p.poly(
        [[-27, 7], [-16, -11], [0, -16], [16, -11], [27, 7], [0, 24]],
        0xf56b26,
    );
    p.poly([[-17, -8], [0, -16], [12, -12], [3, -7]], 0xff9a34);
    for s in SIDES {
        p.poly([[0, 15], [s * 16, 3], [s * 27, 7], [0, 24]], IVORY);
        p.eye(s * 11, 0);
        p.line(s * 15, 8, s * 18, 7, 3, ROSE);
    }
    p.rect(0, 15, 22, 12, 6, IVORY);
    p.rect(0, 11, 12, 8, 4, EYE);
    p.dot(-2, 10, 1, WHITE);
}

fn seed(p: &mut Brush) {
    p.line(0, 16, 0, -6, 9, FOREST);
    p.line(0, 16, 0, -6, 3, LEAF);
    for s in SIDES {
        let y = if s == 1 { -9 } else { 0 };
        p.poly(
            [
                [0, y - 3],
                [10 * s, y - 15],
                [29 * s, y - 19],
                [26 * s, y - 2],
                [16 * s, y + 6],
                [0, y + 6],
            ],
            FOREST,
        );
        p.poly(
            [
                [3 * s, y - 2],
                [12 * s, y - 12],
                [25 * s, y - 15],
                [23 * s, y - 4],
                [15 * s, y + 2],
                [3 * s, y + 3],
            ],
            LEAF,
        );
        p.poly(
            [
                [3 * s, y - 2],
                [12 * s, y - 12],
                [25 * s, y - 15],
                [3 * s, y + 3],
            ],
            MINT,
        );
        p.line(0, y + 5, 16 * s, y - 6, 3, FOREST);
    }
    p.rect(0, 21, 55, 14, 7, INK);
    p.rect(0, 17, 34, 19, 9, INK);
    p.rect(0, 21, 48, 8, 4, WOOD);
    p.rect(0, 18, 28, 13, 6, WOOD);
    p.line(-9, 17, -4, 15, 3, OAK);
    p.dot(8, 19, 2, OAK);
}

fn wheat(p: &mut Brush) {
    const HUSK: u32 = 0x8c4a19;
    p.line(-14, 27, 9, -18, 8, HUSK);
    p.line(-14, 27, 9, -18, 3, GOLD);
    p.poly([[-12, 16], [-26, 9], [-30, -6], [-14, -1]], FOREST);
    p.poly([[-16, 10], [-23, 7], [-26, -1], [-17, 2]], LEAF);
    p.poly([[-13, 21], [4, 9], [23, 10], [9, 22]], FOREST);
    p.poly([[-6, 18], [6, 12], [16, 13], [8, 18]], LEAF);
    for (x, y) in [(-7, 9), (-2, -1), (3, -11)] {
        p.poly(
            [
                [x, y + 5],
                [x - 12, y - 4],
                [x - 13, y - 19],
                [x - 2, y - 14],
                [x + 3, y - 5],
            ],
            HUSK,
        );
        p.poly(
            [
                [x - 1, y],
                [x - 9, y - 6],
                [x - 10, y - 14],
                [x - 4, y - 11],
                [x, y - 5],
            ],
            GOLD,
        );
        p.poly(
            [
                [x - 4, y + 3],
                [x + 5, y - 8],
                [x + 21, y - 10],
                [x + 16, y + 1],
                [x + 6, y + 5],
            ],
            HUSK,
        );
        p.poly(
            [
                [x + 2, y + 1],
                [x + 6, y - 5],
                [x + 16, y - 7],
                [x + 13, y - 1],
                [x + 6, y + 2],
            ],
            GOLD,
        );
        p.line(x + 6, y - 2, x + 10, y - 4, 2, BUTTER);
    }
    p.poly([[3, -11], [3, -23], [16, -32], [17, -20], [10, -12]], HUSK);
    p.poly(
        [[6, -14], [6, -22], [13, -27], [14, -21], [10, -16]],
        BUTTER,
    );
}

fn carrot(p: &mut Brush) {
    for (w, color) in [(13, FOREST), (7, LEAF)] {
        for (x, y) in [(9, -25), (24, -21), (25, -8)] {
            p.line(10, -10, x, y, w, color);
        }
    }
    p.line(19, -17, 23, -21, 3, MINT);
    p.poly(
        [
            [-27, 22],
            [-10, -13],
            [5, -17],
            [16, -6],
            [13, 10],
            [-21, 28],
            [-27, 28],
        ],
        INK,
    );
    p.dot(0, -1, 18, INK);
    p.poly(
        [
            [-23, 22],
            [-8, -10],
            [3, -14],
            [13, -4],
            [10, 8],
            [-21, 24],
            [-23, 24],
        ],
        0xf06422,
    );
    p.dot(0, -1, 15, 0xf06422);
    p.dot(-2, -3, 13, 0xff9827);
    p.poly([[-23, 23], [-12, -8], [8, 4]], 0xff9827);
    p.line(-14, 5, -8, -6, 4, 0xffd770);
    p.dot(-3, -10, 2, 0xffd770);
    p.line(9, 8, 4, 4, 3, 0xba431a);
    p.line(-6, 15, -9, 12, 3, 0xba431a);
    p.line(-12, -2, -7, 2, 3, 0xba431a);
}

fn cabbage(p: &mut Brush) {
    p.dot(0, -4, 26, FOREST);
    p.dot(0, -4, 23, 0x68bb4b);
    p.dot(-3, -7, 19, LEAF);
    p.dot(-6, -10, 13, MINT);
    p.line(-15, -12, -12, -16, 3, 0xf7ffb0);
    p.line(-9, -3, 5, -17, 3, 0x62ac3e);
    p.line(-1, -10, 0, -18, 3, 0x62ac3e);
    for s in SIDES {
        p.line(s * 15, 2, s * 7, 12, 33, FOREST);
        p.line(s * 15, 2, s * 7, 12, 27, 0x42a755);
        p.dot(s * 18, 0, 10, LEAF);
        p.line(s * 20, -3, s * 9, 13, 3, MINT);
        p.line(s * 15, 5, s * 22, 4, 3, MINT);
    }
    p.rect(0, 14, 39, 32, 14, FOREST);
    p.rect(0, 14, 33, 26, 11, 0x65b344);
    p.rect(-1, 11, 30, 20, 10, LEAF);
    p.line(0, 10, 0, 24, 3, MINT);
    for s in SIDES {
        p.line(0, 17, s * 8, 10, 3, MINT);
    }
}

fn flour(p: &mut Brush) {
    p.poly([[-19, -31], [19, -31], [11, -13], [-11, -13]], INK);
    p.poly([[-14, -28], [14, -28], [9, -16], [-9, -16]], 0xffdf9e);
    p.line(4, -18, 6, -24, 3, OAK);
    p.poly([[-25, 7], [-12, -18], [12, -18], [25, 7]], INK);
    p.rect(0, 14, 50, 33, 14, INK);
    p.poly([[-21, 7], [-10, -15], [10, -15], [21, 7]], 0xe3aa6c);
    p.rect(0, 14, 43, 26, 11, 0xe3aa6c);
    p.poly([[-21, 8], [-10, -15], [7, -15], [13, 8]], 0xffebb5);
    p.rect(-4, 12, 34, 24, 10, 0xffebb5);
    p.line(-13, -16, 13, -16, 8, INK);
    p.line(-13, -16, 13, -16, 4, RED);
    p.dot(0, 9, 15, 0x267d88);
    p.dot(0, 9, 12, IVORY);
    p.line(0, 17, 0, 2, 3, WOOD);
    for s in SIDES {
        p.line(0, 10, 5 * s, 5, 4, HONEY);
        p.line(0, 15, 5 * s, 11, 4, HONEY);
    }
}

fn bread(p: &mut Brush) {
    p.line(-13, 8, 13, -8, 37, INK);
    p.line(-13, 8, 13, -8, 30, 0xba5626);
    p.line(-14, 6, 12, -10, 27, OAK);
    p.line(-16, 4, 10, -12, 20, 0xffbf50);
    for x in [-12, 0, 12] {
        let y = -x * 3 / 5;
        p.line(x - 6, y - 6, x + 1, y + 1, 7, 0xb25424);
        p.line(x - 6, y - 7, x, y - 1, 4, 0xffeb9c);
    }
    p.dot(-22, 12, 2, BUTTER);
    p.dot(21, -10, 2, BUTTER);
    p.dot(-10, 16, 1, 0x97411c);
    p.dot(-6, 13, 1, 0x97411c);
}

fn milk(p: &mut Brush) {
    p.rect(0, 11, 40, 40, 9, NAVY);
    p.poly([[-20, 4], [-12, -23], [12, -23], [20, 4]], NAVY);
    p.rect(0, 11, 33, 33, 6, 0xa7dced);
    p.poly([[-16, 4], [-9, -23], [9, -23], [16, 4]], 0xa7dced);
    p.rect(-3, 10, 26, 30, 6, IVORY);
    p.poly([[-16, 3], [-9, -14], [6, -14], [12, 3]], IVORY);
    p.rect(0, -25, 32, 13, 5, NAVY);
    p.rect(0, -25, 26, 7, 3, RED);
    p.line(-9, -26, 1, -26, 2, ROSE);
    p.line(-10, -5, -7, -13, 3, WHITE);
    p.dot(0, 10, 12, BLUE);
    p.poly([[-5, 10], [0, 1], [5, 10]], WHITE);
    p.dot(0, 12, 5, WHITE);
}

fn egg(p: &mut Brush) {
    p.poly([[-23, 1], [-17, -18], [0, -26], [17, -18], [23, 1]], INK);
    p.dot(0, 7, 24, INK);
    p.dot(0, -13, 18, INK);
    p.poly(
        [[-20, 5], [-14, -17], [0, -24], [14, -17], [20, 5]],
        0xe9a260,
    );
    p.dot(0, 7, 20, 0xe9a260);
    p.dot(0, -13, 14, 0xe9a260);
    p.line(-3, 5, -2, -12, 28, 0xffd797);
    p.dot(-3, 6, 17, 0xffd797);
    p.line(-11, -7, -7, -16, 5, IVORY);
    p.dot(-3, -20, 2, IVORY);
    p.dot(7, 11, 2, 0xc9793d);
    p.dot(13, 6, 2, 0xc9793d);
    p.dot(4, 17, 1, 0xc9793d);
}

fn cow(p: &mut Brush) {
    for s in SIDES {
        p.line(14 * s, -13, 17 * s, -23, 10, INK);
        p.line(14 * s, -13, 17 * s, -23, 4, GOLD);
        p.line(17 * s, -9, 24 * s, -12, 16, INK);
        p.line(17 * s, -9, 24 * s, -12, 8, ROSE);
    }
    p.rect(0, 0, 45, 46, 19, INK);
    p.rect(0, 0, 38, 39, 16, IVORY);
    p.dot(-7, -8, 11, 0x51404a);
    p.dot(-8, -3, 6, IVORY);
    for s in SIDES {
        p.eye(s * 8, -3);
    }
    p.rect(0, 15, 45, 27, 13, INK);
    p.rect(0, 15, 38, 20, 10, 0xdb6467);
    p.rect(0, 13, 36, 16, 8, 0xff9a91);
    p.line(-9, 9, -5, 9, 3, 0xffc7ba);
    for s in SIDES {
        p.line(s * 8, 13, s * 7, 16, 5, 0xa04955);
    }
}

fn hen(p: &mut Brush) {
    for s in [-1, 0, 1] {
        p.line(s * 10, -16, s * 11, -23 + 4 * s.abs(), 17, INK);
    }
    for s in [-1, 0, 1] {
        p.line(s * 10, -13, s * 11, -23 + 4 * s.abs(), 10, RED);
    }
    p.dot(-2, -24, 2, ROSE);
    p.rect(0, 6, 53, 46, 22, INK);
    p.rect(0, 6, 46, 39, 18, 0xf2c67f);
    p.rect(-1, 4, 43, 35, 17, IVORY);
    p.rect(0, 20, 15, 21, 7, INK);
    p.rect(0, 21, 9, 14, 4, RED);
    for s in SIDES {
        p.line(s * 14, 10, s * 17, 9, 5, ROSE);
        p.eye(s * 10, 3);
    }
    p.poly([[-12, 10], [0, 2], [12, 10], [0, 21]], INK);
    p.poly([[-7, 10], [0, 6], [7, 10], [0, 16]], HONEY);
    p.poly([[-7, 10], [0, 6], [7, 10]], GOLD);
}

fn mill(p: &mut Brush) {
    p.poly([[-21, 29], [-14, -10], [14, -10], [21, 29]], INK);
    p.poly([[-17, 25], [-11, -7], [11, -7], [17, 25]], OAK);
    p.poly([[-17, 25], [-11, -7], [5, -7], [9, 25]], 0xffe6a8);
    p.poly([[-21, -4], [0, -29], [21, -4]], INK);
    p.poly([[-14, -7], [0, -23], [14, -7]], RED);
    p.rect(0, 20, 14, 19, 7, INK);
    p.rect(0, 21, 8, 12, 4, WOOD);
    for (x, y) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
        p.line(0, -6, 26 * x, -6 + 21 * y, 6, INK);
        p.line(13 * x, -6 + 10 * y, 24 * x, -6 + 20 * y, 12, INK);
        p.line(13 * x, -6 + 10 * y, 24 * x, -6 + 20 * y, 6, IVORY);
    }
    p.dot(0, -6, 8, INK);
    p.dot(0, -6, 5, GOLD);
    p.dot(-1, -7, 2, BUTTER);
}

fn shop(p: &mut Brush) {
    p.rect(0, 8, 50, 40, 4, INK);
    p.rect(0, 8, 43, 33, 2, OAK);
    p.rect(0, 7, 36, 22, 3, 0x703d34);
    for (x, color) in [(-11, RED), (0, GOLD), (11, LEAF)] {
        p.line(x, 11, x + 3, 4, 3, FOREST);
        p.dot(x, 13, 7, INK);
        p.dot(x, 13, 5, color);
        p.dot(x - 1, 12, 2, IVORY);
    }
    p.rect(0, 21, 56, 17, 5, INK);
    p.rect(0, 21, 49, 10, 2, WOOD);
    p.line(-22, 18, 22, 18, 4, OAK);
    p.poly([[-31, -5], [-21, -26], [21, -26], [31, -5]], INK);
    for i in -2..=2 {
        p.dot(i * 11, -4, 9, INK);
    }
    p.poly([[-27, -5], [-18, -23], [18, -23], [27, -5]], RED);
    for i in -2_i32..=2 {
        let col = if i.abs() == 1 { IVORY } else { RED };
        if col == IVORY {
            p.poly(
                [[i * 6, -23], [i * 12, -23], [i * 17, -4], [i * 5, -4]],
                IVORY,
            );
        }
        p.dot(i * 11, -4, 6, col);
    }
    p.line(-16, -21, 16, -21, 3, 0xff9a88);
}

fn bed(p: &mut Brush) {
    p.rect(-24, 0, 13, 48, 6, INK);
    p.rect(-24, 0, 7, 41, 3, WOOD);
    p.dot(-24, -18, 3, OAK);
    p.rect(0, 2, 47, 19, 8, INK);
    p.rect(-11, -5, 24, 15, 7, INK);
    p.rect(-11, -5, 18, 9, 4, IVORY);
    p.rect(9, 3, 36, 25, 9, INK);
    p.rect(9, 3, 29, 18, 6, BLUE);
    p.rect(9, 0, 27, 12, 6, SKY);
    p.line(0, -3, 0, 7, 4, IVORY);
    p.rect(24, 7, 13, 34, 6, INK);
    p.rect(24, 7, 7, 27, 3, WOOD);
    p.dot(24, -4, 3, OAK);
    p.rect(0, 14, 62, 12, 5, INK);
    p.rect(0, 14, 55, 5, 2, OAK);
}

fn worker(p: &mut Brush) {
    p.rect(0, 20, 51, 21, 10, INK);
    p.rect(0, 21, 43, 13, 6, RED);
    p.rect(0, 22, 24, 12, 3, BLUE);
    for s in SIDES {
        p.dot(9 * s, 23, 2, GOLD);
        p.dot(20 * s, 6, 7, INK);
        p.dot(20 * s, 6, 4, 0xffbc89);
    }
    p.rect(0, 0, 44, 41, 18, INK);
    p.rect(0, 1, 37, 33, 15, 0xd77445);
    p.rect(0, 0, 36, 30, 14, 0xffbc89);
    for s in SIDES {
        p.eye(s * 8, 3);
        p.line(10 * s, 10, 13 * s, 9, 4, ROSE);
        p.line(0, 12, s * 4, 10, 2, INK);
    }
    p.rect(0, -17, 40, 27, 10, INK);
    p.rect(0, -17, 33, 20, 7, GOLD);
    p.line(-11, -22, 2, -23, 3, BUTTER);
    p.rect(0, -14, 34, 7, 2, RED);
    p.rect(0, -8, 62, 11, 5, INK);
    p.rect(0, -8, 55, 5, 2, GOLD);
    p.line(14, -12, 24, -22, 8, FOREST);
    p.line(14, -12, 24, -22, 4, LEAF);
}

fn order(p: &mut Brush) {
    p.rect(0, 2, 48, 57, 7, INK);
    p.rect(0, 2, 42, 51, 5, WOOD);
    p.rect(0, 3, 34, 43, 3, 0xf1cf88);
    p.rect(0, 1, 34, 39, 3, IVORY);
    p.rect(0, -22, 26, 15, 5, INK);
    p.dot(0, -25, 7, INK);
    p.rect(0, -22, 20, 9, 3, GOLD);
    p.dot(0, -25, 3, IVORY);
    p.line(-10, 1, -3, 8, 6, FOREST);
    p.line(-3, 8, 10, -6, 6, FOREST);
    p.line(-10, 15, 10, 15, 3, OAK);
}

// Give the action marks broad strokes so their silhouettes also read on small badges.
fn sign(p: &mut Brush, kind: Icon) {
    let (edge, shadow, face, shine) = match kind {
        Icon::Check => (FOREST, 0x329d48, LEAF, MINT),
        Icon::Cross => (0x8c2635, 0xc52939, RED, ROSE),
        Icon::Plus => (FOREST, 0x179d61, 0x50cd78, MINT),
        _ => (NAVY, 0x206bba, BLUE, SKY),
    };
    for (w, y, c) in [
        (18, 1, edge),
        (11, 1, shadow),
        (8, -1, face),
        (3, -3, shine),
    ] {
        match kind {
            Icon::Check => {
                p.line(-22, y - 1, -7, y + 14, w, c);
                p.line(-7, y + 14, 22, y - 15, w, c);
            }
            Icon::Cross => {
                p.line(-20, y - 20, 20, y + 20, w, c);
                p.line(-20, y + 20, 20, y - 20, w, c);
            }
            Icon::Plus => {
                p.line(0, y - 22, 0, y + 22, w, c);
                p.line(-22, y, 22, y, w, c);
            }
            _ => {
                p.line(-22, y, 22, y, w, c);
                for s in SIDES {
                    p.line(5, y + 17 * s, 22, y, w, c);
                }
            }
        }
    }
}

fn lock(p: &mut Brush) {
    p.rect(0, -10, 38, 43, 17, INK);
    p.rect(0, -9, 31, 37, 14, 0x88afba);
    p.rect(0, -8, 18, 26, 9, INK);
    p.rect(0, -6, 12, 23, 6, IVORY);
    p.line(-11, -18, -8, -22, 3, IVORY);
    p.rect(0, 11, 53, 39, 9, INK);
    p.rect(0, 11, 46, 32, 6, HONEY);
    p.rect(-1, 9, 44, 27, 6, GOLD);
    p.dot(0, 8, 7, INK);
    p.poly([[-3, 9], [3, 9], [5, 21], [-5, 21]], INK);
    p.line(-17, 2, -10, 2, 3, BUTTER);
    p.dot(16, 19, 2, BUTTER);
}

fn sound(p: &mut Brush, muted: bool) {
    p.rect(-20, 0, 22, 28, 5, NAVY);
    p.poly([[-21, -10], [3, -25], [3, 25], [-21, 10]], NAVY);
    p.rect(-20, 0, 15, 21, 3, BLUE);
    p.poly([[-15, -10], [-1, -19], [-1, 19], [-15, 10]], BLUE);
    p.poly([[-15, -10], [-1, -19], [-1, 6], [-15, 4]], SKY);
    p.line(-24, -6, -24, 0, 3, IVORY);
    if muted {
        for (w, c) in [(10, INK), (5, RED)] {
            for s in SIDES {
                p.line(10, s * 9, 27, -s * 9, w, c);
            }
        }
    } else {
        for s in SIDES {
            p.line(11, s * 9, 14, s * 3, 6, NAVY);
            p.line(20, s * 17, 25, s * 10, 6, NAVY);
            p.line(25, s * 10, 27, s * 3, 6, NAVY);
        }
        p.line(14, 3, 14, -3, 6, NAVY);
        p.line(27, 3, 27, -3, 6, NAVY);
    }
}

fn waterfall(p: &mut Brush) {
    p.rect(0, 2, 56, 46, 12, INK);
    p.rect(0, 2, 50, 39, 10, 0x987261);
    p.rect(0, -15, 62, 20, 10, FOREST);
    p.rect(0, -15, 56, 14, 7, LEAF);
    p.line(-24, -17, -18, -17, 3, MINT);
    p.poly([[-22, 24], [-15, -26], [15, -26], [22, 24]], NAVY);
    p.poly([[-18, 23], [-12, -23], [12, -23], [18, 23]], BLUE);
    p.poly([[-16, 22], [-11, -23], [5, -23], [10, 22]], SKY);
    p.line(-7, -16, -10, 8, 4, 0xd4fcff);
    p.line(2, -3, 3, 8, 3, IVORY);
    p.line(8, -16, 9, -9, 3, SKY);
    p.line(-20, 21, 20, 21, 20, NAVY);
    p.line(-20, 21, 20, 21, 13, SKY);
    for (x, y) in [(-18, 16), (-7, 13), (6, 16), (16, 14)] {
        p.dot(x, y, 7, 0xd4fcff);
        p.dot(x - 1, y - 2, 4, WHITE);
    }
    p.line(-11, 24, 1, 24, 3, BLUE);
}

fn shovel(p: &mut Brush) {
    p.line(-10, 10, 14, -14, 14, INK);
    p.line(-10, 10, 14, -14, 7, WOOD);
    p.line(-12, 10, 13, -15, 3, OAK);
    p.poly([[2, -20], [11, -30], [30, -11], [20, -2], [6, -6]], INK);
    p.poly([[6, -20], [11, -25], [25, -11], [20, -6], [10, -10]], RED);
    p.poly([[8, -18], [18, -8], [11, -11]], INK);
    p.line(10, -22, 20, -12, 3, ROSE);
    p.poly(
        [[-30, 27], [-28, 9], [-14, -6], [6, 14], [-9, 28], [-25, 30]],
        NAVY,
    );
    p.poly(
        [[-26, 26], [-24, 11], [-14, -1], [1, 14], [-11, 25]],
        0x77acbf,
    );
    p.poly([[-26, 26], [-24, 11], [-14, -1], [-6, 7]], 0xc5e5e9);
    p.line(-17, 17, -8, 8, 5, NAVY);
    p.line(-20, 10, -15, 5, 3, WHITE);
}

fn basket(p: &mut Brush) {
    p.rect(0, -6, 47, 45, 21, INK);
    p.rect(0, -6, 40, 38, 18, OAK);
    p.rect(0, -5, 32, 32, 15, INK);
    p.rect(0, -4, 26, 28, 13, IVORY);
    for (x, y, c) in [(-13, 0, RED), (0, -5, GOLD), (13, 0, LEAF)] {
        p.line(x, y, x + 2, y - 11, 4, FOREST);
        p.dot(x, y, 10, INK);
        p.dot(x, y, 7, c);
        p.dot(x - 2, y - 2, 2, IVORY);
    }
    p.poly([[-30, 3], [30, 3], [21, 28], [-21, 28]], INK);
    p.poly([[-25, 5], [25, 5], [19, 25], [-19, 25]], WOOD);
    for i in -2..=2 {
        p.line(i * 9, 7, i * 7, 22, 5, OAK);
    }
    p.line(-20, 16, 20, 16, 3, WOOD);
    p.rect(0, 5, 62, 13, 5, INK);
    p.rect(0, 5, 55, 6, 3, OAK);
    p.line(-22, 4, -3, 4, 3, 0xffd17c);
}

fn star(p: &mut Brush) {
    star_face(p, 32, 0x92401d);
    star_face(p, 26, HONEY);
    star_face(p, 23, GOLD);
    p.poly([[-20, -5], [0, -5], [0, 2]], BUTTER);
    p.poly([[-5, -4], [0, -19], [0, 2]], BUTTER);
    p.poly([[0, 2], [9, 4], [12, 16]], 0xffdb43);
    p.line(-3, -8, -1, -13, 3, IVORY);
}

fn back(p: &mut Brush) {
    for (w, y, c) in [(16, 0, INK), (9, 0, HONEY), (6, -1, GOLD)] {
        p.line(-23, -4 + y, 6, -4 + y, w, c);
        p.line(6, -4 + y, 17, 1 + y, w, c);
        p.line(17, 1 + y, 22, 10 + y, w, c);
        p.line(22, 10 + y, 22, 19 + y, w, c);
        p.line(-23, -4 + y, -8, -19 + y, w, c);
        p.line(-23, -4 + y, -8, 11 + y, w, c);
    }
    p.line(-17, -12, -10, -19, 3, BUTTER);
}

fn transfer(p: &mut Brush, import: bool) {
    let (s, edge, face, light) = if import {
        (1, FOREST, 0x46c577, MINT)
    } else {
        (-1, NAVY, BLUE, SKY)
    };
    for (w, c) in [(13, INK), (6, OAK)] {
        p.line(-23, 23, 23, 23, w, c);
        for side in SIDES {
            p.line(23 * side, 13, 23 * side, 23, w, c);
        }
    }
    for (w, c) in [(14, edge), (7, face)] {
        p.line(0, -7 - 17 * s, 0, -7 + 17 * s, w, c);
        for side in SIDES {
            p.line(15 * side, -7 + 2 * s, 0, -7 + 17 * s, w, c);
        }
    }
    p.line(-1, -5, -1, -19, 3, light);
}
