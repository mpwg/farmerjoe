#!/usr/bin/env bash
# Baut das gemeinsam verwendete, lokal signierte APK. Kein Gerät erforderlich.
set -euo pipefail
cd "$(dirname "$0")/.."
export TZ=UTC

fail() { printf '%s\n' "$*" >&2; exit 1; }

sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [[ -z "$sdk" ]]; then
    for candidate in "$HOME/Library/Android/sdk" "$HOME/Android/Sdk" "$PWD/../oeffi-arcade/target/android-sdk"; do
        if [[ -f "$candidate/platforms/android-37.2/android.jar" ]]; then
            sdk="$candidate"
            break
        fi
    done
fi
[[ -d "$sdk" ]] || fail "Android-SDK fehlt. Bitte ANDROID_HOME setzen (siehe android/README.md)."
ndk="${ANDROID_NDK_HOME:-$sdk/ndk/30.0.16248370}"
tools="$sdk/build-tools/37.0.0"
platform="$sdk/platforms/android-37.2/android.jar"
case "$(uname -s)" in
    Darwin) host=darwin-x86_64 ;;
    Linux)  host=linux-x86_64 ;;
    *) fail "Bitte das Android-Paket unter macOS oder Linux bauen." ;;
esac
if [[ -n "${JAVA_HOME:-}" ]]; then
    export PATH="$JAVA_HOME/bin:$PATH"
elif [[ -d /opt/homebrew/opt/openjdk/bin ]]; then
    export PATH="/opt/homebrew/opt/openjdk/bin:$PATH"
fi
for command_name in cargo javac java keytool zip unzip xmllint; do
    command -v "$command_name" >/dev/null || fail "Werkzeug fehlt: $command_name"
done

manifest=android/AndroidManifest.xml
api="$(xmllint --xpath 'string(/manifest/uses-sdk/@*[local-name()="minSdkVersion"])' "$manifest")"
target=aarch64-linux-android
llvm="$ndk/toolchains/llvm/prebuilt/$host/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$llvm/$target$api-clang"
for item in "$CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER" "$platform" "$tools"/{aapt2,d8,zipalign,apksigner} "$llvm"/{llvm-nm,llvm-readelf}; do
    [[ -f "$item" ]] || fail "Android-Werkzeug fehlt: $item (siehe android/README.md)."
done

cargo build --locked --release --lib --target "$target" --target-dir target
library="target/$target/release/libfarmerjoe.so"
symbols="$("$llvm/llvm-nm" -D --defined-only "$library")"
for symbol in android_main ANativeActivity_onCreate; do
    grep -qw "$symbol" <<<"$symbols" || fail "Android-Einstieg fehlt: $symbol"
done
"$llvm/llvm-readelf" -lW "$library" | awk '
    $1 == "LOAD" { found = 1; if ($NF + 0 < 16384) bad = 1 }
    END { exit (!found || bad) }
' || fail "Native Bibliothek ist nicht auf 16-KiB-Seiten ausgerichtet."

mkdir -p dist android/.local
work="$(mktemp -d "$PWD/dist/.android.XXXXXX")"
trap 'rm -rf "$work"' EXIT
version="$(cargo pkgid --locked | sed 's/.*[#@]//')"
"$tools/aapt2" compile --dir android/res -o "$work/resources.zip"
"$tools/aapt2" link -I "$platform" --manifest "$manifest" --version-name "$version" \
    -o "$work/base.apk" "$work/resources.zip"
javac --release 17 -encoding UTF-8 -classpath "$platform" -d "$work/classes" android/*.java
javac --release 17 -encoding UTF-8 -classpath "$work/classes" -d "$work/tests" android/tests/*.java
java -cp "$work/classes:$work/tests" at.mat.farmerjoe.SaveDataTest
"$tools/d8" --release --lib "$platform" --min-api "$api" --output "$work" "$work"/classes/at/mat/farmerjoe/*.class

# Feste ZIP-Zeitstempel. Android lädt das unkomprimierte .so direkt aus dem APK.
entry=lib/arm64-v8a/libfarmerjoe.so
mkdir -p "$work/lib/arm64-v8a"
cp "$library" "$work/$entry"
(
    cd "$work"
    touch -t 200001010000 classes.dex "$entry"
    zip -q -0 -X base.apk classes.dex "$entry"
)
"$tools/zipalign" -P 16 4 "$work/base.apk" "$work/aligned.apk"

# Nur für die lokalen Testgeräte. Dieser Schlüssel bleibt über cargo clean hinweg erhalten.
key=android/.local/debug.keystore
if [[ ! -f "$key" ]]; then
    (umask 077; keytool -genkeypair -alias androiddebugkey -keystore "$key" \
        -storepass android -keypass android -keyalg RSA -keysize 3072 \
        -validity 10000 -dname "CN=Farmer Joe Local Debug")
fi
apk="$work/FarmerJoes.apk"
"$tools/apksigner" -J-enable-native-access=ALL-UNNAMED sign --ks "$key" --ks-pass pass:android --v4-signing-enabled false \
    --out "$apk" "$work/aligned.apk"
"$tools/apksigner" -J-enable-native-access=ALL-UNNAMED verify --verbose "$apk"
"$tools/zipalign" -c -P 16 4 "$apk"
unzip -p "$apk" "$entry" | cmp - "$library"
unzip -p "$apk" classes.dex | cmp - "$work/classes.dex"
info="$("$tools/aapt2" dump badging "$apk")"
for field in "package: name='at.mat.farmerjoe'" "minSdkVersion:'28'" "native-code: 'arm64-v8a'" \
    "launchable-activity: name='at.mat.farmerjoe.FarmerActivity'" \
    "uses-feature: name='android.hardware.vulkan.version' version='4194304'"; do
    grep -Fq "$field" <<<"$info" || fail "APK-Prüfung fehlgeschlagen: $field"
done
mv -f "$apk" dist/FarmerJoes.apk
printf 'Android ARM64 · %s · %s/dist/FarmerJoes.apk\n' "$version" "$PWD"
