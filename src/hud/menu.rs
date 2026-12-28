// SPDX-License-Identifier: AGPL-3.0-or-later
use super::layout::*;
use super::{Action, Page, Target};
use crate::game::{Farm, Game, LITRES, MAX_OFFLINE};
use glam::Vec2;

enum Badge<'a> {
    Price(u64),
    Text(&'a str),
    Selected(&'a str),
}

struct Rows {
    first: Bounds,
    stride: f32,
}

impl Rows {
    fn at(&self, n: usize) -> Bounds {
        self.first.shift(Vec2::Y * self.stride * n as f32)
    }
}

fn money(amount: u64) -> String {
    if amount == 1 {
        "1 Münze".into()
    } else {
        format!("{amount} Münzen")
    }
}

impl Painter<'_> {
    pub fn menu(&mut self, page: Page, game: &Game, farm: &Farm, control: u8) {
        self.rect(self.screen, 0.0, [40, 35, 18, 138]);
        match page {
            Page::Play => unreachable!(),
            Page::Pause => {
                let rows = self.panel(
                    "hat",
                    "Pause",
                    concat!("Farmer Joe · Version ", env!("CARGO_PKG_VERSION")),
                    4,
                );
                self.button(rows.at(0), "Weiterspielen", FOREST, Target::Back);
                self.button(
                    rows.at(1),
                    "Steuerung",
                    BUTTER,
                    Target::Open(Page::Controls),
                );
                self.button(
                    rows.at(2),
                    "So geht’s",
                    BUTTER,
                    Target::Open(Page::Help { from_pause: true }),
                );
                self.button(
                    rows.at(3),
                    "Neues Spiel",
                    CREAM,
                    Target::Open(Page::Confirm),
                );
            }
            Page::Confirm => {
                let rows = self.panel(
                    "hat",
                    "Neu anfangen?",
                    "Dein bisheriger Hof geht dabei verloren.",
                    2,
                );
                self.button(
                    rows.at(0),
                    "Neues Spiel starten",
                    BRICK,
                    Target::Apply(Action::Restart),
                );
                self.button(rows.at(1), "Abbrechen", BUTTER, Target::Back);
            }
            Page::Controls => self.controls(control),
            Page::Help { .. } => self.help(),
            Page::Capacity => self.capacity(game, farm),
            Page::Staff(i) => self.staff(i, game, farm),
            Page::Land(i) => self.land(i, game, farm),
            Page::Welcome { seconds, earned } => {
                let work = seconds.min(MAX_OFFLINE);
                let elapsed = if work >= 3600 {
                    format!("{} Std. {} Min.", work / 3600, work / 60 % 60)
                } else if work >= 60 {
                    format!("{} Min.", work / 60)
                } else {
                    format!("{work} Sek.")
                };
                let rows = self.panel(
                    "hat",
                    "Willkommen zurück!",
                    &format!("Dein Hof lief {elapsed} weiter."),
                    2,
                );
                self.summary(
                    rows.at(0),
                    "coin",
                    &format!("+ {}", money(earned)),
                    "Schon gutgeschrieben",
                );
                self.button(rows.at(1), "Zum Hof", FOREST, Target::Back);
            }
        }
    }

    fn controls(&mut self, control: u8) {
        let rows = self.panel("gear", "Steuerung", "Wie möchtest du Joe bewegen?", 3);
        for (row, mode, title, detail) in [
            (
                0,
                2,
                "Joystick",
                "Berühre die Spielfläche und zieh in eine Richtung.",
            ),
            (1, 0, "Weg zeichnen", "Zeichne einen Weg und lass los."),
        ] {
            let badge = if mode == control {
                Badge::Selected("Aktiv")
            } else {
                Badge::Text("Wählen")
            };
            self.entry(
                rows.at(row),
                "",
                title,
                detail,
                badge,
                Target::Apply(Action::Control(mode)),
            );
        }
        #[cfg(target_os = "android")]
        self.summary(
            rows.at(2),
            "map",
            "Zoom",
            "Zieh zwei Finger auseinander oder zusammen.",
        );
        #[cfg(not(target_os = "android"))]
        self.summary(
            rows.at(2),
            "map",
            "WASD oder Pfeiltasten zum Laufen",
            "Zoom mit Mausrad oder +/− · F11 für Vollbild",
        );
    }

    fn help(&mut self) {
        let water = format!("Hol Wasser am Brunnen links. Jede Saat braucht {LITRES} l.");
        let tips = [
            (
                "basket",
                "Ernten",
                "Lauf mit freien Händen über reife Pflanzen.",
            ),
            (
                "stand",
                "Verkaufen",
                "Bring die Ernte zum Stand rechts oben.",
            ),
            (
                "seed",
                "Säen",
                "Hol Saatgut links oben und geh auf ein leeres Feld.",
            ),
            ("bucket", "Gießen", &water),
        ];
        let rows = self.panel(
            "hat",
            "So geht’s",
            "Joe arbeitet automatisch, wo er entlangläuft.",
            tips.len(),
        );
        for (n, (icon, title, detail)) in tips.into_iter().enumerate() {
            self.summary(rows.at(n), icon, title, detail);
        }
    }

    fn capacity(&mut self, game: &Game, farm: &Farm) {
        let rows = self.panel("bag", "Tragkraft", &money(game.money), 2);
        let capacity = game.capacity(farm);
        self.summary(
            rows.at(0),
            "basket",
            &format!("Platz für {capacity} Stück"),
            "Gilt für Ernte und Saatgut.",
        );
        if let Some(next) = farm.levels.get(game.level + 1) {
            let target = if game.money >= next.price {
                Target::Apply(Action::Upgrade)
            } else {
                Target::Block
            };
            let detail = if game.money < next.price {
                format!("Noch {} nötig", money(next.price - game.money))
            } else {
                "Jetzt verbessern".to_owned()
            };
            self.entry(
                rows.at(1),
                "bag",
                &format!("Auf {} Stück", next.capacity),
                &detail,
                Badge::Price(next.price),
                target,
            );
        } else {
            self.button(rows.at(1), "Höchste Stufe erreicht", FOREST, Target::Back);
        }
    }

    fn staff(&mut self, i: usize, game: &Game, farm: &Farm) {
        let lot = &farm.plots[i];
        let plot = &game.plots[i];
        let rows = self.panel(
            "worker",
            "Personal",
            &money(game.money),
            farm.jobs.len() + usize::from(plot.workers[0].is_some()),
        );
        let sold = format!("{} Stück verkauft", plot.sold);
        let next = (i + 1..game.plots.len())
            .chain(0..i)
            .find(|&j| game.plots[j].owned);
        if let Some(j) = next {
            self.entry(
                rows.at(0),
                &lot.id,
                &lot.name,
                &sold,
                Badge::Text("Wechseln"),
                Target::Open(Page::Staff(j)),
            );
        } else {
            self.summary(rows.at(0), &lot.id, &lot.name, &sold);
        }

        let icons = ["seed", "seed", "bucket", "basket"];
        for (row_index, (j, name)) in farm
            .jobs
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != 0 || plot.workers[0].is_some())
            .enumerate()
        {
            let row = rows.at(row_index + 1);
            if let Some(worker) = plot.workers[j] {
                let level = worker.level + 1;
                let (detail, badge, target) = match worker.next_level(farm) {
                    Some(next) if game.money >= next.price => (
                        format!("Stufe {level} · Tempo erhöhen"),
                        Badge::Price(next.price),
                        Target::Apply(Action::UpgradeWorker(i, j)),
                    ),
                    Some(next) => (
                        format!(
                            "Stufe {level} · Noch {} nötig",
                            money(next.price - game.money)
                        ),
                        Badge::Price(next.price),
                        Target::Block,
                    ),
                    None => (
                        format!("Stufe {level} · Höchstes Tempo"),
                        Badge::Selected("Im Team"),
                        Target::Block,
                    ),
                };
                self.entry(row, icons[j], name, &detail, badge, target);
                continue;
            }
            let price = lot.wages[j];
            let need = lot.unlock[j].saturating_sub(plot.sold);
            let (detail, target) = if need > 0 {
                let noun = if need == 1 { "Verkauf" } else { "Verkäufe" };
                (format!("Noch {need} {noun}"), Target::Block)
            } else if game.money < price {
                (
                    format!("Noch {} nötig", money(price - game.money)),
                    Target::Block,
                )
            } else {
                (
                    "Jetzt einstellen".to_owned(),
                    Target::Apply(Action::Hire(i, j)),
                )
            };
            self.entry(row, icons[j], name, &detail, Badge::Price(price), target);
        }
    }

    fn land(&mut self, start: usize, game: &Game, farm: &Farm) {
        let per_page = self.style.menu.plots_per_page;
        let count = farm.plots.len();
        let end = (start + per_page).min(count);
        let more = count > per_page;
        let rows = self.panel(
            "map",
            "Grundstücke",
            &money(game.money),
            end - start + usize::from(more),
        );
        let current = game.current(farm);
        for i in start..end {
            let lot = &farm.plots[i];
            let price = lot.price;
            let (detail, badge, target) = if game.plots[i].owned {
                let label = if i == current {
                    "Hier bist du"
                } else {
                    "Dein Land"
                };
                (
                    label.to_owned(),
                    Badge::Text("Personal"),
                    Target::Open(Page::Staff(i)),
                )
            } else if !game.adjacent(farm, i) {
                (
                    "Kaufe zuerst das Nachbarland.".to_owned(),
                    Badge::Price(price),
                    Target::Block,
                )
            } else if game.money < price {
                (
                    format!("Noch {} nötig", money(price - game.money)),
                    Badge::Price(price),
                    Target::Block,
                )
            } else {
                (
                    format!("Kaufen · {} pro Stück", money(lot.value)),
                    Badge::Price(price),
                    Target::Apply(Action::Buy(i)),
                )
            };
            self.entry(
                rows.at(i - start),
                &lot.id,
                &lot.name,
                &detail,
                badge,
                target,
            );
        }
        if more {
            self.button(
                rows.at(end - start),
                "Weitere Grundstücke",
                BUTTER,
                Target::Open(Page::Land(end % count)),
            );
        }
    }

    fn panel(&mut self, icon: &str, title: &str, detail: &str, rows: usize) -> Rows {
        let l = self.style;
        let m = &l.menu;
        let stride = m.row + l.gap;
        let size = Vec2::new(m.width, m.padding * 2.0 + m.header + rows as f32 * stride);
        let panel = Bounds::new((self.screen.size - size) * 0.5, size);
        self.card(panel, CREAM);
        let content = panel.inset(m.padding);
        let header = content.top(m.header);
        self.icon(icon, header.left(m.header));
        let heading = header
            .left(header.size.x - (m.header + l.gap) * 2.0)
            .shift(Vec2::X * (m.header + l.gap));
        self.text(
            heading.top(heading.size.y - l.body),
            title,
            l.title,
            COCOA,
            0.0,
        );
        self.text(heading.bottom(l.body), detail, l.small, BROWN, 0.0);
        let close = header.right(m.header);
        self.fill(close, SAND);
        self.center(close, "×", l.symbol, COCOA);
        self.hit(close, Target::Back);
        Rows {
            first: content.top(m.row).shift(Vec2::Y * (m.header + l.gap)),
            stride,
        }
    }

    fn button(&mut self, area: Bounds, text: &str, fill: Color, target: Target) {
        self.card(area, fill);
        let color = if fill == FOREST || fill == BRICK {
            CREAM
        } else {
            COCOA
        };
        self.center(area.inset(self.style.inset), text, self.style.body, color);
        self.hit(area, target);
    }

    fn summary(&mut self, row: Bounds, icon: &str, title: &str, detail: &str) {
        let l = self.style;
        let content = row.inset(l.inset);
        self.fill(row, SAND);
        self.icon(icon, content.left(content.size.y));
        self.lines(
            content.right(content.size.x - content.size.y - l.gap),
            title,
            detail,
            COCOA,
        );
    }

    fn entry(
        &mut self,
        row: Bounds,
        icon: &str,
        title: &str,
        detail: &str,
        badge: Badge<'_>,
        target: Target,
    ) {
        let l = self.style;
        let enabled = target != Target::Block;
        let selected = matches!(badge, Badge::Selected(_));
        let bg = if selected {
            FOREST
        } else if enabled {
            BUTTER
        } else {
            SAND
        };
        let ink = if selected {
            CREAM
        } else if enabled {
            COCOA
        } else {
            BROWN
        };
        if enabled {
            self.card(row, bg);
            self.hit(row, target);
        } else {
            self.fill(row, bg);
        }
        let mut content = row.inset(l.inset);
        if !icon.is_empty() {
            self.icon(icon, content.left(content.size.y));
            content = content.right(content.size.x - content.size.y - l.gap);
        }
        let tag = content.right(l.menu.badge);
        self.lines(
            content.left(content.size.x - l.menu.badge - l.gap),
            title,
            detail,
            ink,
        );
        self.fill(tag, CREAM);
        match badge {
            Badge::Text(text) | Badge::Selected(text) => {
                self.center(tag.inset(l.gap), text, l.small, FOREST)
            }
            Badge::Price(price) => {
                self.icon("coin", tag.left(tag.size.y).inset(l.gap * 0.5));
                self.center(
                    tag.right(tag.size.x - tag.size.y),
                    &price.to_string(),
                    l.body,
                    COCOA,
                );
            }
        }
    }
}
