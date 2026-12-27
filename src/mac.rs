use std::{path::PathBuf, process::Command, sync::Mutex};
static LOADED: Mutex<Option<String>> = Mutex::new(None);
fn path() -> PathBuf {
    std::env::var_os("JOE_TRANSFER")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap()).join("Downloads/FarmerJoes")
        })
}
fn fire(name: &'static str, args: Vec<String>) {
    if std::env::var_os("JOE_SILENT").is_some() {
        return;
    }
    std::thread::spawn(move || {
        let _ = Command::new(name).args(args).status();
    });
}
pub fn play(e: i32) {
    let sound = ["Pop", "Glass", "Tink", "Funk"][e as usize];
    fire(
        "/usr/bin/afplay",
        vec![
            "-v".into(),
            "0.35".into(),
            format!("/System/Library/Sounds/{sound}.aiff"),
        ],
    )
}
pub fn speak(text: &str) {
    fire(
        "/usr/bin/say",
        vec![
            "-v".into(),
            "Anna".into(),
            "-r".into(),
            "160".into(),
            text.into(),
        ],
    )
}
pub fn export(data: &str) {
    if let Err(e) = std::fs::create_dir_all(path())
        .and_then(|_| std::fs::write(path().join("Export.json"), data))
    {
        eprintln!("Export: {e}");
        return;
    }
    fire("/usr/bin/open", vec![path().to_string_lossy().to_string()])
}
pub fn import() {
    let _ = std::fs::create_dir_all(path());
    let file = path().join("Import.json");
    if let Ok(meta) = file.metadata()
        && meta.len() <= 1024 * 1024
    {
        *LOADED.lock().unwrap() = std::fs::read_to_string(file).ok()
    } else {
        fire("/usr/bin/open", vec![path().to_string_lossy().to_string()])
    }
}
pub fn poll() -> Option<String> {
    LOADED.lock().unwrap().take()
}
