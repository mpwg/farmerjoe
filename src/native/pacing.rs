// SPDX-License-Identifier: AGPL-3.0-or-later
use std::time::{Duration, Instant};

/// Monotone Zeitbasis für die Simulation, unabhängig von der Zieldauer eines Bilds.
#[derive(Default)]
pub(super) struct Clock {
    period: Duration,
    last: Option<Instant>,
    deadline: Option<Instant>,
    sample: Vec<Duration>,
    presentation: Option<Instant>,
    warmup: u32,
}

impl Clock {
    pub fn reset(&mut self) {
        *self = Self {
            period: self.period,
            ..Default::default()
        };
    }

    pub fn set_rate(&mut self, fps: u32) {
        self.period = Duration::from_secs_f64(1.0 / f64::from(fps));
        self.reset();
        eprintln!("Farmer Joe · Bildlimit {fps} FPS");
    }

    pub fn next(&self) -> Instant {
        self.deadline.unwrap_or_else(Instant::now)
    }

    pub fn tick(&mut self) -> f32 {
        self.tick_at(Instant::now())
    }

    fn tick_at(&mut self, now: Instant) -> f32 {
        let last = self.last.replace(now).unwrap_or(now);
        // Ein zusätzliches Neuzeichnen beim Fensterziehen darf den nächsten Termin
        // höchstens um eine Bilddauer verschieben.
        let deadline = self.deadline.unwrap_or(now).min(now) + self.period;
        self.deadline = Some(if deadline <= now {
            now + self.period
        } else {
            deadline
        });
        (now - last).as_secs_f32().min(0.1)
    }

    pub fn back_off(&mut self) {
        self.deadline = Some(Instant::now() + Duration::from_millis(100));
    }

    pub fn presented(&mut self) {
        let now = Instant::now();
        let Some(last) = self.presentation.replace(now) else {
            return;
        };
        if self.warmup < 60 {
            self.warmup += 1;
            return;
        }
        self.sample.push(now - last);
        if self.sample.len() == 360 {
            let total: Duration = self.sample.iter().sum();
            let slowest = self
                .sample
                .windows(45)
                .map(|w| w.iter().sum::<Duration>())
                .max()
                .unwrap_or(total);
            self.sample.sort_unstable();
            let p95 = self.sample[self.sample.len() * 95 / 100 - 1];
            eprintln!(
                "Farmer Joe · 360 App-Übergaben · {:.1} FPS · P95 {:.2} ms · langsamste 45 Bilder {:.1} FPS",
                self.sample.len() as f64 / total.as_secs_f64(),
                p95.as_secs_f64() * 1000.0,
                45.0 / slowest.as_secs_f64()
            );
            self.sample.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_and_forced_redraws_do_not_accumulate_time() {
        let mut clock = Clock::default();
        clock.set_rate(60);
        let now = Instant::now();
        for _ in 0..10 {
            assert_eq!(clock.tick_at(now), 0.);
            assert_eq!(clock.next(), now + clock.period);
        }
        assert_eq!(clock.tick_at(now + Duration::from_secs(2)), 0.1);
        clock.reset();
        assert_eq!(clock.tick_at(now + Duration::from_secs(10)), 0.);
    }
}
