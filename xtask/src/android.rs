// SPDX-License-Identifier: AGPL-3.0-or-later
//! Gemeinsames ARM64-APK für Fire und Redmi. Anwendung und Werkzeuge sind getrennt.
use crate::invoke;
use std::{
    env, fs,
    io::{self, Error},
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, SystemTime},
};

const TARGET: &str = "aarch64-linux-android";
const PLATFORM: &str = "platforms/android-37.2/android.jar";
const LIB: &str = "lib/arm64-v8a/libfarmerjoe.so";
const OUTPUT: &str = "dist/FarmerJoe.apk";

pub fn run() -> io::Result<()> {
    let tools = Tools::locate()?;
    let library = tools.build_library()?;
    fs::create_dir_all("dist")?;
    with_scratch(Path::new("dist"), |work| tools.package(&library, work))
}

// Auf demselben Dateisystem wie das Ziel bleibt die abschließende Übergabe atomar.
fn with_scratch(parent: &Path, f: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(Error::other)?;
    let dir = parent.join(format!(
        ".farmerjoe-{}-{}",
        std::process::id(),
        stamp.as_nanos()
    ));
    fs::DirBuilder::new().mode(0o700).create(&dir)?;
    f(&dir).and(fs::remove_dir_all(&dir))
}

struct Tools {
    llvm: PathBuf,
    build: PathBuf,
    platform: PathBuf,
    java_bin: PathBuf,
}

impl Tools {
    fn locate() -> io::Result<Self> {
        let home = env::home_dir().unwrap_or_default();
        let sdk = env::var_os("ANDROID_HOME")
            .or_else(|| env::var_os("ANDROID_SDK_ROOT"))
            .map(PathBuf::from)
            .or_else(|| {
                [
                    home.join("Library/Android/sdk"),
                    home.join("Android/Sdk"),
                    PathBuf::from("../oeffi-arcade/target/android-sdk"),
                ]
                .into_iter()
                .find(|dir| dir.join(PLATFORM).is_file())
            })
            .ok_or_else(|| {
                Error::other("Android-SDK fehlt. ANDROID_HOME setzen (siehe android/README.md).")
            })?;
        let ndk = env::var_os("ANDROID_NDK_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| sdk.join("ndk/30.0.16248370"));
        let host = match env::consts::OS {
            "macos" => "darwin-x86_64",
            "linux" => "linux-x86_64",
            _ => {
                return Err(Error::other(
                    "Android-Bau unter macOS oder Linux ausführen.",
                ));
            }
        };
        let bin = PathBuf::from("/opt/homebrew/opt/openjdk/bin");
        let java_bin = env::var_os("JAVA_HOME")
            .map(|dir| PathBuf::from(dir).join("bin"))
            .or_else(|| bin.is_dir().then_some(bin))
            .unwrap_or_default();
        let tools = Self {
            llvm: ndk.join("toolchains/llvm/prebuilt").join(host).join("bin"),
            build: sdk.join("build-tools/37.0.0"),
            platform: sdk.join(PLATFORM),
            java_bin,
        };
        for file in [
            tools.linker(),
            tools.platform.clone(),
            tools.llvm.join("llvm-nm"),
            tools.llvm.join("llvm-readelf"),
            tools.build.join("aapt2"),
            tools.build.join("zipalign"),
            tools.build.join("lib/apksigner.jar"),
        ] {
            if !file.is_file() {
                return Err(Error::other(format!(
                    "Android-Werkzeug fehlt: {} (siehe android/README.md)",
                    file.display()
                )));
            }
        }
        Ok(tools)
    }

    fn linker(&self) -> PathBuf {
        self.llvm.join(format!("{TARGET}28-clang"))
    }

    fn build_library(&self) -> io::Result<PathBuf> {
        invoke(
            Command::new("cargo")
                .env("CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER", self.linker())
                .args([
                    "build",
                    "--locked",
                    "--release",
                    "--lib",
                    "-p",
                    "farmerjoe",
                    "--target",
                    TARGET,
                    "--target-dir",
                    "target",
                ]),
        )?;
        let lib = PathBuf::from("target")
            .join(TARGET)
            .join("release/libfarmerjoe.so");
        let symbols = invoke(
            Command::new(self.llvm.join("llvm-nm"))
                .args(["-D", "--defined-only"])
                .arg(&lib),
        )?;
        for entry in ["android_main", "ANativeActivity_onCreate"] {
            if !symbols.split_whitespace().any(|name| name == entry) {
                return Err(Error::other(format!("Android-Einstieg fehlt: {entry}")));
            }
        }
        let headers = invoke(
            Command::new(self.llvm.join("llvm-readelf"))
                .arg("-lW")
                .arg(&lib),
        )?;
        check_segments(&headers)?;
        Ok(lib)
    }

    fn package(&self, library: &Path, work: &Path) -> io::Result<()> {
        let package = invoke(Command::new("cargo").args(["pkgid", "--locked", "-p", "farmerjoe"]))?;
        let (_, version) = package
            .trim()
            .rsplit_once(['#', '@'])
            .ok_or_else(|| Error::other("Paketversion fehlt"))?;
        let resources = work.join("resources.zip");
        let base = work.join("base.apk");
        let aligned = work.join("aligned.apk");
        let signed = work.join("signed.apk");

        let aapt = self.build.join("aapt2");
        invoke(
            Command::new(&aapt)
                .args(["compile", "--dir", "android/res", "-o"])
                .arg(&resources),
        )?;
        invoke(
            Command::new(&aapt)
                .args(["link", "-I"])
                .arg(&self.platform)
                .args([
                    "-A",
                    "assets",
                    "--manifest",
                    "android/AndroidManifest.xml",
                    "--version-name",
                    version,
                    "-o",
                ])
                .arg(&base)
                .arg(&resources),
        )?;

        // Android lädt die Bibliothek direkt aus dem APK. Feste ZIP-Zeit bei identischen Eingaben.
        let staged = work.join(LIB);
        fs::create_dir_all(work.join("lib/arm64-v8a"))?;
        fs::copy(library, &staged)?;
        fs::File::open(&staged)?
            .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(946_684_800))?;
        invoke(
            Command::new("zip")
                .current_dir(work)
                .env("TZ", "UTC")
                .args(["-q", "-0", "-X", "base.apk", LIB]),
        )?;
        let align = self.build.join("zipalign");
        invoke(
            Command::new(&align)
                .args(["-P", "16", "4"])
                .arg(base)
                .arg(&aligned),
        )?;
        self.sign(&aligned, &signed)?;
        invoke(
            Command::new(&align)
                .args(["-c", "-P", "16", "4"])
                .arg(&signed),
        )?;

        let entries = invoke(Command::new("unzip").arg("-Z1").arg(&signed))?;
        let info = invoke(Command::new(aapt).args(["dump", "badging"]).arg(&signed))?;
        check_apk(&entries, &info)?;
        check_assets(Path::new("assets"), &entries)?;
        let extracted = Command::new("unzip")
            .arg("-p")
            .arg(&signed)
            .arg(LIB)
            .output()?;
        if !extracted.status.success() || extracted.stdout != fs::read(&staged)? {
            return Err(Error::other("Das APK enthält eine abweichende Bibliothek."));
        }
        fs::rename(signed, OUTPUT)?;
        println!("Android ARM64 · {version} · {OUTPUT}");
        Ok(())
    }

    fn sign(&self, input: &Path, output: &Path) -> io::Result<()> {
        let dir = Path::new("android/.local");
        fs::create_dir_all(dir)?;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
        let key = dir.join("debug.keystore");
        if !key.try_exists()? {
            invoke(
                Command::new(self.java_bin.join("keytool"))
                    .args(["-genkeypair", "-alias", "androiddebugkey", "-keystore"])
                    .arg(&key)
                    .args([
                        "-storepass",
                        "android",
                        "-keypass",
                        "android",
                        "-keyalg",
                        "RSA",
                        "-keysize",
                        "3072",
                        "-validity",
                        "10000",
                        "-dname",
                        "CN=Farmer Joe Local Debug",
                    ]),
            )?;
            fs::set_permissions(&key, fs::Permissions::from_mode(0o600))?;
        }
        let signer = || {
            let mut java = Command::new(self.java_bin.join("java"));
            java.args(["--enable-native-access=ALL-UNNAMED", "-jar"])
                .arg(self.build.join("lib/apksigner.jar"));
            java
        };
        invoke(
            signer()
                .args(["sign", "--ks"])
                .arg(key)
                .args([
                    "--ks-pass",
                    "pass:android",
                    "--v4-signing-enabled",
                    "false",
                    "--out",
                ])
                .arg(output)
                .arg(input),
        )?;
        print!(
            "{}",
            invoke(signer().args(["verify", "--verbose"]).arg(output))?
        );
        Ok(())
    }
}

// aapt2 kann Dateien anhand ihres Namens stillschweigend übergehen.
fn check_assets(dir: &Path, entries: &str) -> io::Result<()> {
    for item in fs::read_dir(dir)? {
        let item = item?;
        if item.file_name().as_encoded_bytes().starts_with(b".") {
            continue;
        }
        let path = item.path();
        if item.file_type()?.is_dir() {
            check_assets(&path, entries)?;
        } else if item.file_type()?.is_file()
            && !entries.lines().any(|entry| Path::new(entry) == path)
        {
            return Err(Error::other(format!(
                "Datei fehlt im APK: {}",
                path.display()
            )));
        }
    }
    Ok(())
}

fn check_segments(headers: &str) -> io::Result<()> {
    let mut found = false;
    for line in headers
        .lines()
        .filter(|line| line.trim_start().starts_with("LOAD "))
    {
        let alignment =
            line.split_whitespace()
                .last()
                .and_then(|field| match field.strip_prefix("0x") {
                    Some(hex) => usize::from_str_radix(hex, 16).ok(),
                    None => field.parse().ok(),
                });
        if !matches!(alignment, Some(n) if n >= 16384) {
            return Err(Error::other(
                "Bibliothek nicht auf 16-KiB-Seiten ausgerichtet.",
            ));
        }
        found = true;
    }
    if !found {
        return Err(Error::other("Keine ladbaren ELF-Segmente gefunden."));
    }
    Ok(())
}

fn check_apk(entries: &str, info: &str) -> io::Result<()> {
    for entry in entries.lines() {
        let extension = entry
            .rsplit('.')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if matches!(extension.as_str(), "dex" | "class" | "jar" | "java" | "kt") {
            return Err(Error::other(format!(
                "Unerwarteter JVM-Code im APK: {entry}"
            )));
        }
    }
    for field in [
        "package: name='at.mat.farmerjoe'",
        "application-label:'Farmer Joe'",
        "minSdkVersion:'28'",
        "targetSdkVersion:'37'",
        "native-code: 'arm64-v8a'",
        "launchable-activity: name='android.app.NativeActivity'",
        "uses-feature: name='android.hardware.screen.landscape'",
        "uses-feature: name='android.hardware.vulkan.version' version='4194304'",
    ] {
        if !info.contains(field) {
            return Err(Error::other(format!("APK-Prüfung fehlgeschlagen: {field}")));
        }
    }
    Ok(())
}

#[test]
fn nested_assets_are_required_in_apk() -> io::Result<()> {
    with_scratch(&env::temp_dir(), |dir| {
        fs::create_dir(dir.join("art"))?;
        let nested = dir.join("art/atlas.png");
        fs::write(&nested, [])?;
        fs::write(dir.join(".DS_Store"), [])?;
        assert!(check_assets(dir, "assets/window.json").is_err());
        check_assets(dir, &nested.to_string_lossy())
    })
}

#[test]
fn all_loadable_segments_must_support_16_kib_pages() {
    let correct = "  LOAD 0x0000 R E 0x4000\n  LOAD 0x8000 RW 16384";
    assert!(check_segments(correct).is_ok());
    assert!(check_segments(&format!("{correct}\n  LOAD 0x9000 R 0x1000")).is_err());
    assert!(check_segments("  NOTE 0x0000 R 0x4000").is_err());
}

#[test]
fn apk_rejects_jvm_code() {
    for file in [
        "classes.dex",
        "classes2.DEX",
        "lib/java/App.class",
        "app.jar",
        "App.java",
        "App.kt",
    ] {
        let error = check_apk(&format!("{LIB}\n{file}"), "").unwrap_err();
        assert!(error.to_string().contains(file));
    }
}
