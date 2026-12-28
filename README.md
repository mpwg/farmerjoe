# Farmer Joe

Du bewirtschaftest einen kleinen Hof aus der Vogelperspektive. Joe bleibt in der Bildmitte. Seine Position und seine Ladung bestimmen, welche Arbeiten er erledigt. Los geht es mit Weizen. Über **Land** kaufst du die benachbarten Grundstücke für Mais und Karotten.

## Der erste Verkauf

Lenke Joe mit dem Joystick über die drei goldenen Weizenfelder. Geh danach zum rot-weiß gestreiften Stand. Die beiden ersten Kunden kaufen zusammen drei Bündel für 15 Münzen.

| Ziel | Was Joe macht |
| --- | --- |
| Lager mit rotem Dach | Saatgut für freie Felder holen |
| Freies Feld | Eine Portion Saatgut ausbringen |
| Brunnen | Für besäte Felder bis zu 10 Liter Wasser holen |
| Besätes Feld | Bis zu 4 Liter gießen. Bereits vorhandenes Wasser zählt mit |
| Erntereife Pflanzen | Bündel bis zur Traggrenze aufnehmen |
| Stand der passenden Sorte | Ernte ablegen. Kunden kaufen automatisch |

Ein Gang mit 10 Litern reicht für zwei ganze Felder und die Hälfte des dritten. Beim nächsten Gang nimmt das dritte Feld nur noch zwei Liter auf. Sind alle passenden Arbeiten erledigt, legt Joe restliches Wasser oder Saatgut automatisch ab. Du kannst direkt wieder ernten.

An jedem Stand warten bis zu fünf Kunden. Die Sprechblasen zeigen, was noch fehlt. Die Kunden nehmen auch Teillieferungen an. Ware ohne Käufer bleibt am Stand. Erst verkaufte Einheiten bringen Geld und schalten Berufe auf diesem Grundstück frei.

## Steuerung

| Eingabe | Aktion |
| --- | --- |
| WASD oder Pfeiltasten | Joe auf dem Mac direkt bewegen |
| Auf der Spielfläche drücken und ziehen | Je nach Einstellung Joe mit dem Joystick bewegen oder einen Weg zeichnen |
| Mausrad, Trackpad, zwei Finger oder Plus und Minus | Zoomen |
| Zahnrad, Esc oder Android-Zurück | Pause und Menü |
| F11 auf dem Mac | Zwischen Fenster und Vollbild wechseln |

Unter **Zahnrad → Steuerung** wählst du zwischen Joystick und Wegzeichnung. Der Joystick erscheint dort, wo du den Touchscreen berührst oder die Maus drückst; beim Loslassen bleibt Joe stehen. Bei der Wegzeichnung folgt Joe nach dem Loslassen der gezeichneten Linie. Die Anleitung öffnest du über die Anzeige deiner Ladung.

## Ausbau

| Grundstück | Kaufpreis | Münzen pro Stück | Reifezeit ab 4 Litern | Verkäufe für Säer / Bewässerer / Erntehelfer |
| --- | ---: | ---: | ---: | --- |
| Weizen | Start | 5 | 48 s | 25 / 50 / 100 |
| Mais | 120 | 8 | 54 s | 40 / 70 / 125 |
| Karotten | 240 | 12 | 36 s | 55 / 85 / 150 |

Unter **Personal** stellst du Säer, Bewässerer und Erntehelfer gegen eine einmalige Zahlung ein. Jede Person bleibt auf dem ausgewählten Grundstück. Säer und Erntehelfer tragen ein Stück, Bewässerer bis zu vier Liter. Für 80 und 200 Münzen kannst du jede Person einzeln schneller machen. Über **Tragkraft** erhöhst du Joes Limit für Ernte und Saatgut von drei auf fünf, acht und zehn Stück. Er kann zehn Liter Wasser tragen.

Die App speichert alle fünf Spielsekunden, nach Käufen, beim Wechsel in den Hintergrund und beim Beenden. Sie rechnet beim Fortsetzen höchstens zwei Stunden mit den tatsächlich eingestellten Mitarbeitern ab. Im Pausenmenü steht die Simulation still. Ein Neustart über **Neues Spiel** erfordert eine Bestätigung.

Der neue Spielstand liegt auf dem Mac in `~/Library/Application Support/Farmer Joe/hof-v1.json` und auf Android im internen App-Verzeichnis. Für isolierte Tests auf dem Mac setzt `FARMERJOE_SAVE` einen eigenen Dateipfad. Die App übernimmt keine Spielstände aus dem früheren Prototyp.

## Entwickeln und prüfen

Rustup verwendet die Version aus [rust-toolchain.toml](rust-toolchain.toml). Für die Mac-App werden Apple Silicon und die Xcode-Kommandozeilenwerkzeuge benötigt. Für das APK gelten zusätzlich die [Android-Voraussetzungen](android/README.md).

```sh
cargo test --locked --lib game::
cargo test --locked --workspace
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked --lib --target aarch64-linux-android -- -D warnings
cargo xtask all
```

Der erste Befehl prüft die Spielregeln ohne Fenster oder Grafikgerät. Die übrigen Unit-Tests prüfen unter anderem Zeitschritte, Speicherfehler, Eingaben, Kameratransformation, Menüaktionen und Paketprüfungen. Auch die Eingabetests laufen fensterlos mit isolierten Spielständen. Die Messpunkte in [tests/fixtures/mac.json](tests/fixtures/mac.json) beziehen sich auf die Spielfläche ohne Titelleiste.

`cargo xtask macos` baut die lokal signierte `dist/Farmer Joe.app`. `cargo xtask android` erzeugt `dist/FarmerJoe.apk`. `cargo xtask all` baut beide Pakete. Die Spielversion stammt aus dem Hauptpaket in Cargo.toml.

## Technik

- [game](src/game.rs) enthält die Regeln. Aktive und abwesende Farmen verwenden dieselbe Simulation mit 120 Schritten pro Sekunde.
- [app](src/app.rs) verarbeitet Geräteereignisse und koordiniert Pause, Fortschritt und [Spielstand](src/save.rs).
- [native](src/native.rs) verbindet die winit-Ereignisschleife mit [wgpu](src/gpu.rs) und einem eigenen [WGSL-Shader](src/sprites.wgsl). Der Mac verwendet Metal, Android verwendet Vulkan.
- [farm.json](assets/farm.json) legt die Grundstücke, Startzustände, Stationen und Preise fest. [scene.json](assets/scene.json), [art.json](assets/art.json), [hud.json](assets/hud.json) und [window.json](assets/window.json) bestimmen Ansicht, Grafik, Bedienflächen und Geräteprofile.

## Abhängigkeiten

Beide Plattformen verwenden wgpu 31.0.1 und winit 0.30.13. Die nächste winit-Reihe 0.31 ist beim Bau dieser Version noch eine Vorabversion. Cargo meldet für die stabilen direkten Abhängigkeiten keine ausstehenden Aktualisierungen.

Einzelne Bibliotheken verlangen weiterhin ältere indirekte Versionen. Cargo löst diese neben den neueren Versionen auf.

| Bereich | Indirekte Versionsgrenzen |
| --- | --- |
| macOS über winit und Core Graphics | objc2 0.5.3, objc2-foundation 0.2.2, block2 0.5.1, bitflags 1.3.2 |
| Android über ndk, ndk-sys und gpu-allocator | jni-sys 0.3.1, thiserror 1.0.69, hashbrown 0.16.1 |
| Beide Plattformen über png und prozedurale Makros | miniz_oxide 0.8.9, syn 2.0.119 |

## Lizenz

Der Spielcode steht unter [AGPL-3.0-or-later](LICENSE). Die für das Spiel erzeugten Hofgrafiken liegen in `assets/art`. Die Schrift Nunito stammt vom Nunito-Projekt und steht unter der [SIL Open Font License 1.1](assets/art/OFL.txt).
