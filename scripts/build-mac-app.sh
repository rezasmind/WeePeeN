#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_NAME="WeePeeN"
BUNDLE_ID="com.weepeen.app"
APP_DIR="$ROOT/dist/${APP_NAME}.app"
CONTENTS="$APP_DIR/Contents"
MACOS_DIR="$CONTENTS/MacOS"
RESOURCES_DIR="$CONTENTS/Resources"

echo "[1/4] Building Tailwind CSS v4 (Rust/UI styles)..."
(cd "$ROOT/apps/desktop" && npm run build:css)

echo "[2/4] Building release Rust binaries..."
(cd "$ROOT" && cargo build --release -p aether-tun -p aether-cli -p aether-vpn-desktop)

echo "[3/4] Assembling ${APP_NAME}.app bundle with AppIcon.icns + sing-box..."
if [[ -e "$APP_DIR" ]]; then
  APP_DIR="$(mktemp -d "$ROOT/dist/package.XXXXXX")/${APP_NAME}.app"
  CONTENTS="$APP_DIR/Contents"
  MACOS_DIR="$CONTENTS/MacOS"
  RESOURCES_DIR="$CONTENTS/Resources"
fi
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR"

cp "$ROOT/target/release/weepeen" "$MACOS_DIR/weepeen"
cp "$ROOT/target/release/aether-tun-helper" "$MACOS_DIR/weepeen-helper"
cp "$ROOT/target/release/aether-vpn-cli" "$MACOS_DIR/weepeen-cli"
chmod +x "$MACOS_DIR/weepeen" "$MACOS_DIR/weepeen-helper" "$MACOS_DIR/weepeen-cli"

PKG="$ROOT/target/packages"
mkdir -p "$PKG"
fetch() {
  local repo="$1" tag="$2" asset="$3" sha="$4"
  if [[ ! -f "$PKG/$asset" ]]; then
    curl -fL --retry 3 "https://github.com/$repo/releases/download/$tag/$asset" -o "$PKG/$asset"
  fi
  (cd "$PKG" && echo "$sha  $asset" | shasum -a 256 -c -)
}
fetch CluvexStudio/Aether v2.5.0 aether-macos-arm64.tar.gz 5fc34b2d784584434363870ed80532a73c075f9cb8408613cf664ebf42816158
fetch SagerNet/sing-box v1.14.10 sing-box-1.14.10-darwin-arm64.tar.gz 6a50c4b429911288d4a204d26d17030f113bd2158d0aa4493960baba52740675
tar -xzf "$PKG/aether-macos-arm64.tar.gz" -C "$MACOS_DIR" aether pt
tar -xzf "$PKG/aether-macos-arm64.tar.gz" -C "$RESOURCES_DIR" LICENSES
tar -xOf "$PKG/sing-box-1.14.10-darwin-arm64.tar.gz" sing-box-1.14.10-darwin-arm64/sing-box > "$MACOS_DIR/sing-box"
tar -xOf "$PKG/sing-box-1.14.10-darwin-arm64.tar.gz" sing-box-1.14.10-darwin-arm64/LICENSE > "$RESOURCES_DIR/LICENSES/sing-box.txt"
chmod +x "$MACOS_DIR/sing-box" "$MACOS_DIR/aether" "$MACOS_DIR/pt/"*
cp "$ROOT/apps/desktop/assets/mark.icns" "$RESOURCES_DIR/AppIcon.icns"

cat > "$CONTENTS/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleExecutable</key>
  <string>weepeen</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundleIdentifier</key>
  <string>${BUNDLE_ID}</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>${APP_NAME}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>0.5.0</string>
  <key>CFBundleVersion</key>
  <string>5</string>
  <key>LSMinimumSystemVersion</key>
  <string>13.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

echo "[4/4] Ad-hoc signing bundle..."
codesign --force --deep --sign - "$APP_DIR"
codesign --verify --deep --strict "$APP_DIR"

echo "Done: $APP_DIR"
