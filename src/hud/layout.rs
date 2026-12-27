//! Typed layout data. Positions are relative to the containing widget or panel.
//! Grids, rows and anchored widgets compute a single centre for painting and picking.
use crate::{
    assets,
    icons::{Atlas, Color, Icon},
};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use serde::{Deserialize, de::DeserializeOwned};
use std::collections::BTreeMap;

pub struct Ui {
    pub atlas: Atlas,
    pub theme: Theme,
    pub world: World,
    pub panels: Panels,
}

impl Ui {
    pub fn load() -> Result<Self> {
        Ok(Self {
            atlas: Atlas::load()?,
            theme: read("ui/theme.json")?,
            world: read("ui/world.json")?,
            panels: read("ui/panels.json")?,
        })
    }
}

fn read<T: DeserializeOwned + Check>(file: &'static str) -> Result<T> {
    let model: T = assets::load(file)?;
    model.check().context(file)?;
    Ok(model)
}

trait Check {
    fn check(&self) -> Result<()>;
}

fn signed(n: &f32) -> Result<()> {
    ensure!(
        n.is_finite() && n.abs() <= u16::MAX as f32,
        "Ungültiges Maß {n}"
    );
    Ok(())
}

impl Check for f32 {
    fn check(&self) -> Result<()> {
        signed(self)?;
        ensure!(*self > 0., "Positives Maß erforderlich, erhalten {self}");
        Ok(())
    }
}

impl Check for Vec2 {
    fn check(&self) -> Result<()> {
        signed(&self.x)?;
        signed(&self.y)
    }
}

fn size(v: &Vec2) -> Result<()> {
    v.x.check()?;
    v.y.check()
}

fn step(v: &Vec2) -> Result<()> {
    v.check()?;
    ensure!(*v != Vec2::ZERO, "Abstand fehlt");
    Ok(())
}

fn padding(v: &Vec2) -> Result<()> {
    v.check()?;
    ensure!(v.min_element() >= 0., "Negativer Rand {v}");
    Ok(())
}

fn fraction(v: &f32) -> Result<()> {
    ensure!((0.0..=1.0).contains(v), "Wert außerhalb von 0 bis 1");
    Ok(())
}

fn columns(n: &usize) -> Result<()> {
    ensure!(*n > 0, "Spaltenzahl muss positiv sein");
    Ok(())
}

fn normal_digits(n: &u32) -> Result<()> {
    ensure!(
        (1..=u32::MAX.ilog10() + 1).contains(n),
        "Unzulässige Ziffernzahl"
    );
    Ok(())
}

fn characters(glyphs: &BTreeMap<u8, Vec<Vec2>>) -> Result<()> {
    ensure!(glyphs.len() == 10, "Zehn Ziffern erforderlich");
    for i in 0..10 {
        let path = glyphs
            .get(&i)
            .with_context(|| format!("Ziffer {i} fehlt"))?;
        ensure!(
            path.len() > 1
                && path
                    .iter()
                    .all(|p| p.is_finite() && p.abs().max_element() <= 1.),
            "Ziffer {i}"
        );
    }
    Ok(())
}

impl<T: Check> Check for Vec<T> {
    fn check(&self) -> Result<()> {
        ensure!(!self.is_empty(), "Leere Ebenenliste");
        for (index, item) in self.iter().enumerate() {
            item.check().with_context(|| format!("Ebene {index}"))?;
        }
        Ok(())
    }
}

// Colours and atlas names are already checked by their deserializers.
impl Check for Color {
    fn check(&self) -> Result<()> {
        Ok(())
    }
}
impl<const N: usize> Check for [Icon; N] {
    fn check(&self) -> Result<()> {
        Ok(())
    }
}

// Keep a field's constraints next to its type. A failed check reports its full
// path, including the parent layout, without allocating strings on success.
macro_rules! layout {
    ($($name:ident { $($key:ident: $ty:ty $(=> $check:ident)?),+ $(,)? })+) => {
        $(
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            pub struct $name { $(pub $key: $ty),+ }
            impl Check for $name {
                fn check(&self) -> Result<()> {
                    $(layout!(@check self.$key $(, $check)?).context(stringify!($key))?;)+
                    Ok(())
                }
            }
        )+
    };
    (@check $value:expr, $check:ident) => { $check(&$value) };
    (@check $value:expr) => { $value.check() };
}

fn version(n: &u32) -> Result<()> {
    ensure!(*n == 1, "Unbekannte HUD-Version {n}");
    Ok(())
}

fn hud_points(s: &str) -> Result<()> {
    ensure!(s == "hud_points", "HUD-Einheiten");
    Ok(())
}
fn metres(s: &str) -> Result<()> {
    ensure!(s == "metres", "Welteinheiten");
    Ok(())
}
fn seconds(s: &str) -> Result<()> {
    ensure!(s == "seconds", "Zeiteinheiten");
    Ok(())
}
fn em(s: &str) -> Result<()> {
    ensure!(s == "em", "Schrifteinheiten");
    Ok(())
}
fn center(s: &str) -> Result<()> {
    ensure!(s == "screen_center", "Bezugspunkt");
    Ok(())
}

layout! {
    Widget { at: Vec2, size: f32 }
    Row { first: Vec2, step: Vec2 => step, size: f32 }
    Grid { first: Vec2, spacing: Vec2 => size, columns: usize => columns }
    Touch { offset: Vec2, size: Vec2 => size }
    Disc { at: Vec2, radius: f32, color: Color, alpha: f32 => fraction }
    Theme {
        version: u32 => version, units: String => hud_points, colors: Palette, numbers: Numbers,
        plate: Plate, round: Round, amount: Amount, message: Message
    }
    Palette {
        cream: Color, ink: Color, paper: Color, sun: Color,
        mint: Color, warm: Color, white: Color, warning: Color
    }
    Numbers {
        units: String => em, advance: f32, stroke: f32,
        paths: BTreeMap<u8, Vec<Vec2>> => characters
    }
    Plate { layers: Vec<Layer>, face: Face }
    Layer { offset: Vec2, grow: Vec2, rounding: f32 => signed, color: Color, alpha: f32 => fraction }
    Face { offset: Vec2, grow: Vec2, rounding: f32 => signed }
    Round { icon_offset: Vec2, icon_ratio: f32, touch_growth: Vec2 => padding }
    Amount {
        height: f32, touch_growth: Vec2 => padding, normal: AmountStyle, wide: AmountStyle,
        normal_digits: u32 => normal_digits, icon_from_left: Widget, text_offset: Vec2
    }
    AmountStyle { width: f32, text_size: f32 }
    Message {
        size: Vec2 => size, radius: f32, icon_size: f32, world_offset: Vec2, menu_offset: Vec2,
        seconds: f32, velocity: Vec2
    }
}

layout! {
    World {
        version: u32 => version, units: String => hud_points, world_units: String => metres, time_units: String => seconds,
        counters: Counters, backpack: Widget, shortcuts: Shortcuts, stick: Stick, plots_metres: Plots,
        guide: GuideLayout, discovery: Discovery, harvest: Harvest, customers: Customers
    }
    Customers { offset: Vec2, inset: Vec2 => padding, size: f32, badge: Badge }
    Shortcuts {
        map: Widget, storage: Widget, market: Widget, journal: Widget, progress: Row,
        pip_radius: f32, next: Widget, clock: Vec2, corner: f32
    }
    Harvest { height_metres: f32, size: f32, inset: Vec2 => padding, max_width_metres: f32 }
    Counters { inset: Vec2 => padding, height: f32, background: Color, alpha: f32 => fraction, level: Level, wallet: Wallet }
    Level { star: Widget, text_y: f32, text_size: f32, progress: Progress }
    Progress {
        start: Vec2, end_padding: f32, min_width: f32, first_digit: f32, extra_digit: f32,
        height: f32, border: f32, outline: Color, track: Color, fill: Color
    }
    Wallet { coin: Widget, text_offset: Vec2, text_size: f32, digit_width: f32, min_text_width: f32, padding: f32 }
    Stick { travel: f32, base: Vec<Disc>, thumb: Vec<Disc> }
    Plots {
        height: f32, cull_margin: f32, products: [Icon; 2], crop: Widget, price: Widget,
        coin_y: f32 => signed, coin_per_digit: f32 => signed, coin_size: f32
    }
    GuideLayout {
        height_metres: Heights, side_margin: f32, min_y: f32, offset_y: f32 => signed,
        bounce: Bounce, touch: Touch
    }
    Heights { coop: f32, counter: f32, till: f32, pad: f32 }
    Bounce { amplitude: f32 => signed, radians_per_second: f32 }
    Discovery {
        flower_height_metres: f32, fox_height_metres: f32, relic_height_metres: f32, garden_height_metres: f32,
        countdown: Widget, min_inset: Vec2 => padding, max_inset: Vec2 => padding,
        bounce: Bounce, icon: Widget, touch: Touch
    }
}

layout! {
    Panels {
        version: u32 => version, units: String => hud_points, origin: String => center, frame: Frame,
        tools: Tools, book: BookLayout, map: MapLayout, bag: BagLayout, house: House, worker: WorkerLayout,
        sow: Row, recipe: Recipe, market: MarketLayout, order: OrderLayout, clock: Clock,
        slots: Slots, gate: Gate, parent: Parent, preview: Preview
    }
    Frame {
        background: Color, opacity: f32 => fraction, size: Vec2 => size,
        gate_height: f32, radius: f32, close_from_top: Widget, badge_size: f32
    }
    Tools { shortcuts: Row, badge: Badge, day: Vec2, glasses: Vec2, sound: Widget, slots: Widget }
    Badge { at: Vec2, radius: f32, color: Color, text_size: f32 }
    BookLayout {
        flower: Vec2, butterfly: Vec2, fox: Vec2, waterfall: Vec2, relic: Vec2,
        size: f32, complete: Widget, unknown: Color, prize: Widget, reward: Vec2, action: Vec2,
        action_size: Vec2 => size, radius: f32, lens: Widget, objective: Widget, collected: Widget
    }
    MapLayout {
        home: Widget, waterfall: Widget, lock: Widget, joe_home: Vec2, joe_away: Vec2,
        joe_size: f32, valley_start_x_metres: f32 => signed, flower: Widget, fox: Widget,
        relic: Widget, complete: Widget
    }
    BagLayout { items: Grid, size: f32, count: Widget }
    House {
        wallet: Vec2, bed: Widget, free: Widget, add: Widget, new_bed: Widget,
        jobs: [Icon; 7], workers: Row, hired: Widget, locked: Widget, coin: Widget, price: Widget
    }
    WorkerLayout {
        portrait: Widget, job: Widget, bed: Widget, coin: Widget, price: Widget, action: Widget, hired: Widget
    }
    Recipe { input: Widget, count: Widget, arrow: Widget, output: Widget, make: Widget }
    MarketLayout { goods: Widget, arrow: Widget, value: Vec2, sell: Widget, order: Widget }
    OrderLayout { bread: Widget, arrow: Widget, reward: Vec2, glass: Widget, action: Widget, confirmed: Widget }
    Clock { glasses: Row, slot_radius: f32, slot_color: Color, today: Vec2, arrow: Widget, tomorrow: Vec2, skip: Widget }
    Slots {
        farms: Row, animals: [Icon; 6], sun: Widget, day: Widget, previous: Widget, next: Widget, gate: Widget
    }
    Gate {
        left: Widget, right: Widget, answer: Widget, keys: Grid, key_size: Vec2 => size, key_radius: f32,
        digit_size: f32, touch_growth: Vec2 => padding, delete: Widget, submit: Widget
    }
    Parent { actions: Row, animal: Widget, day: Widget }
    Preview {
        farms: Row, animal_offset: Vec2, sun: Widget, day: Widget, coin: Widget, balance: Widget, book: Widget,
        discoveries: Widget, arrow: Widget, create: Widget, replace: Widget
    }
}

impl Grid {
    pub fn cell(&self, origin: Vec2, i: usize) -> Vec2 {
        origin
            + self.first
            + self.spacing * Vec2::new((i % self.columns) as f32, (i / self.columns) as f32)
    }
}

impl Row {
    pub fn item(&self, origin: Vec2, i: usize) -> Vec2 {
        origin + self.first + self.step * i as f32
    }
}

impl Bounce {
    pub fn offset(&self, seconds: f32) -> Vec2 {
        Vec2::Y * self.amplitude * (self.radians_per_second * seconds).sin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_touch_size_reports_object_path() {
        let mut world: World = read("ui/world.json").unwrap();
        world.guide.touch.size = -world.guide.touch.size;
        let error = format!("{:#}", world.check().unwrap_err());
        assert!(error.contains("guide: touch: size"), "{error}");
    }
}
