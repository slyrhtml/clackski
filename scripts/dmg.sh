#!/bin/sh
# Builds dist/Clackski.dmg, the drag-to-Applications installer.
set -eu
cd "$(dirname "$0")/.."

# release.sh sets SKIP_BUNDLE to package the app it has already notarized.
[ "${SKIP_BUNDLE:-}" = 1 ] || ./scripts/bundle.sh

stage=$(mktemp -d)
mount=$(mktemp -d)
trap 'hdiutil detach "$mount" -quiet 2>/dev/null || true; rm -rf "$stage" "$mount"' EXIT

cp -R dist/Clackski.app "$stage/"
ln -s /Applications "$stage/Applications"
cp assets/icon.icns "$stage/.VolumeIcon.icns"

# Built writable first, so the volume can be told to use its own icon.
rm -f dist/Clackski.dmg dist/rw.dmg
hdiutil create -quiet -volname Clackski -srcfolder "$stage" -fs HFS+ -format UDRW dist/rw.dmg
hdiutil attach -quiet -nobrowse -mountpoint "$mount" dist/rw.dmg
xcrun SetFile -a C "$mount"
hdiutil detach -quiet "$mount"
hdiutil convert -quiet dist/rw.dmg -format UDZO -o dist/Clackski.dmg
rm dist/rw.dmg

# The icon of the .dmg file itself. It stays on this Mac; downloads lose it.
swift -e 'import AppKit
let args = CommandLine.arguments
_ = NSWorkspace.shared.setIcon(NSImage(contentsOfFile: args[1]), forFile: args[2])' \
    "$PWD/assets/icon.icns" "$PWD/dist/Clackski.dmg"

echo "Built dist/Clackski.dmg"
