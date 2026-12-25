#!/bin/sh
# Builds a signed, notarized dist/Clackski.dmg ready to publish.
#
# Once per Mac, save the notary credentials (it asks for an app-specific password):
#   xcrun notarytool store-credentials clackski-notary --team-id DVQ699VRWU
set -eu
cd "$(dirname "$0")/.."

profile=${NOTARY_PROFILE:-clackski-notary}
team=${TEAM_ID:-DVQ699VRWU}
# Fail now rather than after a long build if the credentials are missing.
xcrun notarytool history --keychain-profile "$profile" >/dev/null

sign_id=${SIGN_ID:-$(security find-identity -v -p codesigning |
    awk -v team="($team)" '/"Developer ID Application:/ && index($0, team) { print $2; exit }')}
[ -n "$sign_id" ] || { echo "no Developer ID Application certificate for team $team" >&2; exit 1; }
export SIGN_ID="$sign_id" RELEASE=1

notarize() {
    out=$(xcrun notarytool submit "$1" --keychain-profile "$profile" --wait)
    echo "$out"
    echo "$out" | grep -q 'status: Accepted' || {
        echo "Apple rejected $1. See: xcrun notarytool log <id> --keychain-profile $profile" >&2
        exit 1
    }
}

# The app is notarized and stapled first, so it opens offline once copied out.
./scripts/bundle.sh
ditto -c -k --keepParent dist/Clackski.app dist/Clackski.zip
notarize dist/Clackski.zip
rm dist/Clackski.zip
xcrun stapler staple dist/Clackski.app

SKIP_BUNDLE=1 ./scripts/dmg.sh
codesign --force --timestamp --sign "$sign_id" dist/Clackski.dmg
notarize dist/Clackski.dmg
xcrun stapler staple dist/Clackski.dmg

spctl --assess --type execute --verbose=2 dist/Clackski.app
spctl --assess --type open --context context:primary-signature --verbose=2 dist/Clackski.dmg
(cd dist && shasum -a 256 Clackski.dmg > SHA256SUMS && cat SHA256SUMS)
