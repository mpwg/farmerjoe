// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::invoke;
use std::{fs, io, path::Path, process::Command};

const APP: &str = "Farmer Joe.app";
const PLIST: &str = include_str!("../../macos/Info.plist");

fn icon(work: &Path, resources: &Path) -> io::Result<()> {
    let set = work.join("Farm.iconset");
    fs::create_dir(&set)?;
    for size in [16, 32, 128, 256, 512] {
        for (scale, suffix) in [(1, ""), (2, "@2x")] {
            let file = set.join(format!("icon_{size}x{size}{suffix}.png"));
            invoke(
                Command::new("sips")
                    .args(["-s", "format", "png", "-Z", &(size * scale).to_string()])
                    .args(["macos/Farm.svg", "--out"])
                    .arg(file),
            )?;
        }
    }
    invoke(
        Command::new("iconutil")
            .args(["--convert", "icns", "--output"])
            .arg(resources.join("Farm.icns"))
            .arg(set),
    )?;
    Ok(())
}

fn copy_assets(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    for item in fs::read_dir(from)? {
        let item = item?;
        if item.file_name().as_encoded_bytes().starts_with(b".") {
            continue;
        }
        let target = to.join(item.file_name());
        if item.file_type()?.is_dir() {
            copy_assets(&item.path(), &target)?;
        } else if item.file_type()?.is_file() {
            fs::copy(item.path(), target)?;
        }
    }
    Ok(())
}

fn package(work: &Path, version: &str) -> io::Result<()> {
    let app = work.join(APP);
    let contents = app.join("Contents");
    let binary = contents.join("MacOS/farmerjoe");
    let resources = contents.join("Resources");
    let plist = contents.join("Info.plist");
    fs::create_dir_all(contents.join("MacOS"))?;
    fs::create_dir(&resources)?;
    fs::copy("target/release/farmerjoe", &binary)?;
    let arch = invoke(Command::new("lipo").arg("-archs").arg(&binary))?;
    if arch.trim() != "arm64" {
        return Err(io::Error::other(format!(
            "Apple Silicon erwartet, erhalten {arch}"
        )));
    }

    // Die Mindestversion aus dem fertigen Mach-O übernehmen, auch bei eigenem Deployment Target.
    let build = invoke(Command::new("vtool").arg("-show-build").arg(&binary))?;
    let min_os = build
        .lines()
        .find_map(|line| line.trim().strip_prefix("minos "))
        .ok_or_else(|| io::Error::other("macOS-Mindestversion fehlt im Programm"))?;
    let info = PLIST
        .replace("@VERSION@", version)
        .replace("@MIN_OS@", min_os.trim());
    fs::write(&plist, info)?;
    invoke(Command::new("plutil").arg("-lint").arg(&plist))?;
    icon(work, &resources)?;
    copy_assets(Path::new("assets"), &resources.join("assets"))?;
    invoke(
        Command::new("codesign")
            .args(["--force", "--sign", "-", "--timestamp=none"])
            .arg(&app),
    )?;
    invoke(
        Command::new("codesign")
            .args(["--verify", "--strict", "--verbose=2"])
            .arg(&app),
    )?;
    Ok(())
}

// Erst nach Prüfung des neuen Pakets den letzten Build ersetzen.
fn publish(work: &Path, destination: &Path) -> io::Result<()> {
    let app = work.join(APP);
    if !destination.try_exists()? {
        return fs::rename(app, destination);
    }
    let id = invoke(
        Command::new("plutil")
            .args(["-extract", "CFBundleIdentifier", "raw"])
            .arg(destination.join("Contents/Info.plist")),
    )?;
    if id.trim() != "at.mat.farmerjoe" {
        return Err(io::Error::other("Im Ziel liegt bereits eine andere App."));
    }
    let previous = work.join("previous.app");
    fs::rename(destination, &previous)?;
    if let Err(error) = fs::rename(app, destination) {
        fs::rename(previous, destination)?;
        return Err(error);
    }
    fs::remove_dir_all(previous)
}

pub fn run() -> io::Result<()> {
    if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return Err(io::Error::other(
            "Bitte lokal auf einem Mac mit Apple Silicon bauen.",
        ));
    }
    invoke(Command::new("cargo").args([
        "build",
        "--release",
        "--locked",
        "--bin",
        "farmerjoe",
        "--target-dir",
        "target",
    ]))?;
    let id = invoke(Command::new("cargo").args(["pkgid", "--locked", "-p", "farmerjoe"]))?;
    let (_, version) = id
        .trim()
        .rsplit_once(['#', '@'])
        .ok_or_else(|| io::Error::other("Cargo hat keine Paketversion gemeldet."))?;
    let dist = Path::new("dist");
    fs::create_dir_all(dist)?;
    let work = dist.join(format!(".macos-{}", std::process::id()));
    let destination = dist.join(APP);
    fs::create_dir(&work)?;
    let result = package(&work, version).and_then(|()| publish(&work, &destination));
    if !work.join("previous.app").try_exists()? {
        fs::remove_dir_all(&work)?;
    }
    result?;
    println!("macOS arm64 · {version} · {}", destination.display());
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn failed_publish_restores_existing_app() -> io::Result<()> {
    let dist = std::env::temp_dir().join(format!("farmerjoe-macos-{}", std::process::id()));
    let destination = dist.join(APP);
    let work = dist.join("work");
    let info = destination.join("Contents/Info.plist");
    fs::create_dir(&dist)?;
    fs::create_dir(&work)?;
    fs::create_dir_all(destination.join("Contents"))?;
    fs::write(&info, PLIST)?;
    // Ein fehlendes neues Paket lässt den zweiten rename fehlschlagen.
    let error = publish(&work, &destination).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert_eq!(fs::read_to_string(info)?, PLIST);
    fs::remove_dir_all(dist)
}
