#!/bin/sh
# Make eclipze.app from a built binary:
#   macos/bundle.sh target/release/eclipze 0.2.24 out [portable]
# With `portable`, the app keeps its data in a folder beside itself (see portable.txt).
# The app is signed ad hoc (there's no Developer ID), so macOS asks before its first
# launch: right-click it and pick Open, or run `xattr -dr com.apple.quarantine eclipze.app`.
set -e

bin=$1
version=$2
out=$3
kind=$4
[ -n "$bin" ] && [ -n "$version" ] && [ -n "$out" ] || { echo "usage: $0 <binary> <version> <out dir>"; exit 1; }
here=$(cd "$(dirname "$0")" && pwd)
# The Dock icon on Apple's grid (see make-icon.py), not the full-bleed one Windows and
# Linux use: that one shows a size bigger than the Dock's other icons.
icon="$here/../assets/icon/icon-macos.png"
app="$out/eclipze.app"

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/eclipze"
chmod 755 "$app/Contents/MacOS/eclipze"
# macOS wants numbers only: a nightly (0.2.34-nightly.20261110) shows as its base version.
sed "s/@VERSION@/${version%%-*}/g" "$here/Info.plist" > "$app/Contents/Info.plist"

# The Dock and Finder icon, at each size iconutil takes, up to 1024 px.
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
set=$tmp/eclipze.iconset
mkdir "$set"
for spec in 16:16x16 32:16x16@2x 32:32x32 64:32x32@2x 128:128x128 256:128x128@2x 256:256x256 512:256x256@2x 512:512x512 1024:512x512@2x; do
    sips -z "${spec%%:*}" "${spec%%:*}" "$icon" --out "$set/icon_${spec#*:}.png" >/dev/null
done
iconutil -c icns "$set" -o "$app/Contents/Resources/eclipze.icns"

# Before signing: the signature seals everything in Resources.
[ "$kind" = portable ] && cp "$here/portable.txt" "$app/Contents/Resources/portable.txt"

codesign --force --sign - "$app"
echo "Made $app"
