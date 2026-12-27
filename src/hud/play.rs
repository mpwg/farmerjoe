// SPDX-License-Identifier: AGPL-3.0-or-later
use super::layout::*;
use super::{Action, Page, Target};
use crate::game::{Farm, Field, Game, LITRES, Load, WATER};
use glam::Vec2;

impl Painter<'_> {
    pub fn play(&mut self, game: &Game, farm: &Farm, control: u8, notice: Option<&str>) {
        let l = self.style;
        let p = &l.play;
        let safe = self.screen.inset(l.margin);
        let top = safe.top(p.top);
        let current = game.current(farm);
        let plot = &game.plots[current];
        let lot = &farm.plots[current];

        let wallet = top.left(p.wallet);
        self.card(wallet, CREAM);
        self.hit(wallet, Target::Block);
        self.icon("coin", wallet.left(p.top).inset((p.top - p.icon) * 0.5));
        let balance = wallet
            .right(p.wallet - p.top)
            .left(p.wallet - p.top - l.inset);
        self.center(balance, &game.money.to_string(), l.title, COCOA);

        let crop = top.left(p.plot).shift(Vec2::X * (p.wallet + l.gap));
        self.card(crop, CREAM);
        self.hit(crop, Target::Open(Page::Staff(current)));
        self.icon(&lot.id, crop.left(p.top).inset((p.top - p.icon) * 0.5));
        let info = crop.right(p.plot - p.top).left(p.plot - p.top - l.inset);
        let next = lot.unlock.iter().copied().find(|&n| n > plot.sold);
        let sold = match next {
            Some(n) => format!("{} / {n} verkauft", plot.sold),
            None => format!("{} verkauft", plot.sold),
        };
        let text = info
            .top(info.size.y - p.bar - l.gap)
            .shift(Vec2::Y * l.gap * 0.5);
        self.lines(text, &lot.name, &sold, COCOA);
        let bar = text.bottom(p.bar).shift(Vec2::Y * p.bar);
        self.fill(bar, SAND);
        let progress = next.map_or(1.0, |goal| plot.sold as f32 / goal as f32);
        if progress > 0.0 {
            self.fill(bar.left(bar.size.x * progress), FOREST);
        }

        let gear = top.right(p.top);
        self.card(gear, CREAM);
        self.icon("gear", gear.inset((p.top - p.icon) * 0.5));
        self.hit(gear, Target::Open(Page::Pause));
        let mut zoom = gear;
        for (symbol, factor) in [("+", p.zoom), ("−", p.zoom.recip())] {
            zoom = zoom.shift(Vec2::Y * (p.top + l.gap));
            self.card(zoom, CREAM);
            self.center(zoom, symbol, l.symbol, COCOA);
            self.hit(zoom, Target::Apply(Action::Zoom(factor)));
        }

        let actions = [
            ("worker", "Personal", Page::Staff(current)),
            ("map", "Land", Page::Land(0)),
            ("bag", "Tragkraft", Page::Capacity),
        ];
        let stride = p.shortcut.x + l.gap;
        let strip = safe
            .bottom(p.shortcut.y)
            .right(stride * actions.len() as f32 - l.gap);
        for (i, (icon, label, page)) in actions.into_iter().enumerate() {
            let area = strip
                .left(p.shortcut.x)
                .shift(Vec2::X * (i as f32 * stride));
            let ready = page == Page::Staff(current)
                && plot.workers.iter().enumerate().any(|(job, worker)| {
                    worker.is_none() && plot.sold >= lot.unlock[job] && game.money >= lot.wages[job]
                });
            self.card(area, if ready { BUTTER } else { CREAM });
            self.hit(area, Target::Open(page));
            let pad = (area.size.y - p.icon - l.small) * 0.5;
            self.icon(icon, area.inset(pad).top(p.icon));
            self.center(area.inset(pad).bottom(l.small), label, l.small, COCOA);
        }

        // On tall screens the instruction sits just above the three shortcuts.
        let left = if control == 2 { p.joystick } else { safe.pos.x };
        let mut hint = Bounds::new(Vec2::new(left, safe.bottom(p.hint.y).pos.y), p.hint);
        if left + p.hint.x + l.gap > strip.pos.x {
            hint.pos.y = strip.pos.y - p.hint.y - l.gap;
            hint.size.x = p.hint.x.min(safe.pos.x + safe.size.x - left);
            hint.pos.x = safe.pos.x + safe.size.x - hint.size.x;
        }
        let (icon, title, detail) = instruction(game, farm, current, control);
        self.card(hint, CREAM);
        self.hit(hint, Target::Open(Page::Help { from_pause: false }));
        let body = hint.inset(l.inset);
        self.icon(icon, body.left(p.icon));
        let label = body.right(body.size.x - p.icon - l.gap);
        self.lines(
            label,
            &title,
            notice.unwrap_or(&detail),
            if notice.is_some() { FOREST } else { COCOA },
        );
    }
}

fn instruction<'a>(
    game: &Game,
    farm: &'a Farm,
    current: usize,
    control: u8,
) -> (&'a str, String, String) {
    let capacity = game.capacity(farm);
    let fields = &game.plots[current].fields;
    let ripe = fields.contains(&Field::Ripe);
    match game.load {
        Load::Harvest(source, n) => {
            let lot = &farm.plots[source];
            let line = if source != current {
                format!("Zurück zum Stand für {}.", lot.name)
            } else if ripe && n < capacity {
                "Weiter ernten oder zum Stand rechts oben.".into()
            } else {
                "Bring die Ernte zum Stand rechts oben.".into()
            };
            (&lot.id, format!("{}   {n}/{capacity}", lot.name), line)
        }
        Load::Seeds(_, n) => (
            "seed",
            format!("Saatgut   {n}/{capacity}"),
            "Lauf über die gepflügten Felder.".into(),
        ),
        Load::Water(n) => (
            "bucket",
            format!("Wasser   {n}/{WATER} l"),
            format!("Gieß die Saat mit {LITRES} l pro Feld."),
        ),
        Load::Empty => {
            let (icon, line) = if ripe {
                (
                    "basket",
                    match control {
                        0 => "Zeichne den Weg zu reifen Pflanzen.",
                        1 => "Tippe eine reife Pflanze zum Ernten an.",
                        _ => "Lenke Joe zu den reifen Pflanzen.",
                    },
                )
            } else if fields.iter().any(|f| matches!(f, Field::Seeded(_))) {
                ("bucket", "Hol Wasser am Brunnen links.")
            } else if fields.contains(&Field::Plowed) {
                ("seed", "Hol Saatgut am Lager links oben.")
            } else if fields.contains(&Field::Empty) {
                ("hoe", "Lauf zum Pflügen über leere Felder.")
            } else {
                (
                    farm.plots[current].id.as_str(),
                    "Die Pflanzen wachsen. Bald ist Erntezeit!",
                )
            };
            (icon, format!("Hände frei   0/{capacity}"), line.into())
        }
    }
}
