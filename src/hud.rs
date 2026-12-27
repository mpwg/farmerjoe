use crate::{
    camera::Camera,
    farm::{Action, Crop, ROOM_COST},
    game::*,
    geo::rgb,
    icons::{Icon, icon},
    render::Ink,
};
use Icon::*;
use glam::{Vec2, vec2};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Panel {
    #[default]
    World,
    Book,
    Map,
    Bag,
    House,
    Market,
    Order,
    Worker(usize),
    Sow(usize),
    Recipe(Action),
    Clock,
    Slots,
    Gate,
    Parent,
    Preview,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    Menu(Panel),
    Do(Action),
    Go(Spot),
    Fast(bool),
    Audio,
    Cancel,
    ParentCode(u32),
    Page(i32),
    Choose(u32),
    Backup,
    Import,
    Export,
    Save(bool),
    Retry,
    Look(Spot),
}
pub struct Canvas {
    pub strokes: Vec<Ink>,
    pub buttons: Vec<(Vec2, Vec2, Cmd)>,
    pub size: Vec2,
}
const CREAM: u32 = 0xfff0c7;
const DARK: u32 = 0x5c3326;
const PAPER: u32 = 0xfff8dc;
const SUN: u32 = 0xffcc56;
const MINT: u32 = 0xaff084;
const WARM: u32 = 0xffb378;
fn rgba(col: u32, a: f32) -> [f32; 4] {
    let [r, g, b] = rgb(col);
    [r, g, b, a]
}
impl Default for Canvas {
    fn default() -> Self {
        Self {
            strokes: vec![],
            buttons: vec![],
            size: vec2(1440., 900.),
        }
    }
}
impl Canvas {
    pub fn hit(&self, p: Vec2) -> Option<Cmd> {
        self.buttons
            .iter()
            .rev()
            .find(|(pos, r, _)| ((p - *pos).abs().cmple(*r)).all())
            .map(|b| b.2)
    }
    fn button(&mut self, x: f32, y: f32, w: f32, h: f32, cmd: Cmd) {
        self.buttons.push((vec2(x, y), vec2(w, h) * 0.5, cmd))
    }
    fn vert(&mut self, p: Vec2, u: Vec2, data: [f32; 4], c: [f32; 4]) {
        let a = p / self.size * vec2(2., -2.) + vec2(-1., 1.);
        self.strokes.push(Ink {
            a: [a.x, a.y, u.x, u.y],
            b: data,
            c,
        })
    }
    fn begin(&mut self, size: Vec2) {
        self.strokes.clear();
        self.buttons.clear();
        self.size = size;
        for q in [Vec2::ZERO, vec2(2., 0.), vec2(0., 2.)] {
            self.vert(q * size, q, [0., 0., -2., 0.], [1.; 4]);
        }
    }
    fn shape(&mut self, pos: Vec2, half: Vec2, r: f32, x: Vec2, c: [f32; 4]) {
        for a in [
            [-1., -1.],
            [1., -1.],
            [1., 1.],
            [-1., -1.],
            [1., 1.],
            [-1., 1.],
        ] {
            let uv = Vec2::from(a) * (half + 1.);
            self.vert(
                pos + uv.x * x + uv.y * x.perp(),
                uv,
                [half.x, half.y, r.min(half.min_element()), 0.],
                c,
            );
        }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, col: u32) {
        self.shape(vec2(x, y), vec2(w, h) * 0.5, r, Vec2::X, rgba(col, 1.))
    }
    pub fn dot(&mut self, x: f32, y: f32, r: f32, col: u32) {
        self.rect(x, y, r * 2., r * 2., r, col)
    }
    pub fn line(&mut self, x: f32, y: f32, b: f32, d: f32, w: f32, col: u32) {
        let dir = vec2(b - x, d - y);
        self.shape(
            vec2(x, y) + dir * 0.5,
            vec2(dir.length() + w, w) * 0.5,
            w * 0.5,
            dir.normalize_or(Vec2::X),
            rgba(col, 1.),
        );
    }
    pub fn poly(&mut self, pts: &[[f32; 2]], col: u32) {
        for i in 2..pts.len() {
            for j in [0, i - 1, i] {
                self.vert(pts[j].into(), Vec2::ZERO, [0., 0., -1., 0.], rgba(col, 1.))
            }
        }
    }
    fn number(&mut self, x: f32, y: f32, n: u32, h: f32, col: u32) {
        const GLYPHS: [&[u8]; 10] = [
            &[0, 2, 8, 6, 0],
            &[3, 1, 7],
            &[0, 2, 5, 3, 6, 8],
            &[0, 2, 5, 4, 5, 8, 6],
            &[0, 3, 5, 2, 8],
            &[2, 0, 3, 5, 8, 6],
            &[2, 0, 6, 8, 5, 3],
            &[0, 2, 7],
            &[0, 2, 8, 6, 0, 3, 5],
            &[6, 8, 2, 0, 3, 5],
        ];
        let t = n.to_string();
        for (i, b) in t.bytes().enumerate() {
            let xx = x + (i as f32 - (t.len() - 1) as f32 * 0.5) * h * 0.81;
            let points = GLYPHS[(b - 48) as usize];
            for v in points.windows(2) {
                let p = |k: u8| {
                    vec2(
                        xx + (f32::from(k % 3) - 1.) * h * 0.249,
                        y + (f32::from(k / 3) - 1.) * 0.446 * h,
                    )
                };
                let a = p(v[0]);
                let b = p(v[1]);
                self.line(a.x, a.y, b.x, b.y, h * 0.172, col)
            }
        }
    }
    fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32) {
        self.shape(
            vec2(x, y + 7.),
            vec2(w + 6., h + 4.) * 0.5,
            r,
            Vec2::X,
            rgba(0x432431, 0.22),
        );
        self.rect(x, y + 3., w + 3., h + 5., r + 2., DARK);
        self.rect(x, y, w, h, r, 0xf5b35b);
        self.rect(x, y - 2.5, w - 2., h - 5., r, 0xfffcde);
        self.rect(x, y - 1., w - 8., h - 9., r - 3., c);
    }
    fn round(&mut self, x: f32, y: f32, size: f32, i: Icon, c: u32, cmd: Cmd) {
        self.plate(x, y, size, size, size * 0.5, c);
        icon(self, i, x, y - 2., size * 0.747);
        self.button(x, y, size + 6., size + 6., cmd)
    }
    fn amount(&mut self, x: f32, y: f32, i: Icon, n: u32, cmd: Cmd) {
        let w = if n > 9999 { 200. } else { 136. };
        self.plate(x, y, w, 62., 31., CREAM);
        icon(self, i, x - w * 0.5 + 30., y - 2., 57.);
        self.number(x + 25., y - 2., n, if n > 9999 { 16. } else { 23. }, DARK);
        self.button(x, y, w, 74., cmd)
    }
    fn mark(&mut self, x: f32, y: f32, i: Icon, t: f32, cmd: Cmd) {
        let y = y + (t * 3.).sin() * 4.;
        self.poly(
            &[[x - 12., y + 17.], [x, y + 40.], [x + 12., y + 17.]],
            DARK,
        );
        self.dot(x, y, 30., DARK);
        self.dot(x, y - 2., 27., PAPER);
        self.poly(
            &[[x - 11., y + 17.], [x, y + 34.], [x + 11., y + 17.]],
            PAPER,
        );
        icon(self, i, x, y - 2., 44.);
        self.button(x, y, 66., 76., cmd)
    }
}
pub struct Overlay<'a> {
    pub cam: Camera,
    pub game: &'a Game,
    pub panel: Panel,
    pub t: f32,
    pub sound: bool,
    pub message: Option<(Icon, f32)>,
    pub stick: Vec2,
    pub pin: u32,
    pub challenge: (u32, u32),
    pub farms: &'a [(u32, Game)],
    pub index: usize,
    pub slot: u32,
    pub preview: Option<&'a Game>,
    pub restore: bool,
}
pub fn crop(c: Crop) -> Icon {
    match c {
        Crop::Wheat => Wheat,
        Crop::Carrot => Carrot,
        Crop::Cabbage => Cabbage,
    }
}
pub fn stick(s: Vec2) -> Vec2 {
    vec2(112., s.y - 115.)
}
pub fn paint(c: &mut Canvas, o: Overlay<'_>) {
    let g = o.game;
    let f = &g.farm;
    let s = o.cam.screen;
    let (w, h) = (s.x, s.y);
    let (x, y) = (w * 0.5, h * 0.5);
    c.begin(s);
    use Cmd::{Do, Menu};
    if o.panel == Panel::World {
        c.amount(99., 62., Sun, f.day, Menu(Panel::Clock));
        c.amount(
            if f.coins > 9999 { 284. } else { 252. },
            62.,
            Coin,
            f.coins,
            Menu(Panel::Bag),
        );
        c.amount(w - 108., 62., Glass, f.glasses.into(), Menu(Panel::Clock));
        c.round(
            w - 239.,
            62.,
            61.,
            if o.sound { Sound } else { Mute },
            CREAM,
            Cmd::Audio,
        );
        c.round(w - 324., 62., 61., Home, CREAM, Menu(Panel::Slots));
        let k = stick(s);
        c.shape(k, Vec2::splat(79.), 79., Vec2::X, rgba(0x413125, 0.25));
        c.shape(k, Vec2::splat(74.), 74., Vec2::X, rgba(0xfff4d0, 0.47));
        c.shape(k, Vec2::splat(68.), 68., Vec2::X, rgba(0x504033, 0.25));
        let k = k + o.stick * 44.;
        c.plate(k.x, k.y, 79., 79., 39., CREAM);
        for (i, (ic, p)) in [
            (Map, Panel::Map),
            (Bag, Panel::Bag),
            (Worker, Panel::House),
            (Order, Panel::Order),
            (Book, Panel::Book),
        ]
        .iter()
        .enumerate()
        {
            let u = w - 80. - i as f32 * 108.;
            c.round(
                u,
                h - 82.,
                87.,
                *ic,
                if *ic == Book { SUN } else { CREAM },
                Menu(*p),
            );
            if (*ic == Book && g.book() > 0) || (*ic == Order && f.order) {
                c.dot(u + 31., h - 115., 16., 0xcf4625);
                c.number(
                    u + 31.,
                    h - 115.,
                    if *ic == Book { g.book() } else { 1 },
                    16.,
                    0xffffff,
                )
            }
        }
        let mut marker = |spot: Spot, height: f32, ic: Icon| {
            let p = o.cam.project(spot.pos(), height);
            if p.x > 34. && p.x < w - 36. && p.y > 118. && p.y < h - 158. {
                c.mark(p.x, p.y, ic, o.t, Cmd::Go(spot))
            }
        };
        if !g.found {
            marker(Spot::Flower, 2.77, Flower)
        } else if !g.planted {
            marker(Spot::Garden, 1.5, Seed)
        } else if !g.butterfly && g.growth >= 1. {
            marker(Spot::Garden, 3.35, Butterfly)
        }
        if !g.fox {
            marker(Spot::Fox, 1.87, Fox)
        }
        if g.found && !f.staff[3] {
            marker(Spot::House(0), 4.3, Bed)
        }
    } else {
        c.shape(s * 0.5, s * 0.52, 0., Vec2::X, rgba(0x142536, 0.51));
        let mh = if matches!(o.panel, Panel::Gate) {
            600.
        } else {
            438.
        };
        c.plate(x, y, 766., mh, 43., CREAM);
        let back = match o.panel {
            Panel::Worker(_) => Cmd::Menu(Panel::House),
            Panel::Preview => Cmd::Menu(Panel::Parent),
            Panel::Parent | Panel::Gate => Cmd::Menu(Panel::Slots),
            _ => Cmd::Cancel,
        };
        c.round(x + 351., y - mh * 0.5 + 28., 73., Cross, WARM, back);
        let badge = match o.panel {
            Panel::Book => Book,
            Panel::Map => Map,
            Panel::Bag => Bag,
            Panel::House => Home,
            Panel::Worker(_) => Worker,
            Panel::Clock => Glass,
            Panel::Sow(_) => Seed,
            Panel::Recipe(_) => Shovel,
            Panel::Market => Shop,
            Panel::Order => Order,
            Panel::Slots => Home,
            _ => Lock,
        };
        c.round(x, y - mh * 0.5, 99., badge, SUN, Cmd::Retry);
        match o.panel {
            Panel::Book => {
                c.rect(x, y + 25., 679., 288., 21., 0xe9a550);
                c.rect(x, y + 20., 670., 280., 20., PAPER);
                c.line(x, y - 119., x, y + 159., 6., 0xedcd99);
                for (i, (ic, done, where_to)) in [
                    (Flower, g.found, Spot::Flower),
                    (Butterfly, g.butterfly, Spot::Garden),
                    (Fox, g.fox, Spot::Fox),
                    (Waterfall, g.waterfall, Spot::Flower),
                    (Star, g.relic, Spot::Relic),
                ]
                .into_iter()
                .enumerate()
                {
                    let a = x + [-249., -102., -174., 100., 242.][i];
                    let b = y + [-38., -38., 92., -23., 46.][i];
                    c.round(
                        a,
                        b,
                        104.,
                        ic,
                        if done { MINT } else { 0xf6dfad },
                        Cmd::Look(where_to),
                    );
                    if done {
                        icon(c, Check, a + 34., b + 34., 47.)
                    } else {
                        c.shape(
                            vec2(a, b),
                            Vec2::splat(48.),
                            48.,
                            Vec2::X,
                            rgba(CREAM, 0.54),
                        )
                    }
                }
            }
            Panel::Map => {
                c.rect(x, y + 22., 687., 296., 35., 0x9aca61);
                c.line(x + 77., y - 110., x + 121., y + 154., 60., 0x4abbd4);
                for i in 0..15 {
                    let u = i as f32 / 14.;
                    c.dot(
                        x - 220. + u * 440.,
                        y + 60. - u * 96. + (u * 7.).sin() * 41.,
                        7.,
                        PAPER,
                    )
                }
                c.round(x - 220., y + 46., 124., Home, SUN, Cmd::Fast(false));
                c.round(x + 213., y - 28., 120., Waterfall, CREAM, Cmd::Fast(true));
                if !g.waterfall {
                    icon(c, Lock, x + 254., y + 12., 51.)
                }
                let u = if g.joe[0] > 7. { x + 131. } else { x - 125. };
                icon(c, Worker, u, y + 4., 62.);
            }
            Panel::Bag => {
                for (i, (ic, n)) in [
                    (Wheat, f.wheat),
                    (Carrot, f.carrots),
                    (Cabbage, f.cabbage),
                    (Milk, f.milk),
                    (Egg, f.eggs),
                    (Flour, f.flour),
                    (Bread, f.bread),
                    (Seed, u32::from(g.found && !g.planted)),
                ]
                .into_iter()
                .enumerate()
                {
                    let a = x - 249. + 166. * (i % 4) as f32;
                    let b = y - 74. + 158. * (i / 4) as f32;
                    icon(c, ic, a, b, 91.);
                    c.number(a, b + 59., n, 22., DARK)
                }
            }
            Panel::House => {
                c.amount(x - 228., y - 100., Coin, f.coins, Menu(Panel::Bag));
                icon(c, Bed, x - 73., y - 100., 73.);
                c.number(
                    x - 3.,
                    y - 100.,
                    f.rooms - f.staff.iter().filter(|v| **v).count() as u32,
                    26.,
                    DARK,
                );
                c.round(
                    x + 214.,
                    y - 103.,
                    75.,
                    Plus,
                    MINT,
                    Menu(Panel::Recipe(Action::Room)),
                );
                icon(c, Bed, x + 293., y - 103., 75.);
                for (i, ic) in [Seed, Basket, Milk, Mill, Bread, Shop, Star]
                    .into_iter()
                    .enumerate()
                {
                    let u = x - 285. + i as f32 * 95.;
                    c.round(
                        u,
                        y + 30.,
                        79.,
                        ic,
                        if f.staff[i] { MINT } else { PAPER },
                        Menu(Panel::Worker(i)),
                    );
                    if f.staff[i] {
                        icon(c, Check, u, y + 111., 49.)
                    } else if i == 3 && !g.found {
                        icon(c, Flower, u, y + 111., 50.)
                    } else {
                        icon(c, Coin, u - 16., y + 112., 34.);
                        c.number(u + 18., y + 112., f.cost(i), 20., DARK)
                    }
                }
            }
            Panel::Worker(i) => {
                let job = [Seed, Basket, Milk, Mill, Bread, Shop, Star][i];
                icon(c, Worker, x - 210., y - 20., 139.);
                icon(c, job, x - 157., y + 22., 72.);
                icon(c, Bed, x + 5., y - 33., 97.);
                icon(c, Coin, x + 146., y - 36., 79.);
                c.number(x + 221., y - 36., f.cost(i), 30., DARK);
                if i == 3 && !g.found {
                    c.round(x, y + 105., 103., Flower, SUN, Cmd::Look(Spot::Flower))
                } else if f.staff[i] {
                    icon(c, Check, x, y + 100., 95.)
                } else {
                    c.round(x, y + 105., 103., Check, MINT, Do(Action::Hire(i)))
                }
            }
            Panel::Sow(i) => {
                for (j, kind) in [Crop::Wheat, Crop::Carrot, Crop::Cabbage]
                    .into_iter()
                    .enumerate()
                {
                    c.round(
                        x - 206. + 206. * j as f32,
                        y + 21.,
                        147.,
                        crop(kind),
                        PAPER,
                        Do(Action::Plot(i, kind)),
                    )
                }
            }
            Panel::Recipe(a) => {
                let (ic, n, out, have) = match a {
                    Action::Mill => (Wheat, 2, Flour, f.wheat),
                    Action::Bake => (Flour, 1, Bread, f.flour),
                    _ => (Coin, ROOM_COST, Bed, f.coins),
                };
                icon(c, ic, x - 181., y - 38., 105.);
                c.number(
                    x - 181.,
                    y + 38.,
                    n,
                    31.,
                    if have >= n { DARK } else { 0xc04327 },
                );
                icon(c, Arrow, x, y - 33., 88.);
                icon(c, out, x + 183., y - 38., 118.);
                c.round(
                    x,
                    y + 113.,
                    100.,
                    Check,
                    if have >= n { MINT } else { WARM },
                    Do(a),
                );
            }
            Panel::Market => {
                icon(c, Basket, x - 194., y - 49., 119.);
                icon(c, Arrow, x - 37., y - 48., 86.);
                c.amount(x + 154., y - 44., Coin, f.sale_value(), Do(Action::Sell));
                c.round(x - 109., y + 109., 105., Check, MINT, Do(Action::Sell));
                c.round(x + 111., y + 109., 105., Order, PAPER, Menu(Panel::Order))
            }
            Panel::Order => {
                icon(c, Bread, x - 215., y - 33., 117.);
                icon(c, Arrow, x - 71., y - 30., 89.);
                c.amount(
                    x + 78.,
                    y - 31.,
                    Coin,
                    if f.glasses == 5 { 18 } else { 12 },
                    Cmd::Retry,
                );
                if f.glasses < 5 {
                    icon(c, Glass, x + 213., y - 34., 76.)
                }
                c.round(
                    x,
                    y + 104.,
                    106.,
                    if f.order { Basket } else { Check },
                    MINT,
                    Do(Action::Order),
                );
                if f.order {
                    icon(c, Check, x - 157., y - 1., 43.)
                }
            }
            Panel::Clock => {
                for i in 0..5 {
                    let u = x - 209. + i as f32 * 104.;
                    c.dot(u, y - 54., 44., 0xeecf8c);
                    if i < f.glasses {
                        icon(c, Glass, u, y - 54., 78.)
                    }
                }
                c.amount(x - 215., y + 89., Sun, f.day, Cmd::Retry);
                icon(c, Arrow, x - 80., y + 88., 60.);
                let mut next = f.clone();
                next.act(Action::Skip);
                c.amount(x + 54., y + 89., Sun, next.day, Cmd::Retry);
                c.round(x + 238., y + 87., 102., Check, MINT, Do(Action::Skip))
            }
            Panel::Slots => {
                let start = o.index * 3;
                for (i, (slot, save)) in o.farms.iter().skip(start).take(3).enumerate() {
                    let u = x + (i as f32 - 1.) * 202.;
                    c.round(
                        u,
                        y - 31.,
                        125.,
                        animal(*slot),
                        if *slot == o.slot { MINT } else { PAPER },
                        Cmd::Choose(*slot),
                    );
                    icon(c, Sun, u - 19., y + 66., 42.);
                    c.number(u + 23., y + 66., save.farm.day, 19., DARK);
                }
                if o.index > 0 {
                    c.round(x - 298., y + 136., 71., Back, PAPER, Cmd::Page(-1))
                }
                if start + 3 < o.farms.len() {
                    c.round(x + 296., y + 136., 71., Arrow, PAPER, Cmd::Page(1))
                }
                c.round(x, y + 141., 74., Lock, CREAM, Menu(Panel::Gate))
            }
            Panel::Gate => {
                let (a, b) = o.challenge;
                c.number(x - 215., y - 173., a, 42., DARK);
                c.line(x - 157., y - 186., x - 133., y - 161., 7., DARK);
                c.line(x - 133., y - 186., x - 157., y - 161., 7., DARK);
                c.number(x - 78., y - 173., b, 42., DARK);
                for v in [-7., 7.] {
                    c.line(x - 18., y - 173. + v, x + 17., y - 173. + v, 7., DARK)
                }
                c.rect(x + 135., y - 173., 176., 76., 15., PAPER);
                c.number(x + 135., y - 173., o.pin, 36., DARK);
                for n in 0..10 {
                    let u = x - 211. + (n % 5) as f32 * 105.;
                    let b = y - 38. + (n / 5) as f32 * 101.;
                    c.plate(u, b, 85., 81., 20., PAPER);
                    c.number(u, b, n, 31., DARK);
                    c.button(u, b, 91., 91., Cmd::ParentCode(n))
                }
                c.round(x - 78., y + 192., 83., Back, WARM, Cmd::ParentCode(10));
                c.round(x + 78., y + 192., 83., Check, MINT, Cmd::ParentCode(11))
            }
            Panel::Parent => {
                for (i, (ic, cmd)) in [
                    (Export, Cmd::Export),
                    (Import, Cmd::Import),
                    (Back, Cmd::Backup),
                ]
                .into_iter()
                .enumerate()
                {
                    c.round(x - 211. + i as f32 * 211., y + 6., 134., ic, PAPER, cmd)
                }
                icon(c, animal(o.slot), x - 71., y + 141., 70.);
                c.number(x, y + 143., f.day, 27., DARK);
            }
            Panel::Preview => {
                if let Some(g2) = o.preview {
                    for (n, item) in [g, g2].iter().enumerate() {
                        let u = x - 186. + 372. * n as f32;
                        icon(
                            c,
                            if n == 0 { animal(o.slot) } else { Import },
                            u - 98.,
                            y - 56.,
                            74.,
                        );
                        icon(c, Sun, u - 18., y - 61., 47.);
                        c.number(u + 44., y - 61., item.farm.day, 23., DARK);
                        icon(c, Coin, u - 20., y + 3., 45.);
                        c.number(u + 43., y + 2., item.farm.coins, 20., DARK);
                        icon(c, Book, u - 100., y + 15., 40.);
                        c.number(u - 63., y + 13., item.book(), 18., DARK);
                    }
                    icon(c, Arrow, x, y - 42., 59.);
                    if !o.restore {
                        c.round(x - 143., y + 122., 98., Plus, MINT, Cmd::Save(false))
                    }
                    c.round(
                        x + 143.,
                        y + 122.,
                        97.,
                        if o.restore { Back } else { Import },
                        WARM,
                        Cmd::Save(true),
                    )
                }
            }
            Panel::World => {}
        }
    }
    if let Some((ic, remaining)) = o.message {
        let v = if o.panel == Panel::World {
            y - 113. - (1.3 - remaining) * 23.
        } else {
            y - 16.
        };
        c.plate(x, v, 119., 119., 59., if ic == Cross { WARM } else { MINT });
        icon(c, ic, x, v, 88.);
    }
}
fn animal(slot: u32) -> Icon {
    [Fox, Hen, Cow, Butterfly, Flower, Star][(slot % 6) as usize]
}
