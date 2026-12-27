# Farmer Joe auf Android

`cargo xtask android` erzeugt das gemeinsame lokal signierte ARM64-Paket `dist/FarmerJoe.apk` für das Amazon Fire KFTRWI und das Redmi Pad SE. Der Bau benötigt kein angeschlossenes Gerät. Die Android NativeActivity lädt die Rust-Bibliothek direkt aus dem APK. Die Mindestversion ist Android 9 mit API 28 und Vulkan 1.0.

## Voraussetzungen

- Rust über rustup mit dem Ziel `aarch64-linux-android` aus rust-toolchain.toml
- Android-SDK mit Plattform `android-37.2`, Build-Tools `37.0.0` und NDK `30.0.16248370`
- `zip` und `unzip` unter macOS oder Linux
- JDK ab 17 mit `JAVA_HOME` oder im Suchpfad. Unter macOS wird auch Homebrew OpenJDK erkannt.

`ANDROID_HOME` oder `ANDROID_SDK_ROOT` wählt das SDK aus. Die automatische Suche prüft die normalen SDK-Verzeichnisse und das lokale `../oeffi-arcade/target/android-sdk`. Mit `ANDROID_NDK_HOME` kann ein NDK direkt angegeben werden.

Der Testschlüssel liegt unter `android/.local/debug.keystore`. Für Updates auf demselben Gerät muss der Schlüssel erhalten bleiben. Er gehört nicht ins Repository. Das Paket enthält die Spielversion aus Cargo.toml. Bei einer neuen Veröffentlichung muss auch der numerische versionCode im Manifest steigen.

## Paket und Geräte

Der Paketbau prüft die Einstiegspunkte, 16-KiB-Ausrichtung, Signatur, Architektur, Android-Version, eingebettete Bibliothek und die mitgelieferten Spieldaten. Die Einstellungen der Geräteprofile stehen in [window.json](../assets/window.json).

| Gerät | Grafik | FPS-Ziel |
| --- | --- | ---: |
| Amazon Fire KFTRWI | Mali-G72, Vulkan 1.0 | 30 |
| Redmi Pad SE | Adreno 610, Vulkan 1.1 | 45 |

Die App gibt nach der Aufwärmphase Messwerte für Blöcke von 360 Bildübergaben aus. Für die tatsächlichen Bildabstände auf dem Display sind Messungen auf den jeweiligen Tablets nötig. Die lokale Speicherung erfolgt unter `Farmer Joe/hof-v1.json` im internen App-Verzeichnis und bleibt getrennt vom früheren Spielstand.
