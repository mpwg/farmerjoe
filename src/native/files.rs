// SPDX-License-Identifier: AGPL-3.0-or-later
use anyhow::{Context, Result, ensure};
use std::path::{Component, Path, PathBuf};

#[cfg(target_os = "android")]
use winit::platform::android::activity::AndroidApp;

pub struct Files {
    #[cfg(target_os = "macos")]
    pub(super) assets: PathBuf,
    #[cfg(target_os = "android")]
    pub(super) app: AndroidApp,
    pub(super) save: PathBuf,
}

impl Files {
    #[cfg(target_os = "macos")]
    pub fn desktop() -> Result<Self> {
        let exe = std::env::current_exe()?;
        let dir = exe.parent().context("Programmverzeichnis fehlt")?;
        let assets = if dir.ends_with("Contents/MacOS") {
            dir.join("../Resources/assets")
        } else {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
        };
        let save = match std::env::var_os("FARMERJOE_SAVE") {
            Some(path) => PathBuf::from(path),
            None => std::env::home_dir()
                .context("Benutzerverzeichnis fehlt")?
                .join("Library/Application Support/Farmer Joe/hof-v1.json"),
        };
        Ok(Self::local(assets, save))
    }

    #[cfg(target_os = "macos")]
    pub fn local(assets: PathBuf, save: PathBuf) -> Self {
        Self { assets, save }
    }

    #[cfg(target_os = "android")]
    pub(super) fn android(app: AndroidApp) -> Result<Self> {
        let save = app
            .internal_data_path()
            .context("Android-App-Verzeichnis fehlt")?
            .join("Farmer Joe/hof-v1.json");
        Ok(Self { app, save })
    }

    pub fn read(&self, relative: &str) -> Result<Vec<u8>> {
        ensure!(
            !relative.is_empty()
                && Path::new(relative)
                    .components()
                    .all(|part| matches!(part, Component::Normal(_))),
            "Kein relativer Paketpfad: {relative:?}"
        );
        #[cfg(target_os = "macos")]
        {
            let path = self.assets.join(relative);
            std::fs::read(&path).with_context(|| format!("{} lesen", path.display()))
        }
        #[cfg(target_os = "android")]
        {
            use std::{ffi::CString, io::Read};
            let name = CString::new(relative)?;
            let mut asset = self
                .app
                .asset_manager()
                .open(&name)
                .with_context(|| format!("assets/{relative} fehlt im APK"))?;
            let mut data = Vec::with_capacity(asset.length());
            asset
                .read_to_end(&mut data)
                .with_context(|| format!("assets/{relative} im APK lesen"))?;
            Ok(data)
        }
    }

    pub fn save_path(&self) -> Result<PathBuf> {
        let dir = self
            .save
            .parent()
            .context("Spielstand benötigt einen Dateinamen")?;
        std::fs::create_dir_all(dir).with_context(|| format!("{} erstellen", dir.display()))?;
        Ok(self.save.clone())
    }
}
