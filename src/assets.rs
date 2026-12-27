//! Shared resource namespace. macOS reads the signed bundle or an explicitly
//! selected content directory. Android reads the same paths from the APK.
use anyhow::{Context, Result, ensure};
use serde::de::DeserializeOwned;
use std::path::{Component, Path};

#[cfg(target_os = "macos")]
fn read(path: &str) -> Result<Vec<u8>> {
    let root = if let Some(source) = std::env::var_os("JOE_ASSETS") {
        std::path::PathBuf::from(source)
    } else {
        let exe = std::env::current_exe()?;
        let dir = exe.parent().context("Programmordner fehlt")?;
        if dir.ends_with("Contents/MacOS") {
            dir.parent().unwrap().join("Resources/assets")
        } else {
            std::env::current_dir()?.join("assets")
        }
    };
    let file = root.join(path);
    std::fs::read(&file).with_context(|| file.display().to_string())
}
#[cfg(target_os = "android")]
fn read(path: &str) -> Result<Vec<u8>> {
    crate::platform::asset(path)
}
pub fn load<T: DeserializeOwned>(path: &str) -> Result<T> {
    ensure!(
        !path.is_empty()
            && Path::new(path)
                .components()
                .all(|c| matches!(c, Component::Normal(_))),
        "Ungültiger Ressourcenpfad {path}"
    );
    let bytes = read(path).with_context(|| format!("Spieldatei {path}"))?;
    let value: serde_json::Value =
        serde_json::from_slice(&bytes).with_context(|| format!("Spieldatei {path}"))?;
    finite(&value).with_context(|| format!("Spieldatei {path}"))?;
    serde_json::from_value(value).with_context(|| format!("Spieldatei {path}"))
}

#[cfg(test)]
#[derive(serde::Deserialize)]
pub struct Controls {
    pub screens: [[u32; 2]; 3],
    pub zoom_anchor: glam::Vec2,
    pub swipe: glam::Vec2,
    pub pinch: [f32; 2],
    pub pan: f32,
    pub cancel: glam::Vec2,
    pub button: glam::Vec2,
    pub button_size: f32,
}
#[cfg(test)]
pub fn controls() -> Controls {
    load("controls.json").unwrap()
}

// JSON allows numbers that are finite doubles but overflow GPU and world floats.
fn finite(v: &serde_json::Value) -> Result<()> {
    use serde_json::Value;
    match v {
        Value::Array(values) => {
            for (index, item) in values.iter().enumerate() {
                finite(item).with_context(|| format!("[{index}]"))?
            }
        }
        Value::Object(entries) => {
            for (name, item) in entries {
                finite(item).with_context(|| name.clone())?
            }
        }
        Value::Number(n) => ensure!(
            n.as_f64().is_some_and(|x| (x as f32).is_finite()),
            "Zahl außerhalb des f32-Bereichs"
        ),
        _ => {}
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    #[test]
    fn report_bad_coordinates() {
        let value = serde_json::json!({"farm":{"x":f64::MAX}});
        let error = format!("{:#}", super::finite(&value).unwrap_err());
        assert!(error.contains("farm") && error.contains("x"));
    }
    #[test]
    fn require_relative_asset_paths() {
        for file in ["../secret", "/tmp/resource", ""] {
            let error = super::load::<serde_json::Value>(file).unwrap_err();
            assert!(error.to_string().contains("Ressourcenpfad"))
        }
    }
}
