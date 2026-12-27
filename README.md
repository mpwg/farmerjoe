# Farmer Joe’s

Ein kleiner Hof mit einem Markt und einem Weg über die Brücke zum Wasserfall. Der Prototyp läuft lokal. Es gibt keine Werbung, Käufe, Energieleiste oder Erschöpfung.

## Erste Runde

1. Tippe auf die Eierkisten. Joe lädt so viele Kisten, wie die wartenden Kunden brauchen. Am Anfang sind es sechs.
2. Tippe auf den langen Tresen, um alle passenden Bestellungen zu bedienen. Für eine einzelne Bestellung tippst du auf den Kunden oder sein Warensymbol. Fehlt die Ware ganz, führt Joe dich zur passenden Station, sofern sie verfügbar ist.
3. Warte, bis Joe leere Hände hat. Tippe auf die Münzen am linken Ende der Theke. Sechs Eierkisten bringen 24 Münzen.
4. Schicke Joe auf das Tomatenbild und bleib kurz stehen. Das erste Feld kostet 24 Münzen. Joe bezahlt erst, wenn das Geld reicht. Anzahlungen aus älteren Spielständen werden angerechnet.
5. Über die Brücke kommst du zur Sternblume. Pflanze ihren Samen in das runde Beet auf dem Hof. Wenn der Schmetterling kommt, tippe ihn für das Entdeckerbuch an.

Der gelbe Pfeil zeigt den nächsten Schritt am Markt. Über das Buch links oben erreichst du die fünf Entdeckungen. Die Lupe schickt Joe zum nächsten offenen Ziel. Ist das Buch vollständig, löst der grüne Haken das Hoffest aus und bringt einmalig zwölf Münzen.

Die Karte rechts unten zeigt Joes Standort im Tal und die Ausflugsziele. Auf der Karte führt ein offener Fund Joe hin. Ein abgehakter Fund verschiebt die Kamera dorthin. Markt und Lager erreichst du ebenfalls direkt am Bildschirmrand. Im Rucksack findest du außerdem Mitarbeiter, Brotaufträge, Sanduhren, Ton und Hofauswahl. Die deutsche Sprachausgabe verwendet die Systemstimmen des Geräts.

| Aktion | Tablet | Mac |
| --- | --- | --- |
| Zum Ziel laufen | Antippen | Klicken |
| Direkt steuern | Mit einem Finger ziehen | Mit gedrückter linker Maustaste ziehen, WASD oder Pfeiltasten |
| Ausschnitt verschieben | Mit zwei Fingern ziehen | Mit gedrückter rechter Maustaste ziehen |
| Zoom | Zwei Finger auseinander- oder zusammenziehen | Trackpad, Mausrad oder Plus und Minus |
| Vollbild | Automatisch | F11 |

Ein Tag dauert 20 aktive Minuten. Eine Sanduhr überspringt zehn Minuten. Es gibt Platz für fünf Sanduhren. Ein neuer Kalendertag bringt zwei und ein neuer Spieltag eine. Ein Brotauftrag bringt eine weitere Sanduhr, wenn Joe ihn persönlich annimmt oder abliefert. Bei vollem Vorrat bekommt er stattdessen sechs zusätzliche Münzen. Vollautomatische Bestellungen bringen Münzen.

## Bauen und starten

Das Projekt verwendet Rust, winit, wgpu und eigene WGSL-Shader. Rustup liest die Werkzeugversion und die Android-Zielplattform aus `rust-toolchain.toml`. Für den Mac werden die Apple-Entwicklerwerkzeuge benötigt. Die [Android-Anleitung](android/README.md) beschreibt SDK, NDK, JDK und USB-Transfer.

```sh
cargo xtask all
open "dist/Farmer Joe’s.app"
```

Für ein einzelnes Paket genügen `cargo xtask macos` oder `cargo xtask android`. Die Mac-App ist lokal signiert und verwendet Metal. Das gemeinsame ARM64-Paket `dist/FarmerJoes.apk` verwendet Vulkan und startet über die NativeActivity von Android. Die App enthält keinen eigenen Java- oder Kotlin-Code. Rust ruft Android-Systemdienste über JNI auf. Das JDK wird für die Android-Signaturwerkzeuge gebraucht.

## Spielstände

Der Mac speichert in `~/Library/Application Support/FarmerJoes`. Der Elternbereich ist über das Schloss in der Hofauswahl erreichbar. Eine Rechenaufgabe schützt vor versehentlicher Bedienung. Sie prüft keine Identität.

Der Export schreibt `~/Downloads/FarmerJoes/Export.json`. Zum Import liest die App dort `Import.json`. Nach der Vorschau kann man einen neuen Hof anlegen oder den aktuellen ersetzen. Beim Ersetzen bleibt der vorige Stand als separate Sicherung erhalten. Auf dem Tablet liegt der Austauschordner im externen App-Verzeichnis.

## Inhalte ändern

| Datei oder Verzeichnis | Inhalt |
| --- | --- |
| `assets/valley.json` | Startpunkt, Gebäude, Stationen, Wege, Kollision, Kamera und Licht |
| `assets/models/` | Modellkatalog, Körperteile, Materialien, Gelenke und Bewegungen |
| `assets/valley/` | Vegetation, Brücke, Wasserfall, Felder, Mitarbeiter und Fundstücke |
| `assets/market/` | Waren, Tresen, Gehege und Animationen beim Tragen und Verkaufen |
| `assets/ui/` | Bildzeichen, Zahlen, Menüs und zugehörige Trefferflächen |
| `assets/targeting.json` | Antippbare Bereiche der Marktstände, Kunden und Gebäude sowie Toleranz beim Tippen |
| `assets/controls.json` und `assets/sale.json` | Eingabeproben und wiederholbarer Verkaufsablauf |

Positionen auf dem Boden stehen als `[x,z]` in Metern, Höhen entlang der Y-Achse. Beide Pakete verwenden dieselben Dateien. Auf dem Mac kann man eine Kopie ohne neuen Build ausprobieren. Dadurch bleibt die Signatur der App gültig.

```sh
work=$(mktemp -d)
cp -R assets "$work/assets"
# In der kopierten valley.json den Wert von spawn durch den von waterfall_arrival ersetzen.
JOE_ASSETS="$work/assets" JOE_SAVE="$work/hof" "dist/Farmer Joe’s.app/Contents/MacOS/farmerjoe"
```

Die Kamera folgt dem neuen Startpunkt. Auf einem neuen Hof am Wasserfall wird der Besuch im Spielstand vermerkt. Bei einem vorhandenen Hof gilt seine gespeicherte Position.

## Nachprüfen

Die [Analyse des lokal bereitgestellten Klondike-Pakets](docs/klondike.md) dokumentiert die Anhaltspunkte für Kamerawinkel, Zielhilfe und Kartenaufbau. Mit `python3 docs/inspect_klondike.py` lassen sich die Daten am Original im Ordner `inspiration` prüfen. Beide Spielpakete funktionieren unabhängig davon.

```sh
cargo fmt --all -- --check
cargo test --release --workspace --locked
cargo clippy --release --workspace --all-targets --locked -- -D warnings
cargo clippy --release --target aarch64-linux-android --lib --locked -- -D warnings
```

Für die reproduzierbare Spielprobe muss `JOE_SAVE` auf einen leeren Testordner zeigen. Das Spiel führt die in `sale.json` hinterlegten Klicks aus, speichert das Schlussbild und beendet sich.

```sh
work=$(mktemp -d)
JOE_SAVE="$work/hof" JOE_SILENT=1 JOE_REPLAY=1 JOE_CAPTURE="$work/verkauf.png" \
  "dist/Farmer Joe’s.app/Contents/MacOS/farmerjoe"
```

Mit `JOE_FRAME=134` endet die Aufnahme beim Eiertransport. Für Vergleichsläufe gibt es `JOE_FULLSCREEN=1`, `JOE_SMALL=1`, `JOE_NO_MSAA=1` und `JOE_NO_SHADOWS=1`. Das Protokoll misst die Abstände der Zeichenaufrufe der App. Die tatsächlich angezeigten Bilder und die Touch-Reaktion sind auf jedem Tablet getrennt zu prüfen.
