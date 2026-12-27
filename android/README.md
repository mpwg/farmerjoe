# Android-Paket für Farmer Joe’s

`cargo xtask android` baut und prüft `dist/FarmerJoes.apk` für das Fire KFTRWI und das Redmi Pad SE. Der Bau funktioniert ohne angeschlossenes Gerät. Die App startet mit der `NativeActivity` des Betriebssystems und lädt `libfarmerjoe.so`. Der Anwendungscode und die Build-Automatisierung sind in Rust geschrieben. Das Paket enthält keinen DEX-Code.

## Voraussetzungen

- Rust über rustup mit den Zielen aus `rust-toolchain.toml`
- Android-SDK mit Plattform `android-37.2`, Build-Tools `37.0.0` und NDK `30.0.16248370`
- `zip` und `unzip` unter macOS oder Linux
- Für die Signaturwerkzeuge `apksigner` und `keytool` ein JDK ab 17 mit `JAVA_HOME` oder im Suchpfad. Auf dem Mac erkennt `xtask` auch OpenJDK unter `/opt/homebrew/opt/openjdk`.

Über `ANDROID_HOME` lässt sich das SDK auswählen. Ohne Vorgabe sucht `xtask` in den üblichen SDK-Verzeichnissen des Benutzers und zuletzt im lokalen `../oeffi-arcade/target/android-sdk`. Ein vorhandenes NDK lässt sich über `ANDROID_NDK_HOME` angeben.

Der lokale Testschlüssel liegt unter `android/.local/debug.keystore`. Für ein Update auf demselben Tablet muss der Schlüssel erhalten bleiben. Er dient nur den Testgeräten und gehört ebenso wie das APK nicht ins Repository.

## Einen Hof von Hand übertragen

Der Elternbereich verwendet zwei UTF-8-Dateien mit höchstens 1 MiB pro Datei. **Export** erneuert `Export.json`. **Import** liest ausschließlich `Import.json` für die Vorschau ein. Erst die bestätigte Wahl eines neuen oder zu ersetzenden Hofs ändert den Spielstand.

Beim ersten Start legt die App `Transfer` im externen App-Verzeichnis des Tablets an. Android liefert den Speicherort. Bei zugänglichem App-Verzeichnis über USB steht der Ordner unter `Android/data/at.mat.farmerjoe/files/Transfer`. Für eine Übertragung vom Tablet die Exportdatei auf den Mac kopieren. Für die Gegenrichtung die gewünschte Hofdatei als `Import.json` in diesen Ordner kopieren. Vor einer Deinstallation den Export außerhalb des Tablets sichern.

### Über USB mit ADB

Manche Geräte blenden `Android/data` beim normalen Dateitransfer aus. Für den alternativen Weg auf den Testgeräten muss der Mac für USB-Debugging freigegeben sein. Der Helfer benötigt `adb` aus den Android Platform-Tools im Suchpfad und Zugriff auf den Austauschordner. Bei mehreren Geräten wählt `ANDROID_SERIAL` das gewünschte Tablet.

1. Im Elternbereich auf dem Tablet exportieren. Anschließend vom Mac aus in eine neue lokale Datei kopieren.

   ```sh
   cargo xtask android pull ~/Downloads/Hof-vom-Tablet.json
   ```

2. Um eine Datei an ein Tablet zu senden, das Spiel dort einmal starten. Am Mac die gewünschte Datei zum Kopieren angeben. Der Befehl ersetzt ausschließlich die Importdatei.

   ```sh
   cargo xtask android push ~/Downloads/Hof-vom-Tablet.json
   ```

3. Auf dem Zielgerät im Elternbereich importieren und den Hof in der Vorschau prüfen. Bei einem Wechsel von Tablet zu Tablet zwischen Schritt 1 und 2 das Zielgerät auswählen.

## Prüfungen

Der Bau prüft die Einstiegspunkte, die Ausrichtung für 16-KiB-Speicherseiten, Paketkennung, native Startaktivität, Querformat, ARM64, Mindestversionen, Signatur und den Inhalt der Bibliothek. Die enthaltenen Rust-Tests prüfen unter anderem die getrennten Austauschdateien, die Größe und die UTF-8-Kodierung. Sie lassen sich auch ohne Android-SDK mit `cargo test --locked -p xtask android::` ausführen.

Auf beiden Tablets den ersten Tipp im Querformat, den Wechsel zur Startseite und die Rückkehr zum Spiel prüfen. Ton und Sprache nutzen über JNI die Android-Systemdienste. Die App wählt eine bereits installierte deutsche Offline-Stimme. Ist keine verfügbar, müssen die Bilder ohne Ton verständlich bleiben.
