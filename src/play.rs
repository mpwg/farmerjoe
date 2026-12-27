use crate::{
    bazaar::Transfer,
    camera::Camera,
    farm::{Action, Plot},
    game::*,
    hud::{self, Canvas, Cmd, Overlay, Panel},
    icons::Icon,
    level::scene,
    market::{Event, Goods, Station, lanes},
    platform,
};
use Icon::*;
use chrono::{Datelike, Local};
use glam::Vec2;
use std::path::PathBuf;
pub struct Play {
    pub game: Game,
    pub cam: Camera,
    pub store: Store,
    pub motion: Motion,
    pub t: f32,
    pub stick: Vec2,
    pub panel: Panel,
    pub origin: Option<Vec2>,
    pub tracking: bool,
    pub effects: Vec<Transfer>,
    customer: Option<usize>,
    dirty: bool,
    next_sound: f32,
    pub hud: Canvas,
    sound: bool,
    message: Option<(Icon, f32)>,
    farms: Vec<(u32, Game)>,
    page: usize,
    preview: Option<Game>,
    restore: bool,
    challenge: (u32, u32),
    pin: u32,
    last_save: f32,
}
impl Play {
    pub fn new(dir: PathBuf) -> anyhow::Result<Self> {
        crate::level::init()?;
        crate::bazaar::init()?;
        crate::world::init()?;
        crate::hud::init()?;
        crate::models::init()?;
        let (store, game) = Store::open(dir)?;
        let mut p = Self {
            game,
            cam: Camera::default(),
            store,
            motion: Motion {
                yaw: scene().heading,
                ..Motion::default()
            },
            t: 0.,
            stick: Vec2::ZERO,
            panel: Panel::World,
            origin: None,
            tracking: true,
            effects: Vec::new(),
            customer: None,
            dirty: false,
            next_sound: 0.,
            hud: Canvas::default(),
            sound: true,
            message: None,
            farms: vec![],
            page: 0,
            preview: None,
            restore: false,
            challenge: (1, 1),
            pin: 0,
            last_save: 0.,
        };
        p.load_date();
        p.follow();
        Ok(p)
    }
    fn load_date(&mut self) {
        self.game
            .farm
            .calendar(Local::now().num_days_from_ce() as i64)
    }
    pub fn save(&mut self) -> bool {
        if let Err(e) = self.store.save(&self.game) {
            eprintln!("Speichern fehlgeschlagen: {e}");
            self.message = Some((Cross, 1.3));
            return false;
        }
        self.dirty = false;
        self.last_save = self.t;
        true
    }
    fn voice(&self, text: &str) {
        if self.sound && !cfg!(test) {
            platform::speak(text)
        }
    }
    fn chime(&self, e: i32) {
        if self.sound && !cfg!(test) {
            platform::play(e)
        }
    }
    fn feedback(&mut self, ic: Icon) {
        self.message = Some((ic, 1.25));
        self.chime(if ic == Cross { 3 } else { 1 })
    }
    pub fn paint(&mut self) {
        hud::paint(
            &mut self.hud,
            Overlay {
                cam: self.cam,
                game: &self.game,
                panel: self.panel,
                t: self.t,
                sound: self.sound,
                message: self.message,
                stick: self.stick,
                origin: self.origin,
                pin: self.pin,
                challenge: self.challenge,
                farms: &self.farms,
                index: self.page,
                slot: self.store.slot,
                preview: self.preview.as_ref(),
                restore: self.restore,
            },
        );
    }
    pub fn interrupt(&mut self) {
        self.stick = Vec2::ZERO;
        self.origin = None;
        if matches!(self.panel, Panel::Gate | Panel::Parent | Panel::Preview) {
            self.menu(Panel::Slots)
        }
        self.save();
    }
    fn menu(&mut self, p: Panel) {
        self.panel = p;
        self.message = None;
        self.motion.stop();
        self.stick = Vec2::ZERO;
        self.origin = None;
        match p {
            Panel::Slots => {
                self.preview = None;
                self.save();
                self.farms = self
                    .store
                    .list()
                    .into_iter()
                    .filter_map(|i| self.store.load(i).ok().map(|g| (i, g)))
                    .collect();
                self.page = self.store.slot as usize / 3;
            }
            Panel::Gate => {
                let v = Local::now().timestamp_subsec_millis();
                self.pin = 0;
                self.challenge = (13 + v % 28, 6 + v % 4)
            }
            Panel::Worker(3) => self.voice(if self.game.found {
                "Ich bin Lene. Wenn ich ein Bett habe, mahle ich deinen Weizen."
            } else {
                "Finde mich bei der blauen Blume am Wasserfall!"
            }),
            Panel::House => self.voice("Hier wohnen deine Helfer. Jeder braucht ein Bett."),
            Panel::Recipe(Action::Mill) => {
                self.voice("Aus zwei Bündeln Weizen wird ein Sack Mehl.")
            }
            Panel::Recipe(Action::Bake) => self.voice("Mit Mehl kannst du Brot backen."),
            Panel::Order => self.voice("Ich hätte gern ein Brot. Hilfst du mir?"),
            Panel::Book => self.voice(match self.game.next_find() {
                Some(Spot::Flower) => {
                    "Komm mit über die Brücke! Am Wasserfall wächst eine blaue Sternblume."
                }
                Some(Spot::Garden) if !self.game.planted => {
                    "Pflanze den Samen ins runde Beet auf dem Hof."
                }
                Some(Spot::Garden) if self.game.growth < 1. => {
                    "Bald blüht die Sternblume. Warte am Beet auf den Schmetterling."
                }
                Some(Spot::Garden) => "Ein Schmetterling! Besuche ihn am runden Beet.",
                Some(Spot::Fox) => "Der Fuchs wartet auf der anderen Seite der Brücke.",
                Some(Spot::Relic) => "Folge dem Fluss und finde den lila Kristall.",
                None if !self.game.festival => {
                    "Alle fünf gefunden! Tippe auf den grünen Haken und feiere das Hoffest."
                }
                _ => "Dein Entdeckerbuch ist voll. Auf der Karte kannst du die Orte wiedersehen.",
            }),
            _ => {}
        }
    }
    fn follow(&mut self) {
        self.tracking = true;
        self.cam.focus(self.game.joe.into(), 1.);
    }
    fn visit(&mut self, station: Station) {
        self.customer = None;
        self.game.market.begin_visit();
        self.motion.go(&self.game, None, station.target());
    }
    fn serve(&mut self, i: usize) {
        let Some((good, _)) = self.game.market.request(i) else {
            return;
        };
        if self.game.market.available(good, &self.game.farm) == 0 {
            use crate::farm::Crop;
            match good {
                Goods::Eggs => self.visit(Station::Coop),
                Goods::Tomato => self.visit(Station::Pad(0)),
                Goods::Grain => self.visit(Station::Pad(1)),
                Goods::Milk => self.command(Cmd::Go(Spot::Cow)),
                Goods::Bread => self.command(Cmd::Go(Spot::House(2))),
                Goods::Carrot | Goods::Cabbage => {
                    let crop = if good == Goods::Carrot {
                        Crop::Carrot
                    } else {
                        Crop::Cabbage
                    };
                    let plots = &self.game.farm.plots;
                    if let Some(idx) = plots
                        .iter()
                        .position(|p| *p == Plot::Ready(crop))
                        .or_else(|| {
                            plots
                                .iter()
                                .position(|p| matches!(p,Plot::Growing(kind,_) if *kind==crop))
                        })
                        .or_else(|| plots.iter().position(|p| *p == Plot::Empty))
                    {
                        self.command(Cmd::Go(Spot::Plot(idx)));
                    }
                }
            }
            self.feedback(hud::goods_icon(good));
            return;
        }
        let mut target = Station::Counter.target();
        target.x = lanes()[i];
        self.customer = Some(i);
        self.game.market.begin_visit();
        self.motion.go(&self.game, None, target);
    }
    fn trade(&mut self, dt: f32) {
        self.effects.retain_mut(|fx| {
            fx.age += dt;
            fx.age < crate::bazaar::duration()
        });
        let pos = self.game.joe.into();
        let carried = self.game.market.load.len();
        let event = self
            .game
            .market
            .step_for(dt, Some(pos), &mut self.game.farm, self.customer);
        if event == Event::None {
            return;
        }
        self.dirty = true;
        let level = self.game.market.load.len();
        if !self.motion.moving
            && let Some(place) = Station::at(pos)
        {
            let face = place.pos() - pos;
            self.motion.yaw = face.x.atan2(face.y);
        }
        let sound = match event {
            Event::Sold(..) => 2,
            Event::Built(_) => 1,
            Event::Collect(_) => 2,
            _ => 0,
        };
        if self.t >= self.next_sound || matches!(event, Event::Built(_)) {
            self.chime(sound);
            self.next_sound = self.t + 0.38;
        }
        if matches!(event, Event::Built(_)) {
            self.voice("Schau, hier wächst schon etwas!");
        }
        self.effects.push(Transfer {
            event,
            age: 0.,
            pos,
            yaw: self.motion.yaw,
            level,
            from_stock: matches!(event, Event::Sold(..)) && carried == level,
        });
    }
    pub fn tick(&mut self, dt: f32, dir: Vec2) {
        self.t += dt;
        if let Some((ic, r)) = self.message {
            self.message = (r > dt).then_some((ic, r - dt))
        }
        if self.panel != Panel::World {
            return;
        }
        let old_order = self.game.farm.orders_done;
        let old_bloom = self.game.growth;
        let near = self.game.waterfall;
        self.game.tick(dt);
        if self.game.farm.orders_done != old_order {
            self.feedback(Coin);
            self.save();
        }
        if self.game.growth >= 1. && old_bloom < 1. {
            self.feedback(Butterfly)
        }
        let input = (dir + self.stick).clamp_length_max(1.);
        if input != Vec2::ZERO {
            self.customer = None;
        }
        let travel = Camera::direction(input).normalize_or_zero() * input.length();
        let s = self.motion.step(&mut self.game, travel, dt);
        if self.motion.moving {
            self.tracking = true;
        }
        if self.tracking {
            self.cam.focus(self.game.joe.into(), dt);
        }
        self.trade(dt);
        if let Some(s) = s {
            self.arrive(s);
            self.save();
        }
        if self.game.waterfall != near || self.t - self.last_save > if self.dirty { 1. } else { 6. }
        {
            self.load_date();
            self.save();
        }
    }
    fn arrive(&mut self, s: Spot) {
        use Spot as S;
        if self.game.discover(s) {
            let ic = match s {
                S::Flower => {
                    self.voice("Eine Sternblume! Pflanze die Samen im runden Beet zu Hause.");
                    Flower
                }
                S::Garden if self.game.butterfly => Butterfly,
                S::Garden => Seed,
                S::Fox => Fox,
                S::Relic => Crystal,
                _ => Star,
            };
            self.feedback(ic);
            if self.game.next_find().is_none() && !self.game.festival {
                self.menu(Panel::Book);
            }
            return;
        }
        match s {
            S::Plot(i) => match self.game.farm.plots[i] {
                Plot::Empty => self.menu(Panel::Sow(i)),
                Plot::Ready(c) => self.do_work(Action::Plot(i, c)),
                Plot::Growing(_, _) => self.menu(Panel::Clock),
            },
            S::House(0) => self.menu(Panel::House),
            S::House(1) => self.menu(Panel::Recipe(Action::Mill)),
            S::House(2) => self.menu(Panel::Recipe(Action::Bake)),
            S::House(3) => self.menu(Panel::Market),
            S::House(_) => self.menu(Panel::Bag),
            S::Cow => self.do_work(Action::Milk),
            S::Hen => (),
            S::Garden if !self.game.found => {
                self.voice("Finde die blaue Sternblume am Wasserfall.");
                self.feedback(Flower)
            }
            S::Garden if !self.game.butterfly => self.feedback(Sun),
            S::Flower if !self.game.farm.staff[3] => self.menu(Panel::Worker(3)),
            _ => self.menu(Panel::Book),
        }
    }
    fn do_work(&mut self, a: Action) {
        let f = &self.game.farm;
        let result = match a {
            Action::Plot(i, _) => {
                if let Plot::Ready(c) = f.plots[i] {
                    hud::crop(c)
                } else {
                    Seed
                }
            }
            Action::Hire(_) => Worker,
            Action::Room => Bed,
            Action::Milk => Milk,
            Action::Eggs => Egg,
            Action::Order if !f.order => Order,
            Action::Order | Action::Sell => Coin,
            Action::Skip => Sun,
            Action::Mill => Flour,
            Action::Bake => Bread,
        };
        if !self.game.action(a) {
            let need = match a {
                Action::Hire(_) if frooms(&self.game) == 0 => Bed,
                Action::Hire(_) | Action::Room => Coin,
                Action::Milk if self.game.farm.milk_left() > 0. => Sun,
                Action::Eggs if self.game.farm.egg_left() > 0. => Sun,
                Action::Order => Bread,
                Action::Mill => Wheat,
                Action::Bake => Flour,
                Action::Skip => Glass,
                _ => Cross,
            };
            self.feedback(need);
            return;
        }
        self.menu(if matches!(a, Action::Room | Action::Hire(_)) {
            Panel::House
        } else {
            Panel::World
        });
        self.feedback(result);
        self.save();
    }
    pub fn tap(&mut self, p: Vec2) {
        if let Some(cmd) = self.hud.hit(p) {
            self.command(cmd);
            return;
        }
        self.world_tap(self.cam, p)
    }
    pub fn world_tap(&mut self, cam: Camera, p: Vec2) {
        if self.panel != Panel::World {
            return;
        }
        if let Some(cmd) = crate::targeting::pick(&self.game, cam, p) {
            self.command(cmd);
            return;
        }
        self.customer = None;
        self.motion.go(&self.game, None, cam.ground(p));
        if self.motion.path.is_empty() {
            self.chime(3)
        }
    }
    fn enter_farm(&mut self, g: Game) {
        self.customer = None;
        self.effects.clear();
        self.game = g;
        self.menu(Panel::World);
        self.cam.center = Vec2::ZERO;
        self.follow();
        self.load_date();
        self.save();
        self.preview = None;
        self.feedback(Check)
    }
    pub fn command(&mut self, c: Cmd) {
        use Cmd::{
            Audio, Backup, Cancel, Choose, Do, Fast, Go, Look, Page, ParentCode, Retry, Save,
        };
        match c {
            Cmd::Menu(p) => {
                if p == Panel::Parent && self.panel != Panel::Preview {
                    return;
                }
                self.chime(0);
                self.menu(p)
            }
            Cmd::Visit(station) => self.visit(station),
            Cmd::Customer(i) => self.serve(i),
            Cmd::Celebrate if self.panel == Panel::Book && self.game.celebrate() => {
                self.menu(Panel::World);
                self.tracking = false;
                self.cam.center = Station::Counter.pos();
                self.cam.constrain();
                self.feedback(Balloons);
                self.save();
            }
            Do(a) => self.do_work(a),
            Go(spot) => {
                self.customer = None;
                self.menu(Panel::World);
                self.motion.go(&self.game, Some(spot), spot.pos())
            }
            Look(spot) => {
                self.menu(Panel::World);
                self.tracking = false;
                self.cam.center = spot.pos();
                self.cam.constrain()
            }
            Fast(away) => {
                self.customer = None;
                self.menu(Panel::World);
                if away && !self.game.waterfall {
                    self.motion.go(&self.game, Some(Spot::Flower), flower());
                    return;
                }
                self.game.joe = if away {
                    scene().waterfall_arrival.into()
                } else {
                    Game::default().joe
                };
                self.effects.clear();
                self.follow();
                self.save();
                self.chime(2)
            }
            Audio => {
                self.sound = !self.sound;
                self.chime(0)
            }
            Cancel => self.menu(Panel::World),
            Retry => {}
            Choose(i) if self.panel == Panel::Slots => {
                if let Ok(g) = self.store.select(i) {
                    self.enter_farm(g)
                } else {
                    self.feedback(Cross)
                }
            }
            Page(d) => self.page = self.page.saturating_add_signed(d as isize),
            ParentCode(n) if self.panel == Panel::Gate => {
                if n == 11 {
                    if self.pin == self.challenge.0 * self.challenge.1 {
                        self.pin = 0;
                        self.menu(Panel::Parent)
                    } else {
                        self.pin = 0;
                        self.feedback(Cross)
                    }
                } else if n == 10 {
                    self.pin /= 10
                } else if self.pin < 100 {
                    self.pin = self.pin * 10 + n
                }
            }
            Cmd::Export if self.panel == Panel::Parent => {
                if let Ok(data) = serde_json::to_string(&self.game) {
                    platform::export(&data);
                    self.chime(0)
                }
            }
            Cmd::Import if self.panel == Panel::Parent => {
                platform::import();
                if let Some(g) = platform::poll().and_then(|s| Game::decode(&s).ok()) {
                    self.preview = Some(g);
                    self.restore = false;
                    self.menu(Panel::Preview);
                } else {
                    self.feedback(Cross)
                }
            }
            Backup if self.panel == Panel::Parent => {
                if let Ok(g) = self.store.previous() {
                    self.preview = Some(g);
                    self.restore = true;
                    self.menu(Panel::Preview)
                } else {
                    self.feedback(Cross)
                }
            }
            Save(replace) if self.panel == Panel::Preview => {
                if let Some(g) = &self.preview {
                    match self.store.import(g, replace) {
                        Ok(g) => self.enter_farm(g),
                        Err(_) => self.feedback(Cross),
                    }
                }
            }
            _ => {}
        }
    }
}
fn frooms(g: &Game) -> u32 {
    g.farm.rooms - g.farm.staff.iter().filter(|v| **v).count() as u32
}
