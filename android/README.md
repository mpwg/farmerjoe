# Android-Paket für Farmer Joe’s

`./scripts/android.sh` baut und prüft `dist/FarmerJoes.apk` für das Fire KFTRWI und das Redmi Pad SE. Das Skript arbeitet ohne angeschlossenes Gerät. Auf dem Tablet braucht das Spiel ARM64, Android 9 oder neuer, Multitouch und einen kompatiblen Vulkan-Treiber ab 1.0.

## Voraussetzungen

- Rust über rustup mit den Zielen aus `rust-toolchain.toml`
- JDK ab 17 mit `JAVA_HOME` oder im Suchpfad, dazu Bash, `xmllint`, `zip` und `unzip`
- Android-SDK mit Plattform `android-37.2`, Build-Tools `37.0.0` und NDK `30.0.16248370`

Über `ANDROID_HOME` lässt sich das SDK auswählen. Ohne Vorgabe sucht das Skript in den üblichen SDK-Verzeichnissen des Benutzers und zuletzt im lokalen `../oeffi-arcade/target/android-sdk`. Ein vorhandenes NDK lässt sich über `ANDROID_NDK_HOME` angeben. Auf dem Mac erkennt das Skript auch OpenJDK unter `/opt/homebrew/opt/openjdk`.

Der lokale Testschlüssel liegt unter `android/.local/debug.keystore`. Für ein Update auf demselben Tablet muss der Schlüssel erhalten bleiben. Er dient nur den Testgeräten und gehört ebenso wie das APK nicht ins Repository.

## Was der Bau prüft

Das Skript baut die native Rust-Bibliothek mit der eingecheckten Lockdatei. Es prüft die Einstiegspunkte, die Ausrichtung für 16-KiB-Speicherseiten, Paketkennung, Startaktivität, ARM64, Mindestversionen, Signatur und den Inhalt der eingebetteten Bibliothek. Der Java-Test prüft die Übertragung von UTF-8-Daten bis einschließlich 1 MiB und die Ablehnung zu großer oder fehlerhaft kodierter Eingaben.

## Auf beiden Tablets prüfen

1. Im Querformat starten, eine Blume antippen, zur Startseite wechseln und ins Spiel zurückkehren. Die Bedienung muss nach der Rückkehr am sichtbaren Ziel reagieren.
2. Tonsignale und deutsche Hinweise ausprobieren. Die App verwendet nur eine bereits installierte deutsche Offline-Stimme. Ohne geeignete Stimme müssen alle Spielaktionen über die Bilder verständlich bleiben.
3. Im Elternbereich den Hof als `FarmerJoes.json` exportieren. Die Systemdateiauswahl einmal abbrechen, dann die Datei öffnen. Erst der Spielkern prüft das Format und stellt die Vorschau bereit. Das Öffnen einer Datei allein darf keinen vorhandenen Hof verändern.
