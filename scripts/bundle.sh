#!/bin/sh
# Builds dist/Clackski.app. Pass --install to also copy it to /Applications.
set -eu
cd "$(dirname "$0")/.."

cargo build --release

app=dist/Clackski.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/clackski "$app/Contents/MacOS/clackski"
cp LICENSE THIRD-PARTY-LICENSES.txt assets/sounds/LICENSE-kbsim.md assets/sounds/LICENSE-mechvibes.txt assets/sounds/CREDITS.txt assets/icon.icns "$app/Contents/Resources/"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>Clackski</string>
    <key>CFBundleIdentifier</key><string>com.clackski.app</string>
    <key>CFBundleExecutable</key><string>clackski</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleIconFile</key><string>icon</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

# Signing with a real identity keeps the Input Monitoring permission across
# rebuilds. Override with SIGN_ID=..., or SIGN_ID=- for an ad-hoc signature.
sign_id=${SIGN_ID:-$(security find-identity -v -p codesigning |
    awk '/"Developer ID Application:|"Apple Development:/ { print $2; exit }')}
if [ "${RELEASE:-}" = 1 ]; then
    # Notarization requires the hardened runtime and Apple's timestamp.
    codesign --force --options runtime --timestamp --sign "${sign_id:?no signing identity}" "$app"
else
    codesign --force --timestamp=none --sign "${sign_id:--}" "$app"
fi

if [ "${1:-}" = "--install" ]; then
    rm -rf /Applications/Clackski.app
    cp -R "$app" /Applications/
    echo "Installed /Applications/Clackski.app"
else
    echo "Built $app"
fi
