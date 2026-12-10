#!/bin/sh
# アプリのアイコンとファビコンを SVG から作る: scripts/make-icons.sh
#   src-tauri/icons/source/app.svg   64px 以上 (原版 TWellJR.exe のアイコンをもとにした絵)
#   src-tauri/icons/source/small.svg 24〜48px 用の簡略版
#   src-tauri/icons/source/tiny.svg  16px 用
# → src-tauri/icons/ (Tauri 版) と ui/public/ (Web 版のファビコン)
# 要るもの: npm の依存 (tauri icon で SVG を描く)、ImageMagick (magick)、macOS の iconutil
set -e
cd "$(dirname "$0")/.."
SRC=src-tauri/icons/source
OUT=src-tauri/icons
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# PNG を描く: render <svg> <サイズ...>  → $TMP/<svg の名前>/<n>x<n>.png
render() {
  name=$(basename "$1" .svg); svg=$1; shift
  sizes=$(echo "$@" | tr ' ' ',')
  npx tauri icon "$svg" -o "$TMP/$name" -p "$sizes" >/dev/null
}
render $SRC/app.svg 64 128 256 512 1024
render $SRC/small.svg 24 32 48
render $SRC/tiny.svg 16
png() { echo "$TMP/$1/$2x$2.png"; }

# Tauri 版 (tauri.conf.json の bundle.icon)
cp "$(png small 32)" $OUT/32x32.png
cp "$(png app 128)" $OUT/128x128.png
cp "$(png app 256)" $OUT/128x128@2x.png
cp "$(png app 512)" $OUT/icon.png
magick "$(png tiny 16)" "$(png small 24)" "$(png small 32)" "$(png small 48)" \
  "$(png app 64)" "$(png app 256)" $OUT/icon.ico

SET=$TMP/icon.iconset
mkdir -p "$SET"
cp "$(png tiny 16)" "$SET/icon_16x16.png"
cp "$(png small 32)" "$SET/icon_16x16@2x.png"
cp "$(png small 32)" "$SET/icon_32x32.png"
cp "$(png app 64)" "$SET/icon_32x32@2x.png"
cp "$(png app 128)" "$SET/icon_128x128.png"
cp "$(png app 256)" "$SET/icon_128x128@2x.png"
cp "$(png app 256)" "$SET/icon_256x256.png"
cp "$(png app 512)" "$SET/icon_256x256@2x.png"
cp "$(png app 512)" "$SET/icon_512x512.png"
cp "$(png app 1024)" "$SET/icon_512x512@2x.png"
iconutil -c icns "$SET" -o $OUT/icon.icns

# Web 版のファビコン (ui/index.html から読む)
mkdir -p ui/public
cp $SRC/small.svg ui/public/favicon.svg
magick "$(png tiny 16)" "$(png small 32)" "$(png small 48)" ui/public/favicon.ico
# ホーム画面用は角を丸めずに塗りつぶす (iOS が自分で角を丸める)
render_touch() {
  sed -e 's|<g filter="url(#drop)">|<g>|' \
      -e 's|<svg \(.*\) viewBox="0 0 1024 1024">|<svg \1 viewBox="100 100 824 824">|' \
      -e 's|rx="186"||g' $SRC/app.svg > "$TMP/touch.svg"
  npx tauri icon "$TMP/touch.svg" -o "$TMP/touch" -p 180 >/dev/null
  cp "$TMP/touch/180x180.png" ui/public/apple-touch-icon.png
}
render_touch
echo "made $OUT/{32x32,128x128,128x128@2x,icon}.png icon.ico icon.icns, ui/public/{favicon.svg,favicon.ico,apple-touch-icon.png}"
