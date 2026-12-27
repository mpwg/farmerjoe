//! Manueller Austausch über ein vom Benutzer bereits für ADB freigegebenes Tablet.
use crate::invoke;
use std::{
    fs,
    io::{self, Error},
    path::Path,
    process::Command,
};

fn remote_folder(base: &str) -> io::Result<String> {
    let base = base.trim();
    // adb shell reicht Argumente an die Shell des Tablets weiter.
    if !base.starts_with('/')
        || base.contains("..")
        || !base
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"/._-".contains(&c))
    {
        return Err(Error::other("Externer Speicher nicht verfügbar."));
    }
    Ok(format!(
        "{base}/Android/data/at.mat.farmerjoe/files/Transfer"
    ))
}

fn validate(file: &Path) -> io::Result<()> {
    let metadata = file.metadata()?;
    if !metadata.is_file() || !(1..=1_048_576).contains(&metadata.len()) {
        return Err(Error::other(
            "Hofdatei fehlt, ist leer oder größer als 1 MiB.",
        ));
    }
    fs::read_to_string(file)?;
    Ok(())
}

pub(super) fn copy(action: &str, file: &Path) -> io::Result<()> {
    if action == "push" {
        validate(file)?;
    } else if file.try_exists()? || file.is_symlink() {
        return Err(Error::other(
            "Ziel existiert bereits. Bitte einen anderen Dateinamen wählen.",
        ));
    }
    let base = invoke(Command::new("adb").args(["shell", "printenv", "EXTERNAL_STORAGE"]))?;
    let dir = remote_folder(&base)?;
    invoke(Command::new("adb").args(["shell", "test", "-d", &dir])).map_err(|_| {
        Error::other(
            "Bitte Farmer Joe’s auf dem Tablet einmal öffnen und den Speicherzugriff prüfen.",
        )
    })?;
    if action == "pull" {
        let parent = file
            .parent()
            .ok_or_else(|| Error::other("Zielordner fehlt."))?;
        super::with_scratch(parent, |work| {
            let local = work.join("Export.json");
            invoke(
                Command::new("adb")
                    .arg("pull")
                    .arg(format!("{dir}/Export.json"))
                    .arg(&local),
            )?;
            validate(&local)?;
            fs::hard_link(local, file)
        })?;
        println!("Hof vom Tablet in {} gesichert.", file.display());
    } else {
        let staging = format!("{dir}/.Import.tmp");
        invoke(Command::new("adb").arg("push").arg(file).arg(&staging))?;
        invoke(Command::new("adb").args(["shell", "mv", &staging, &format!("{dir}/Import.json")]))?;
        println!("Datei bereit. Zum Einlesen im Elternbereich Import wählen.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_valid_storage_paths_reach_adb_shell() {
        assert_eq!(
            remote_folder("/storage/emulated/0\r\n").unwrap(),
            "/storage/emulated/0/Android/data/at.mat.farmerjoe/files/Transfer"
        );
        for bad in [
            "",
            "relative",
            "/mnt/../mnt",
            "/mnt/a;echo hi",
            "/mnt/$HOME",
        ] {
            assert!(remote_folder(bad).is_err());
        }
    }
}
