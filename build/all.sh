#!/bin/bash
# Tum platformlar icin derleme betigi
# Kullanim: ./build/all.sh [test]
set -u
KOK="$(cd "$(dirname "$0")/.." && pwd)"
cd "$KOK" || exit 1

BASLA=$(date +%s)
echo "=============================================="
echo " CYBERWOLFDESK cok platformlu derleme"
echo " kok: $KOK"
echo "=============================================="

echo
echo "=== 1) CORE TESTLERI ==="
(cd core && cargo test --quiet 2>&1 | tail -8)

echo
echo "=== 2) LINUX ==="
(cd linux && cargo build --release 2>&1 | grep -E "^error" -A5 | head -20)
if [ -f linux/target/release/cwdesk ]; then
  echo "LINUX_OK=$(stat -c%s linux/target/release/cwdesk) bayt"
else
  echo "LINUX_HATA"
fi

echo
echo "=== 3) WINDOWS (cross) ==="
if command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
  rustup target add x86_64-pc-windows-gnu >/dev/null 2>&1
  (cd windows && cargo build --release --target x86_64-pc-windows-gnu 2>&1 | grep -E "^error" -A5 | head -20)
  if [ -f windows/target/x86_64-pc-windows-gnu/release/cwdesk.exe ]; then
    echo "WINDOWS_OK=$(stat -c%s windows/target/x86_64-pc-windows-gnu/release/cwdesk.exe) bayt"
  else
    echo "WINDOWS_HATA"
  fi
else
  echo "WINDOWS_ATLANDI (mingw yok: apt install gcc-mingw-w64-x86-64)"
fi

echo
echo "=== 4) ANDROID ==="
if [ -n "${ANDROID_NDK_HOME:-}" ] && command -v cargo-ndk >/dev/null 2>&1; then
  (cd android && cargo ndk -t arm64-v8a -o ./jniLibs build --release 2>&1 | tail -6)
  echo "ANDROID_TAMAM (jniLibs altinda .so)"
else
  echo "ANDROID_ATLANDI (ANDROID_NDK_HOME + cargo-ndk gerekir)"
fi

echo
echo "=== 5) MACOS ==="
if [ "$(uname -s)" = "Darwin" ]; then
  (cd macos && cargo build --release 2>&1 | grep -E "^error" -A5 | head -20)
  [ -f macos/target/release/cwdesk ] && echo "MACOS_OK=$(stat -f%z macos/target/release/cwdesk) bayt"
else
  echo "MACOS_ATLANDI (macOS gerekiyor - GitHub Actions macOS runner kullan)"
fi

echo
echo "=== 6) IOS ==="
if [ "$(uname -s)" = "Darwin" ] && command -v xcodebuild >/dev/null 2>&1; then
  echo "IOS_ICIN: ios/ klasorunde Xcode projesi + cargo lipo"
  (cd ios && rustup target add aarch64-apple-ios 2>/dev/null && cargo build --release --target aarch64-apple-ios 2>&1 | tail -4)
else
  echo "IOS_ATLANDI (macOS + Xcode gerekiyor)"
fi

echo
echo "=============================================="
echo " SURE: $(( $(date +%s) - BASLA )) sn"
echo "=============================================="
