#!/usr/bin/env bash
# Den Austauschordner des aktiven Android-Benutzers über eine freigegebene ADB-Verbindung erreichen.
set -euo pipefail

fail() { printf '%s\n' "$*" >&2; exit 1; }
[[ $# == 2 && ( "$1" == pull || "$1" == push ) ]] || fail "Aufruf: $0 pull|push DATEI.json"
command -v adb >/dev/null || fail "Bitte adb aus den Android Platform-Tools zum Suchpfad hinzufügen."
file="$2"
if [[ "$file" != /* ]]; then file="$PWD/$file"; fi
if [[ "$1" == pull ]]; then
    [[ ! -e "$file" && ! -L "$file" ]] || fail "Ziel existiert bereits. Bitte einen anderen Dateinamen wählen."
else
    [[ -s "$file" && -f "$file" ]] || fail "Hofdatei fehlt oder ist leer."
    [[ $(wc -c < "$file") -le 1048576 ]] || fail "Hofdatei größer als 1 MiB."
fi

base="$(adb shell 'printf "%s" "$EXTERNAL_STORAGE"')"
[[ "$base" =~ ^/[a-zA-Z0-9._/-]+$ && "$base" != *..* ]] || fail "Externer Speicher nicht verfügbar."
folder="$base/Android/data/at.mat.farmerjoe/files/Transfer"
adb shell test -d "$folder" || fail "Bitte Farmer Joe’s auf dem Tablet einmal öffnen und den Speicherzugriff prüfen."
if [[ "$1" == pull ]]; then
    temp="$(mktemp "$file.XXXXXX")"
    trap 'unlink "$temp"' EXIT
    adb pull "$folder/Export.json" "$temp"
    ln "$temp" "$file"
    printf 'Export vom Tablet in %s gesichert.\n' "$file"
else
    adb push "$file" "$folder/.Import.tmp"
    adb shell mv "$folder/.Import.tmp" "$folder/Import.json"
    printf 'Datei bereit. Zum Einlesen im Elternbereich Import wählen.\n'
fi
