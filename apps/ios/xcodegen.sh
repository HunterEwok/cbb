#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Generates an Apple project (apps/ios or apps/macos) with XcodeGen pinned
# by version and SHA-256, and pins its Swift packages:
#
#   sh apps/ios/xcodegen.sh apps/ios
#
# XcodeGen comes from its GitHub release, checked against the SHA-256 below
# before it runs (CI and the release run it beside signing keys). Both
# projects take their remote packages only through the local CBBKit, and
# Xcode does not read a local package's Package.resolved: the kit's
# Package.resolved is copied into the generated project, and builds pass
# -disableAutomaticPackageResolution, so a build takes exactly the versions
# that file names, the ones the release's SBOM lists.
set -eu

# tools/pins says when a newer XcodeGen is out: change both lines, the
# SHA-256 that of the release's xcodegen.zip.
xcodegen_version=2.49.0
sum=ae5598b33a19ad1e23e775d6648f97375c3529c970905f489358a21055b65e53

if [ $# -ne 1 ]; then
	echo "usage: sh apps/ios/xcodegen.sh apps/ios|apps/macos" >&2
	exit 2
fi
root=$(cd "$(dirname "$0")/../.." && pwd)
dir=$(cd "$1" && pwd)
# A new private folder each time: nothing another user left in the
# temporary folder runs.
tmp=$(mktemp -d "${TMPDIR:-/tmp}/cbb-xcodegen.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
curl -fsSL --retry 3 -o "$tmp/xcodegen.zip" "https://github.com/yonaskolb/XcodeGen/releases/download/$xcodegen_version/xcodegen.zip"
echo "$sum  $tmp/xcodegen.zip" | shasum -a 256 -c - >/dev/null
unzip -q "$tmp/xcodegen.zip" -d "$tmp"
bin=$tmp/xcodegen/bin/xcodegen
(cd "$dir" && "$bin" generate)
for project in "$dir"/*.xcodeproj; do
	mkdir -p "$project/project.xcworkspace/xcshareddata/swiftpm"
	cp "$root/apps/ios/CBBKit/Package.resolved" "$project/project.xcworkspace/xcshareddata/swiftpm/Package.resolved"
done
