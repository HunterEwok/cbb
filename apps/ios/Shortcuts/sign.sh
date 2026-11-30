#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
#
# Signs the Back Tap shortcut (CBB.plist) for import on any iPhone and puts
# it in the app (CBB/Resources/CBB.shortcut). iOS takes only signed
# shortcut files, and only the Shortcuts app on a Mac signed in to iCloud
# signs them; run it on such a Mac after changing CBB.plist, and commit
# the signed file.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out="$here/../CBB/Resources/CBB.shortcut"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
plutil -lint "$here/CBB.plist"
plutil -convert binary1 -o "$tmp/CBB.shortcut" "$here/CBB.plist"
shortcuts sign --mode anyone --input "$tmp/CBB.shortcut" --output "$out"
echo "signed: $out"
