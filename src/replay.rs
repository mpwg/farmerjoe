//! A deterministic sequence of world taps for regression tests and captures.
//! Never opened for a normal farm.
use crate::{assets, level, market::Station, play::Play};
use anyhow::{Result, ensure};
use glam::Vec2;
use serde::Deserialize;
#[derive(Deserialize)]
pub struct Sequence {
    version: u32,
    scene: String,
    rate: u32,
    warmup: u32,
    visits: Vec<(f32, Station)>,
    finish: f32,
    #[serde(skip)]
    intervals: Vec<f32>,
}
impl Sequence {
    pub fn load() -> Result<Self> {
        let s: Self = assets::load("sale.json")?;
        ensure!(
            s.version == 1
                && level::scene().id == s.scene
                && (10..=240).contains(&s.rate)
                && s.finish > 0.
                && s.finish <= 120.,
            "sale.json: scene / rate"
        );
        for (t, place) in &s.visits {
            ensure!(
                *t >= 0.
                    && *t < s.finish
                    && !matches!(place,Station::Pad(i) if *i>=level::market().pads.len()),
                "sale.json: {place:?} at {t}"
            );
        }
        Ok(s)
    }
    pub fn frames(&self) -> u32 {
        (self.finish * self.rate as f32).round() as u32
    }
    pub fn advance(&mut self, play: &mut Play, frame: u32, seconds: f32) {
        if frame > self.warmup {
            self.intervals.push(seconds * 1000.)
        }
        let rate = self.rate as f32;
        for &(t, place) in &self.visits {
            if (t * rate).round() as u32 == frame {
                let m = level::market();
                let h = match place {
                    Station::Coop => m.coop.face[0],
                    Station::Till | Station::Counter => m.counter.height,
                    Station::Pad(_) => 0.,
                };
                play.paint();
                play.tap(play.cam.project(place.pos(), h));
            }
        }
        play.tick(rate.recip(), Vec2::ZERO);
    }
    pub fn report(&mut self, play: &Play) {
        let g = &play.game;
        eprintln!(
            "Replay: sold {}, wallet {}, till {}, load {}, paid {:?}",
            g.market.sold,
            g.farm.coins,
            g.market.due,
            g.market.load.len(),
            g.market.paid
        );
        self.intervals.sort_unstable_by(f32::total_cmp);
        let n = self.intervals.len();
        if n > 0 {
            eprintln!(
                "App redraw intervals ({} samples): mean {:.2} ms, p95 {:.2} ms",
                n,
                self.intervals.iter().sum::<f32>() / n as f32,
                self.intervals[(n * 95).div_ceil(100) - 1]
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::Store,
        hud::Panel,
        market::{Goods, PRICES},
        world,
    };
    #[test]
    fn sell_and_build_with_world_taps_preserves_stock_on_resume() {
        for (rate, [w, h]) in [30, 45, 60].into_iter().zip(assets::controls().screens) {
            let mut s = Sequence::load().unwrap();
            s.rate = rate;
            let root =
                std::env::temp_dir().join(format!("joe-sequence-{}-{rate}", std::process::id()));
            let mut p = Play::new(root.clone()).unwrap();
            p.cam.resize(w, h);
            for frame in 0..s.frames() {
                s.advance(&mut p, frame, 0.);
                assert_eq!(p.panel, Panel::World, "frame {frame}");
                if frame % rate == 0 {
                    let before = serde_json::to_string(&p.game).unwrap();
                    p.paint();
                    let mut mesh = crate::geo::Scene::default();
                    world::compose(&mut mesh, &p.game, &p.motion, p.t, &p.effects);
                    assert_eq!(serde_json::to_string(&p.game).unwrap(), before);
                }
            }
            assert_eq!(p.game.market.sold, 10, "{rate} Hz, {:?}", p.game.joe);
            assert!(p.game.market.open(0));
            assert_eq!(p.game.farm.coins, 40 - PRICES[0]);
            assert!(p.game.market.load.contains(&Goods::Tomato));
            p.interrupt();
            let (_, resumed) = Store::open(root.clone()).unwrap();
            assert_eq!(resumed.market.load, p.game.market.load);
            assert_eq!(resumed.market.paid, p.game.market.paid);
            std::fs::remove_dir_all(root).unwrap()
        }
    }
}
