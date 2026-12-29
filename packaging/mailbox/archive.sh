#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Packs a built cbb-mailbox (packaging/build.sh GOOS/GOARCH cbb-mailbox) into
# the release archive for its platform:
#
#   RUST_NOTICES=FILE sh packaging/mailbox/archive.sh path/to/cbb-mailbox linux|darwin|freebsd NAME OUTDIR
#
# writes OUTDIR/cbb-mailbox-<os>-<NAME>.tar.gz, which holds cbb-mailbox/ with
# the program, LICENSE, THIRD_PARTY_NOTICES (FILE, which packaging/notices.sh
# TARGET cbb-mailbox writes) and packaging/ with the installer of every system
# it runs on (install.sh beside this file), and prints its name.
set -eu

if [ $# -ne 4 ]; then
	echo "usage: RUST_NOTICES=FILE sh packaging/mailbox/archive.sh BINARY linux|darwin|freebsd NAME OUTDIR" >&2
	exit 2
fi
bin=$1
root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$4"
archive=$(cd "$4" && pwd)/cbb-mailbox-$2-$3.tar.gz

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
to=$work/cbb-mailbox
mkdir -p "$to/packaging/macos" "$to/packaging/openwrt"
cp "$bin" "$to/cbb-mailbox"
cp "$root/LICENSE" "$to/"
cp "$RUST_NOTICES" "$to/THIRD_PARTY_NOTICES"
cp -R "$root/packaging/mailbox" "$root/packaging/l10n" "$root/packaging/l10n.sh" "$to/packaging/"
rm "$to/packaging/mailbox/archive.sh"
cp "$root/packaging/macos/account.sh" "$to/packaging/macos/"
cp "$root/packaging/openwrt/cbb.json" "$to/packaging/openwrt/"
# No AppleDouble files from macOS tar; every file root's, not the uid of
# the computer that packs it.
if tar --version 2>/dev/null | grep -q 'GNU tar'; then
	owner="--owner=0 --group=0 --numeric-owner"
else
	owner="--uid 0 --gid 0"
fi
# shellcheck disable=SC2086 # $owner is several words
COPYFILE_DISABLE=1 tar $owner -czf "$archive" -C "$work" cbb-mailbox
echo "$archive"
