#!/usr/bin/env bash
# Builds an OpenRB-338 APK for 64-bit ARM Android phones (Android 8.0 or newer),
# with the Android SDK's own tools only (aapt2, zipalign, apksigner) and the NDK's compiler.
# Needs the environment of android-env.sh (JAVA_HOME, ANDROID_HOME, ANDROID_NDK_ROOT, the
# CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER and CC/AR variables).
#   scripts/android-apk.sh            -> target/android/Afterbirth-KM41-public.apk
#       the one that may be published: one song (the default song), no mods, package
#       app.afterbirth.km41, signed with the release key ($AFTERBIRTH_KEYSTORE, default
#       ~/keys/afterbirth/release.keystore, its password in the file beside it, release.pass)
#   scripts/android-apk.sh --bundled  -> target/android/Afterbirth-KM41.apk
#       private, for friends: the demo songs and 3 mods inside, package local.openrb338,
#       debug-signed
set -euo pipefail
cd "$(dirname "$0")/.."
: "${ANDROID_HOME:?source android-env.sh first}" "${ANDROID_NDK_ROOT:?}"
BT="$ANDROID_HOME/build-tools/36.0.0"
JAR="$ANDROID_HOME/platforms/android-35/android.jar"
NDK_BIN="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin"
TARGET=aarch64-linux-android
OUT=target/android
VERSION="$(git describe --always --dirty 2>/dev/null || echo dev)"

FEATURES=() APK="$OUT/Afterbirth-KM41-public.apk" PACKAGE=(--rename-manifest-package app.afterbirth.km41)
case "${1:-}" in
    --bundled) FEATURES=(--features bundled) APK="$OUT/Afterbirth-KM41.apk" PACKAGE=() ;;
    "") ;;
    *) echo "usage: $0 [--bundled]" >&2; exit 2 ;;
esac
RELEASE_KEY="${AFTERBIRTH_KEYSTORE:-$HOME/keys/afterbirth/release.keystore}"
if [ ${#FEATURES[@]} -eq 0 ] && [ ! -f "$RELEASE_KEY" ]; then
    echo "the release key $RELEASE_KEY is missing: the public build is signed with it" >&2
    exit 1
fi

cargo build -p orb-android --target "$TARGET" --release "${FEATURES[@]}"

rm -rf "$OUT/stage" && mkdir -p "$OUT/stage/lib/arm64-v8a"
"$NDK_BIN/llvm-strip" --strip-unneeded -o "$OUT/stage/lib/arm64-v8a/liborb_android.so" \
    "target/$TARGET/release/liborb_android.so"

# the launcher icon (crates/orb-android/android/res, rendered by `ui-art android-icon`)
"$BT/aapt2" compile --dir crates/orb-android/android/res -o "$OUT/stage/res.zip"
"$BT/aapt2" link -o "$OUT/stage/base.apk" -I "$JAR" \
    --manifest crates/orb-android/android/AndroidManifest.xml "$OUT/stage/res.zip" \
    --min-sdk-version 26 --target-sdk-version 35 \
    --version-code 1 --version-name "$VERSION" "${PACKAGE[@]}"
(cd "$OUT/stage" && "$BT/aapt" add base.apk lib/arm64-v8a/liborb_android.so >/dev/null)
"$BT/zipalign" -f -P 16 4 "$OUT/stage/base.apk" "$OUT/stage/aligned.apk"

if [ ${#FEATURES[@]} -eq 0 ]; then
    # The release key: an update installs only if it is signed with the same key, so the key
    # lives outside the repository and the build folder. Losing it means no more updates.
    "$BT/apksigner" sign --ks "$RELEASE_KEY" --ks-pass "file:${RELEASE_KEY%.keystore}.pass" \
        --out "$APK" "$OUT/stage/aligned.apk"
else
    # The debug key: made once, kept beside the build (an update must be signed with the same
    # key).
    KEY="$OUT/debug.keystore"
    if [ ! -f "$KEY" ]; then
        keytool -genkeypair -keystore "$KEY" -storepass android -keypass android -alias debug \
            -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=OpenRB-338 debug" >/dev/null 2>&1
    fi
    "$BT/apksigner" sign --ks "$KEY" --ks-pass pass:android --key-pass pass:android \
        --out "$APK" "$OUT/stage/aligned.apk"
fi
"$BT/apksigner" verify "$APK"
ls -l "$APK"
