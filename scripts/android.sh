#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tools="${ANDROID_HOME:?Set ANDROID_HOME}/build-tools/35.0.1"
api="$ANDROID_HOME/platforms/android-35/android.jar"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
mkdir -p "$out"/{gen,classes} build
"$tools/aapt2" compile --dir android/res -o "$out/resources.zip"
"$tools/aapt2" link -I "$api" --manifest android/AndroidManifest.xml --java "$out/gen" \
    -o "$out/app.apk" "$out/resources.zip"
javac -encoding UTF-8 -source 8 -target 8 -bootclasspath "$api:$tools/core-lambda-stubs.jar" \
    -d "$out/classes" {core,android}/src/tr/taigalabs/cloud/*.java "$out"/gen/tr/taigalabs/cloud/debug/R.java
jar cf "$out/code.jar" -C "$out/classes" .
"$tools/d8" --min-api 26 --lib "$api" --output "$out" "$out/code.jar"
(cd "$out" && zip -q app.apk classes.dex)
"$tools/zipalign" -f 4 "$out/app.apk" "$out/aligned.apk"
# Ephemeral debug identity only. Never use for release or in-place upgrades.
export TSC_DEBUG_PASS
TSC_DEBUG_PASS=$(openssl rand -hex 20)
keytool -genkeypair -keystore "$out/debug.p12" -storepass:env TSC_DEBUG_PASS \
    -alias debug -keyalg RSA -keysize 3072 -validity 365 -dname "CN=TaigaLabs Local Debug"
"$tools/apksigner" sign --ks "$out/debug.p12" --ks-pass env:TSC_DEBUG_PASS \
    --out "$out/signed.apk" "$out/aligned.apk"
"$tools/apksigner" verify --verbose "$out/signed.apk"
"$tools/aapt" dump badging "$out/signed.apk" > "$out/report"
grep "^launchable-activity: name='tr.taigalabs.cloud.MainActivity'" "$out/report"
if grep '^uses-permission' "$out/report"; then exit 1; fi
cp "$out/signed.apk" build/TaigaSystemCloud-debug.apk
(cd build && sha256sum TaigaSystemCloud-debug.apk > TaigaSystemCloud-debug.apk.sha256)
