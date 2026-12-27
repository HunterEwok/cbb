#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Writes the notes of a release to standard output:
#
#   sh packaging/release-notes.sh v1.2.3 dist/get.sh
#
# what Connect Beyond Borders is, the version's section of CHANGELOG.md, how to install
# it with get.sh pinned by its SHA-256 (the second argument is the get.sh
# the release carries, which release-sign publish checks against the signed
# release.json), how to verify the files, where the source and the license are, and
# where to report problems. The release workflow publishes them; GitHub
# appends the list of merged pull requests.
set -eu

if [ $# -ne 2 ]; then
	echo "usage: sh packaging/release-notes.sh vX.Y.Z GET.SH" >&2
	exit 2
fi
tag=$1
if command -v sha256sum >/dev/null; then
	getsh=$(sha256sum <"$2" | cut -d' ' -f1)
else
	getsh=$(shasum -a 256 <"$2" | cut -d' ' -f1)
fi
version=${tag#v}
root=$(cd "$(dirname "$0")/.." && pwd)
repo=https://github.com/HunterEwok/cbb

# The version's section, without its heading, up to the next one. A
# pre-release (v1.2.3-rc.1) without a section of its own takes Unreleased: the
# changes since the last release, which the release pull request moves under
# its version.
section=$version
case $version in
*-*) grep -q "^## \[$version\]" "$root/CHANGELOG.md" || section=Unreleased ;;
esac
changes=$(awk -v v="$section" '
	index($0, "## [" v "]") == 1 { on = 1; next }
	on && /^## \[/ { exit }
	on && /^\[[^]]*\]: / { next } # the link definitions at the end of the file
	on { print }
' "$root/CHANGELOG.md" |
	# Links relative to the repository point at this tag on the release page.
	sed "s#](\([^h#)][^)]*\))#]($repo/blob/$tag/\1)#g")
if [ -z "$(printf '%s' "$changes" | tr -d '[:space:]')" ]; then
	echo "release-notes.sh: CHANGELOG.md has no section for $version" >&2
	exit 1
fi
# GitHub takes at most 125,000 characters for a release's notes, and its
# list of merged pull requests comes on top of these. A section longer than
# 60,000 gives only its opening summary, the text before its first "###",
# and points at the whole section in CHANGELOG.md; the notes then stay under
# 90,000 (ci.yml checks it), leaving the rest for GitHub's list.
if [ "$(printf '%s' "$changes" | wc -m)" -gt 60000 ]; then
	changes="$(printf '%s\n' "$changes" | awk '/^### /{exit} {print}')

The changes are too many for this page: all of them are in [CHANGELOG.md]($repo/blob/$tag/CHANGELOG.md), under ${section}."
fi

cat <<NOTES
Connect Beyond Borders is one clipboard for your Apple devices and every Linux machine on the local network: copy on one device, paste on another. It works only on the local network, with
no cloud, accounts or telemetry, and all traffic is end-to-end encrypted between paired
devices.

## What's changed in $version
$changes

## Install

**Linux** with systemd (x86-64, ARM64, ARMv7, ARMv6), **macOS** and **FreeBSD**: the installer,
checked against its SHA-256 before it runs (on macOS, \`shasum -a 256 -c -\` instead of
\`sha256sum -c -\`):

\`\`\`sh
curl -fsSLo get.sh $repo/releases/download/$tag/get.sh
echo "$getsh  get.sh" | sha256sum -c - && sudo CBB_VERSION=$tag sh get.sh
\`\`\`

\`get.sh\` downloads the archive for the machine, checks it against \`SHA256SUMS\` and the
release's signatures, installs the service and, when the firewall is on, allows CBB's ports
from the local network only. The SHA-256 above is the one the signed \`release.json\` gives
for \`get.sh\`.

Or with Homebrew, on macOS or Linux (x86-64, ARM64): \`brew install hunterewok/tap/cbb\`,
then the command it prints to start the service.

**Android** 10 or later: open \`cbb-$version.apk\` on the phone and allow the
install. The app makes its own group and adds the computers by their \`cbb pair\` QR code.
For a Wear OS 3 watch paired with that phone, install \`cbb-wear-$version.apk\` on
the watch (with \`adb install\` over the watch's wireless debugging).

**Small Linux devices** (a router, a Raspberry Pi Zero) take the same installer; \`--no-helper\`
leaves out \`cbb-helper\`, which such a device without a desktop or Bluetooth needs none of:

\`\`\`sh
curl -fsSLo get.sh $repo/releases/download/$tag/get.sh
echo "$getsh  get.sh" | sha256sum -c - && sudo CBB_VERSION=$tag sh get.sh --no-helper
\`\`\`

Then follow the [quick start]($repo/blob/$tag/docs/guide/quickstart.md): \`sudo cbb pair\` on each
computer, and the phone app scans its QR code. Without the app, \`cbb new\` on the first computer
makes the group ([without the app]($repo/blob/$tag/docs/guide/without-app.md)).

## Verify the downloads

Every file is listed in \`SHA256SUMS\` and has a build provenance attestation, signed with
Sigstore, that ties it to this repository, this tag and the GitHub Actions run that built
it:

\`\`\`sh
sha256sum --ignore-missing -c SHA256SUMS            # macOS: shasum -a 256 -c SHA256SUMS
gh attestation verify cbb-linux-arm64.tar.gz --repo HunterEwok/cbb
\`\`\`

## Files

| File | For |
|------|-----|
| \`cbb-linux-amd64.tar.gz\` | Linux, x86-64 |
| \`cbb-linux-arm64.tar.gz\` | Linux, ARM64 (Raspberry Pi 3, 4, 5 with a 64-bit system) |
| \`cbb-linux-armv7.tar.gz\` | Linux, ARMv7 (Raspberry Pi 2, 3, 4 with a 32-bit system) |
| \`cbb-linux-armv6.tar.gz\` | Linux, ARMv6 (Raspberry Pi Zero W, 1) |
| \`cbb-linux-mips.tar.gz\` | Linux, MIPS, soft float (OpenWrt routers), without \`cbb-helper\`; syncs on the local network only for now |
| \`cbb-linux-mipsle.tar.gz\` | Linux, little-endian MIPS, the same |
| \`cbb-darwin-arm64.tar.gz\` | macOS, Apple silicon |
| \`cbb-darwin-amd64.tar.gz\` | macOS, Intel |
| \`cbb-mailbox-linux-*.tar.gz\`, \`cbb-mailbox-darwin-*.tar.gz\`, \`cbb-mailbox-freebsd-*.tar.gz\` | [a server of your own]($repo/blob/$tag/docs/admin/server.md), which \`get.sh --server\` installs |
| \`cbb-windows-amd64.zip\` | Windows 10 (1809 or later) and 11, x86-64 |
| \`cbb-windows-arm64.zip\` | Windows 10 (1809 or later) and 11, ARM64 |
| \`cbb-$version.apk\` | Android 10 and later, signed with the project's release key |
| \`cbb-wear-$version.apk\` | Wear OS 3 and later, through the paired Android phone, signed with the same key |
| \`cbb-fdroid-$version.apk\` | the F-Droid build: no Wear OS watch, updated by F-Droid, signed with the same key |
| \`cbb-rustore-aurora-$version-32bit.rpm\` | Aurora OS 5 on 32-bit ARM (armv7hl), for RuStore or a phone, signed with the developer certificate |
| \`cbb-rustore-aurora-$version-64bit.rpm\` | Aurora OS 5 on 64-bit ARM (aarch64), the same |
| \`cbb-sailfish-$version-armv7hl.rpm\` | Sailfish OS 4.6 and later on 32-bit ARM, unsigned, as Jolla's store and OpenRepos take it |
| \`cbb-sailfish-$version-aarch64.rpm\` | Sailfish OS 4.6 and later on 64-bit ARM, the same |
| \`get.sh\` | the installer for Linux, OpenWrt, macOS and FreeBSD |
| \`get.ps1\` | the Windows installer |
| \`SHA256SUMS\` | SHA-256 checksums of all of the above |

Each archive holds \`cbb/\`: the program, \`LICENSE\`, \`THIRD_PARTY_NOTICES\` with
the licenses of the code it is built from, and \`packaging/\` with the installer for its
system, and \`cbb-helper\` beside the program on every architecture but MIPS.

## Source and license

Connect Beyond Borders is free software under the [GNU Affero General Public License, version 3
only]($repo/blob/$tag/LICENSE). The complete source of this release is the tag
[\`$tag\`]($repo/tree/$tag) and the source archives below, from which these files are built
by [the release workflow]($repo/blob/$tag/.github/workflows/release.yml).

## Problems and security

Report bugs as [issues]($repo/issues). Report vulnerabilities privately, as
[SECURITY.md]($repo/blob/$tag/SECURITY.md) explains, never in a public issue.

The full list of changes is in [CHANGELOG.md]($repo/blob/$tag/CHANGELOG.md).
NOTES
