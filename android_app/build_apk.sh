#!/usr/bin/env bash
# Package libapp.so + assets into a signed debug APK.
# Requires: ANDROID_NDK_HOME (for the cdylib build), Android build-tools 35 and platform 35.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BT="${ANDROID_BUILD_TOOLS:-/tmp/android-tools/bt35/android-15}"
PLATFORM_JAR="${ANDROID_PLATFORM_JAR:-/tmp/android-tools/platform/android-35/android.jar}"
JDK_HOME="${JAVA_HOME:-/tmp/android-tools/jdk/amazon-corretto-21.0.13.1.2-linux-x64}"
AAPT2="${BT}/aapt2"
ZIPALIGN="${BT}/zipalign"
APKSIGNER="${BT}/apksigner"
LIB="${1:-${HERE}/libapp.so}"
OUT="${2:-${HERE}/amethyst.apk}"
KEYSTORE="${ANDROID_DEBUG_KEYSTORE:-${HOME}/.android/debug.keystore}"

export JAVA_HOME="$JDK_HOME"
export PATH="$JDK_HOME/bin:$PATH"

if [ ! -f "$KEYSTORE" ]; then
  mkdir -p "$(dirname "$KEYSTORE")"
  keytool -genkeypair -keystore "$KEYSTORE" -storepass android -keypass android \
    -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 \
    -dname "CN=Android Debug,O=Android,C=US" >/dev/null 2>&1
fi

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

if [ ! -f "$LIB" ]; then
  echo "building libapp.so for android-arm64 ..." >&2
  ( cd "$HERE" && blood build amethyst_android.android_main --emit cdylib --target android-arm64 -o "$LIB" )
fi

mkdir -p "$WORK/stage/lib/arm64-v8a"
cp "$LIB" "$WORK/stage/lib/arm64-v8a/libapp.so"

"$AAPT2" link \
  -o "$WORK/unsigned.apk" \
  -I "$PLATFORM_JAR" \
  --manifest "$HERE/AndroidManifest.xml" \
  -A "$HERE/assets" \
  -0 ttf -0 otf \
  --min-sdk-version 28 \
  --target-sdk-version 35 \
  --version-code 1 \
  --version-name 0.1.0

( cd "$WORK/stage" && zip -q -0 -r "$WORK/unsigned.apk" lib )

"$ZIPALIGN" -f 4 "$WORK/unsigned.apk" "$WORK/aligned.apk"

"$APKSIGNER" sign \
  --ks "$KEYSTORE" \
  --ks-key-alias androiddebugkey \
  --ks-pass pass:android \
  --key-pass pass:android \
  --out "$OUT" \
  "$WORK/aligned.apk"

"$APKSIGNER" verify --print-certs "$OUT" >/dev/null
echo "built $OUT"
