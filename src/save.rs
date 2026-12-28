// SPDX-License-Identifier: AGPL-3.0-or-later
//! A save and its offline payment share one atomic commit.
use std::{
    fs::{self, File},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::game::{Farm, Field, Game, MAX_OFFLINE};

const VERSION: u32 = 4;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Save {
    version: u32,
    saved_at_ms: u64,
    pub game: Game,
    pub zoom: f32,
    pub control: u8,
    #[serde(skip)]
    path: PathBuf,
}

impl Save {
    pub fn open(path: PathBuf, farm: &Farm) -> Result<Self> {
        let mut save: Self = match fs::read(&path) {
            Ok(data) => serde_json::from_slice(&data)
                .with_context(|| format!("Spielstand {} lesen", path.display()))?,
            Err(err) if err.kind() == ErrorKind::NotFound => {
                return Ok(Self {
                    version: VERSION,
                    saved_at_ms: now_ms()?,
                    game: Game::new(farm),
                    zoom: 1.0,
                    control: 2,
                    path,
                });
            }
            Err(err) => return Err(err).with_context(|| format!("{} öffnen", path.display())),
        };
        save.path = path;
        if save.version == 1 {
            save.game.migrate_worker_loads();
            save.version = 2;
        }
        if save.version == 2 {
            // Growth takes three times as long. Keep each field's progress.
            for field in save.game.plots.iter_mut().flat_map(|plot| &mut plot.fields) {
                if let Field::Growing(remaining) = field {
                    *remaining *= 3.0;
                }
            }
            save.version = 3;
        }
        if save.version == 3 {
            ensure!(
                save.control <= 2,
                "{}: Ungültiger Steuerungsmodus",
                save.path.display()
            );
            // Older versions ignored this setting and always used the joystick.
            save.control = 2;
            save.version = VERSION;
        }
        save.check_settings()?;
        save.game
            .validate(farm)
            .with_context(|| format!("Ungültiger Spielstand {}", save.path.display()))?;
        Ok(save)
    }

    fn check_settings(&self) -> Result<()> {
        ensure!(
            self.version == VERSION,
            "{}: Unbekannte Version {}",
            self.path.display(),
            self.version
        );
        ensure!(
            self.zoom.is_finite() && self.zoom > 0.0 && matches!(self.control, 0 | 2),
            "{}: Ungültiger Zoom oder Steuerungsmodus",
            self.path.display()
        );
        Ok(())
    }

    pub fn resume(&mut self, farm: &Farm) -> Result<(u64, u64)> {
        self.checkpoint(now_ms()?, Some(farm))
    }

    pub fn store(&mut self) -> Result<()> {
        self.checkpoint(now_ms()?, None)?;
        Ok(())
    }

    fn checkpoint(&mut self, now: u64, resume: Option<&Farm>) -> Result<(u64, u64)> {
        self.check_settings()?;
        let mut next = self.clone();
        let payment = if let Some(farm) = resume {
            let elapsed = (now.saturating_sub(self.saved_at_ms) / 1000).min(MAX_OFFLINE);
            (elapsed, next.game.offline(farm, elapsed))
        } else {
            (0, 0)
        };
        // Consume even the time above the cap. A clock rollback cannot reopen paid time.
        next.saved_at_ms = now.max(self.saved_at_ms);
        replace(&self.path, &serde_json::to_vec(&next)?)
            .with_context(|| format!("Spielstand {} sichern", self.path.display()))?;
        *self = next;
        Ok(payment)
    }
}

fn now_ms() -> Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_millis()
        .try_into()?)
}

fn replace(path: &Path, data: &[u8]) -> Result<()> {
    let dir = path
        .parent()
        .context("Spielstand benötigt einen Dateinamen")?;
    fs::create_dir_all(dir)?;
    // A file on the same filesystem can be renamed over the previous save atomically.
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let serial = NEXT.fetch_add(1, Ordering::Relaxed);
    let tmp = dir.join(format!(
        ".farmerjoe-{}-{stamp}-{serial}.tmp",
        std::process::id()
    ));
    let mut file = File::create_new(&tmp)?;
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    Ok(result?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{LITRES, Load, WATER};
    use serde_json::json;

    struct Directory(PathBuf);

    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn setup(name: &str) -> (Directory, Farm, Save) {
        let path = std::env::temp_dir().join(format!("farmerjoe-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let dir = Directory(path);
        let farm = Farm::parse(include_bytes!("../assets/farm.json")).unwrap();
        let save = Save::open(dir.0.join("hof.json"), &farm).unwrap();
        (dir, farm, save)
    }

    #[test]
    fn simultaneous_saves_to_distinct_files_keep_their_own_balances() {
        let (dir, farm, original) = setup("simultaneous");
        let gate = std::sync::Barrier::new(8);
        std::thread::scope(|s| {
            for slot in 0..8 {
                let mut save = original.clone();
                save.path = dir.0.join(format!("farm-{slot}.json"));
                let (gate, farm) = (&gate, &farm);
                s.spawn(move || {
                    gate.wait();
                    for turn in 1..=12 {
                        save.game.money = slot * 100 + turn;
                        save.store().unwrap();
                        let restored = Save::open(save.path.clone(), farm).unwrap();
                        assert_eq!(restored.game.money, slot * 100 + turn);
                    }
                });
            }
        });
    }

    #[test]
    fn opening_does_not_pay_and_immediate_restart_cannot_pay_again() {
        let (_dir, farm, mut save) = setup("restart");
        assert_eq!((save.zoom, save.control), (1.0, 2));
        let p = save.game.current(&farm);
        save.game.plots[p].stock = 1;
        save.control = 2;
        save.zoom = 1.5;
        save.store().unwrap();
        let mut loaded = Save::open(save.path.clone(), &farm).unwrap();
        assert_eq!(loaded.game, save.game);
        assert_eq!((loaded.zoom, loaded.control), (save.zoom, save.control));
        let later = save.saved_at_ms + (MAX_OFFLINE + 60) * 1000;
        assert_eq!(
            loaded.checkpoint(later, Some(&farm)).unwrap(),
            (MAX_OFFLINE, farm.plots[p].value)
        );
        let mut restart = Save::open(save.path, &farm).unwrap();
        assert_eq!(restart.game, loaded.game);
        assert_eq!(restart.checkpoint(later, Some(&farm)).unwrap(), (0, 0));
        assert_eq!(restart.resume(&farm).unwrap(), (0, 0));
        assert_eq!(restart.game, loaded.game);
    }

    #[test]
    fn old_control_settings_default_to_joystick_then_new_choice_persists() {
        let (_dir, farm, save) = setup("old-control");
        for prior in 0..=2 {
            let mut record = serde_json::to_value(&save).unwrap();
            record["version"] = json!(3);
            record["control"] = json!(prior);
            fs::write(&save.path, serde_json::to_vec(&record).unwrap()).unwrap();
            let mut loaded = Save::open(save.path.clone(), &farm).unwrap();
            assert_eq!(loaded.control, 2);
            loaded.control = 0;
            loaded.store().unwrap();
            assert_eq!(Save::open(save.path.clone(), &farm).unwrap().control, 0);
        }
    }

    #[test]
    fn old_workers_keep_their_jobs_and_harvest_when_the_save_is_upgraded() {
        let (_dir, farm, mut save) = setup("old-staff");
        let p = save.game.current(&farm);
        let lot = &farm.plots[p];
        save.game.plots[p].sold = lot.unlock[3];
        save.game.money = lot.wages.iter().sum();
        for job in 1..=3 {
            assert!(save.game.hire(&farm, p, job));
        }
        let mut record = serde_json::to_value(&save).unwrap();
        record["version"] = json!(1);
        record["game"]["plots"][p]["fields"][8] = json!(Field::Growing(16.0));
        record["game"]["plots"][p]["fields"][9] = json!(Field::Growing(8.0));
        let workers = record["game"]["plots"][p]["workers"]
            .as_array_mut()
            .unwrap();
        for (job, load) in [
            (1, Load::Seeds(p, 3)),
            (2, Load::Water(WATER)),
            (3, Load::Harvest(p, 3)),
        ] {
            let worker = workers[job].as_object_mut().unwrap();
            worker.remove("level");
            worker.insert("load".to_owned(), json!(load));
        }
        fs::write(&save.path, serde_json::to_vec(&record).unwrap()).unwrap();

        let mut loaded = Save::open(save.path.clone(), &farm).unwrap();
        let plot = &loaded.game.plots[p];
        assert_eq!(plot.fields, save.game.plots[p].fields);
        assert_eq!(plot.stock, 2);
        for (job, load) in [
            (1, Load::Seeds(p, 1)),
            (2, Load::Water(LITRES)),
            (3, Load::Harvest(p, 1)),
        ] {
            let worker = plot.workers[job].unwrap();
            assert_eq!(worker.level, 0);
            assert_eq!(worker.load, load);
        }
        loaded.game.money = farm.worker_levels[1].price;
        assert!(loaded.game.upgrade_worker(&farm, p, 3));
        loaded.store().unwrap();
        let restored = Save::open(save.path, &farm).unwrap();
        assert_eq!(restored.version, VERSION);
        assert_eq!(restored.game, loaded.game);
    }

    #[test]
    fn existing_crops_keep_their_relative_progress_through_reload() {
        let (_dir, farm, mut save) = setup("old-growth");
        let p = save.game.current(&farm);
        save.version = 2;
        save.game.plots[p].fields[8] = Field::Growing(12.0);
        save.game.plots[p].fields[9] = Field::Growing(1.0);
        fs::write(&save.path, serde_json::to_vec(&save).unwrap()).unwrap();

        let mut loaded = Save::open(save.path.clone(), &farm).unwrap();
        let fields = &loaded.game.plots[p].fields;
        assert_eq!(fields[..8], save.game.plots[p].fields[..8]);
        assert_eq!(fields[8..], [Field::Growing(36.0), Field::Growing(3.0)]);
        loaded.store().unwrap();
        let restored = Save::open(save.path, &farm).unwrap();
        assert_eq!(restored.game, loaded.game);
    }

    #[test]
    fn a_clock_rollback_survives_autosave_and_restart() {
        let (_dir, farm, mut save) = setup("clock");
        let later = save.saved_at_ms + 60_000;
        save.checkpoint(later, None).unwrap();
        assert_eq!(
            save.checkpoint(later - 30_000, Some(&farm)).unwrap(),
            (0, 0)
        );
        save.checkpoint(later - 20_000, None).unwrap();
        let mut restart = Save::open(save.path, &farm).unwrap();
        assert_eq!(restart.saved_at_ms, later);
        assert_eq!(
            restart.checkpoint(later + 3500, Some(&farm)).unwrap(),
            (3, 0)
        );
    }

    #[test]
    fn damaged_or_unrecognized_files_remain_untouched() {
        let (_dir, farm, save) = setup("invalid");
        let mut broken = vec![b"{".to_vec()];
        for (field, value) in [
            ("version", json!(VERSION + 1)),
            ("control", json!(3)),
            ("control", json!(1)),
            ("zoom", json!(0)),
        ] {
            let mut record = serde_json::to_value(&save).unwrap();
            record[field] = value;
            broken.push(serde_json::to_vec(&record).unwrap());
        }
        let mut record = serde_json::to_value(&save).unwrap();
        record["game"]["plots"] = json!([]);
        broken.push(serde_json::to_vec(&record).unwrap());
        for data in broken {
            fs::write(&save.path, &data).unwrap();
            assert!(Save::open(save.path.clone(), &farm).is_err());
            assert_eq!(fs::read(&save.path).unwrap(), data);
        }
    }

    #[test]
    fn failed_commit_leaves_payment_pending_and_cleans_up_temporary_file() {
        let (dir, farm, mut save) = setup("retry");
        let p = save.game.current(&farm);
        save.game.plots[p].stock = 1;
        let before = save.clone();
        let now = save.saved_at_ms + 5_000;
        fs::create_dir(&save.path).unwrap();
        assert!(save.checkpoint(now, Some(&farm)).is_err());
        assert_eq!(save.saved_at_ms, before.saved_at_ms);
        assert_eq!(save.game, before.game);
        fs::remove_dir(&save.path).unwrap();
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 0);
        assert_eq!(
            save.checkpoint(now, Some(&farm)).unwrap(),
            (5, farm.plots[p].value)
        );
    }
}
