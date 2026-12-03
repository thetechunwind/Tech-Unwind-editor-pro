#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT_DIR"

TARGET="${1:-}"
APP_NAME="Tech Unwind Editor.app"
DIST_DIR="$ROOT_DIR/dist"
APP_DIR="$DIST_DIR/$APP_NAME"

if [[ -n "$TARGET" ]]; then
  echo "==> Building release binary for target: $TARGET"
  cargo build --release --target "$TARGET"
  BIN_PATH="$ROOT_DIR/target/$TARGET/release/tech-unwind-editor"
else
  echo "==> Building release binary for host target"
  cargo build --release
  BIN_PATH="$ROOT_DIR/target/release/tech-unwind-editor"
fi

echo "==> Assembling $APP_NAME"
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources/Audio" "$APP_DIR/Contents/Resources/images"

cp "$BIN_PATH" "$APP_DIR/Contents/MacOS/tech-unwind-editor"
chmod +x "$APP_DIR/Contents/MacOS/tech-unwind-editor"
cp "$ROOT_DIR/packaging/macos/Info.plist" "$APP_DIR/Contents/Info.plist"

# Bundle demo assets if present
if [[ -f "$ROOT_DIR/Audio/Nvidia_CEO_Stepdown_40s.wav" ]]; then
  cp "$ROOT_DIR/Audio/Nvidia_CEO_Stepdown_40s.wav" "$APP_DIR/Contents/Resources/Audio/"
fi
for img in 7.avif 3.png 4.webp 2.jpg 5.jpg 8.webp 9.jpg 14.jpg 13.avif 15.jpeg 16.webp; do
  if [[ -f "$ROOT_DIR/images/$img" ]]; then
    cp "$ROOT_DIR/images/$img" "$APP_DIR/Contents/Resources/images/"
  fi
done

# Optional bundled FFmpeg binary (explicit FFMPEG_BIN, local whisper_env imageio_ffmpeg, or PATH)
if [[ -z "${FFMPEG_BIN:-}" ]]; then
  for cand in "$ROOT_DIR"/whisper_env/lib/python*/site-packages/imageio_ffmpeg/binaries/ffmpeg*; do
    if [[ -f "$cand" ]]; then
      FFMPEG_BIN="$cand"
      break
    fi
  done
fi
if [[ -z "${FFMPEG_BIN:-}" ]] && command -v ffmpeg >/dev/null 2>&1; then
  FFMPEG_BIN="$(command -v ffmpeg)"
fi
if [[ -n "${FFMPEG_BIN:-}" && -f "${FFMPEG_BIN}" ]]; then
  echo "==> Bundling FFmpeg from $FFMPEG_BIN"
  cp "$FFMPEG_BIN" "$APP_DIR/Contents/Resources/ffmpeg"
  chmod +x "$APP_DIR/Contents/Resources/ffmpeg"
fi

# Generate AppIcon.icns from icon generator script or PNG if iconutil exists
if [[ -f "$ROOT_DIR/packaging/macos/AppIcon.icns" ]]; then
  cp "$ROOT_DIR/packaging/macos/AppIcon.icns" "$APP_DIR/Contents/Resources/AppIcon.icns"
elif command -v python3 >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
  ICONSET_DIR="$DIST_DIR/AppIcon.iconset"
  rm -rf "$ICONSET_DIR"
  mkdir -p "$ICONSET_DIR"
  python3 "$ROOT_DIR/packaging/macos/make_icon.py" "$ICONSET_DIR"
  iconutil -c icns "$ICONSET_DIR" -o "$APP_DIR/Contents/Resources/AppIcon.icns" || true
  rm -rf "$ICONSET_DIR"
fi

if command -v xattr >/dev/null 2>&1; then
  xattr -cr "$APP_DIR" || true
fi

if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "$APP_DIR" || true
fi

echo "✅ Built app bundle: $APP_DIR"
