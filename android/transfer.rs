//! Nur die zwei Austauschdateien. Der private Spielstand bleibt beim Spielkern.
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
};

const LIMIT: usize = 1024 * 1024;

pub fn export(dir: &Path, json: &str) -> io::Result<()> {
    if json.is_empty() || json.len() > LIMIT {
        return Err(io::Error::other("Ungültige Größe der Hofdatei"));
    }
    fs::create_dir_all(dir)?;
    let temp = dir.join(".Export.tmp");
    // Eine abgebrochene Übertragung darf den letzten vollständigen Export nicht zerstören.
    match fs::remove_file(&temp) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    {
        let mut file = File::create_new(&temp)?;
        file.write_all(json.as_bytes())?;
        file.sync_all()?;
    }
    fs::rename(temp, dir.join("Export.json"))
}

pub fn import(dir: &Path) -> io::Result<String> {
    let path = dir.join("Import.json");
    if !path.symlink_metadata()?.is_file() {
        return Err(io::Error::other("Keine reguläre Hofdatei"));
    }
    let mut content = String::new();
    File::open(path)?
        .take((LIMIT + 1) as u64)
        .read_to_string(&mut content)?;
    if content.is_empty() || content.len() > LIMIT {
        return Err(io::Error::other("Ungültige Größe der Hofdatei"));
    }
    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separate_files_and_limits() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("farmerjoe-transfer-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let input = dir.join("Import.json");
        let output = dir.join("Export.json");
        let example = r#"{"name":"Joes Mühle 🌾"}"#;
        export(&dir, example)?;
        assert!(import(&dir).is_err());
        fs::copy(&output, &input)?;
        assert_eq!(import(&dir)?, example);
        fs::write(dir.join(".Export.tmp"), b"abgebrochen")?;
        let max = "ä".repeat(LIMIT / 2);
        export(&dir, &max)?;
        assert_eq!(import(&dir)?, example);
        fs::copy(&output, &input)?;
        assert_eq!(import(&dir)?, max);
        let too_big = max.clone() + "!";
        assert!(export(&dir, &too_big).is_err());
        assert_eq!(fs::read_to_string(&output)?, max);
        fs::write(&input, too_big)?;
        assert!(import(&dir).is_err());
        fs::write(&input, [0xc3])?;
        assert!(import(&dir).is_err());
        fs::write(&input, [])?;
        assert!(import(&dir).is_err());
        fs::remove_dir_all(dir)
    }
}
