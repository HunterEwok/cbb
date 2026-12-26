#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Builds cbb-owner-key, the program beside cbb that keeps the owner key of a
# group in a Mac's Secure Enclave (apps/macos/OwnerKey), into the folder OUT:
#
#   sh packaging/macos/owner-key.sh arm64|x86_64 OUT
#
# packaging/build.sh runs it after cbb. It needs Xcode with the SDK of
# macOS 26, which has such keys first; without it there is no such program,
# this says so, and cbb keeps the owner key sealed. The program runs on
# macOS 14 too, where it says that the system makes no such keys. CBB_VERSION,
# when set, is the version it prints.
set -eu

if [ $# -ne 2 ]; then
	echo "usage: sh packaging/macos/owner-key.sh arm64|x86_64 OUT" >&2
	exit 2
fi
arch=$1
mkdir -p "$2"
out=$(cd "$2" && pwd)
cd "$(dirname "$0")/../.."
# None is left from an earlier build.
rm -f "$out/cbb-owner-key"
sdk=$(xcrun --sdk macosx --show-sdk-version 2>/dev/null) || sdk=0
if [ "${sdk%%.*}" -lt 26 ]; then
	echo "owner-key.sh: the SDK of macOS 26 is not here (found: $sdk); no cbb-owner-key" >&2
	exit 0
fi
version=${CBB_VERSION:-dev}
case $version in
*[!0-9A-Za-z.+-]*)
	echo "owner-key.sh: a version is digits, letters, dots, pluses and dashes, not $version" >&2
	exit 2
	;;
esac
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
echo "let version = \"$version\"" >"$work/Version.swift"
# No path of this computer goes into the program.
xcrun --sdk macosx swiftc -O -swift-version 5 -warnings-as-errors -module-name OwnerKey \
	-target "$arch-apple-macos14.0" -file-prefix-map "$PWD=." -file-prefix-map "$work=." \
	apps/ios/CBBKit/Sources/CBBKit/ChipOwnerKey.swift apps/macos/OwnerKey/OwnerKeyProgram.swift \
	apps/macos/OwnerKey/main.swift "$work/Version.swift" -o "$out/cbb-owner-key"
strip -S -x "$out/cbb-owner-key"
