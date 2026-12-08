#!/bin/sh
# macOS 用の TWellJR.app を作る: scripts/bundle-macos.sh  → dist/TWellJR.app
set -e
cd "$(dirname "$0")/.."
cargo build --release
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
APP=dist/TWellJR.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/twelljr "$APP/Contents/MacOS/TWellJR"
# ヘルプの「ReadMe」で開く (原版は実行ファイルの隣の ReadMe.txt)
cp README.md "$APP/Contents/Resources/ReadMe.txt"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>TWellJR</string>
  <key>CFBundleDisplayName</key><string>タイプウェル国語Ｒ</string>
  <key>CFBundleIdentifier</key><string>net.ebycow.twelljr-rs</string>
  <key>CFBundleExecutable</key><string>TWellJR</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
echo "built $APP"
