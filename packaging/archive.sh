#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Packs a built binary into the release archive for its platform:
#
#   sh packaging/archive.sh path/to/cbb linux|darwin|freebsd|windows NAME OUTDIR
#
# writes OUTDIR/cbb-<os>-<NAME>.tar.gz, which holds cbb/ with
# the binary, LICENSE, THIRD_PARTY_NOTICES (the licenses of the Go modules and
# the copied code and Go itself that the binary is built from; it needs the
# go command) and
# packaging/ (the platform's installer and tmux; OpenWrt's beside Linux's). For
# Windows the binary is cbb.exe, with the windowless cbbw.exe beside it for
# the agent and, when it was built, the tray app cbb-desktop.exe (Linux's
# archive carries cbb-desktop the same way), and the archive is cbb-windows-<NAME>.zip, which
# Windows opens without other tools. The release workflow and CI both use
# it, so a wrong path fails on every pull request, not only at a release.
# cbb-helper (cbb-helper.exe), when it was built beside the binary, goes
# beside cbb, where the Rust cbb looks for it (docs/design.md, "The service
# and its helper"); so do cbb-forward and cbb-relay, the servers that cbb
# forward and cbb relay run, and on Linux cbb-push, the push service,
# cbb-bug, the receiver of bug reports, and cbb-digest, the collector. Each
# Go program packed adds its modules' notices.
# The binary is the Rust cbb. With RUST_NOTICES naming a file, the notices
# of the Rust cbb's crates (packaging/notices.sh TARGET) come first.
set -eu

if [ $# -ne 4 ]; then
	echo "usage: sh packaging/archive.sh BINARY linux|darwin|freebsd|windows NAME OUTDIR" >&2
	exit 2
fi
bin=$1 os=$2 name=$3 out=$4
root=$(cd "$(dirname "$0")/.." && pwd)
case $os in
linux) dir=linux ;;
darwin) dir=macos ;;
freebsd) dir=freebsd ;;
windows) dir=windows ;;
*)
	echo "archive.sh: unknown OS $os" >&2
	exit 2
	;;
esac
# modules lists the modules (path, version, folder) that the Go package in
# folder $1 is built from for this OS, without this repository's own.
modules() {
	(cd "$1" && GOOS=$os go list -deps \
		-f '{{with .Module}}{{if not .Main}}{{.Path}} {{.Version}} {{.Dir}}{{end}}{{end}}' .) |
		grep -v '^github.com/HunterEwok/cbb ' || true
}

# notices writes the license files of every module that the programs for
# this OS are built from (the tray app's too, when it is packed), and of the
# code copied into internal/third_party.
notices() {
	echo "CBB is free software under the GNU Affero General Public License v3.0"
	echo "only (LICENSE). It is built with the code below, under its own licenses."
	if [ -n "${RUST_NOTICES:-}" ]; then
		printf '\n================================================================\n'
		cat "$RUST_NOTICES"
	fi
	if [ -n "$goprograms" ]; then
		for program in $goprograms; do
			modules "$root/$program"
		done | sort -u | while read -r mod version moddir; do
			printf '\n================================================================\n%s %s\n' "$mod" "$version"
			license_files "$moddir"
		done
		printf '\n================================================================\n'
		printf 'The Go standard library and runtime, %s\n' "$(go env GOVERSION)"
		license_files "$(go env GOROOT)"
	fi
	for copied in "$root"/internal/third_party/*/; do
		printf '\n================================================================\n'
		printf 'internal/third_party/%s (copied; see its README.md)\n' "$(basename "$copied")"
		license_files "$copied"
	done
}

license_files() {
	for f in "$1"/LICENSE* "$1"/LICENCE* "$1"/COPYING* "$1"/NOTICE* "$1"/PATENTS*; do
		[ -f "$f" ] || continue
		printf -- '\n--- %s\n\n' "${f##*/}"
		cat "$f"
	done
}

# The tray app, when it was built beside the binary: for Windows, and for
# Linux on the architectures whose runners build it with GTK 4.
desktop=
case $os in
windows) [ ! -f "$(dirname "$bin")/cbb-desktop.exe" ] || desktop=$(dirname "$bin")/cbb-desktop.exe ;;
linux) [ ! -f "$(dirname "$bin")/cbb-desktop" ] || desktop=$(dirname "$bin")/cbb-desktop ;;
esac
# The Go helper, when it was built beside the binary.
helper=
exe=
[ "$os" != windows ] || exe=.exe
[ ! -f "$(dirname "$bin")/cbb-helper$exe" ] || helper=$(dirname "$bin")/cbb-helper$exe
# The servers, when they were built beside the binary.
servers=
for server in cbb-forward cbb-relay cbb-push cbb-bug cbb-digest; do
	[ ! -f "$(dirname "$bin")/$server$exe" ] || servers="$servers $server"
done
# The Go programs packed, by their folders, for their modules' notices.
goprograms=
[ -z "$helper" ] || goprograms="$goprograms cmd/cbb-helper"
for server in $servers; do
	[ ! -d "$root/cmd/$server" ] || goprograms="$goprograms cmd/$server"
done
[ -z "$desktop" ] || goprograms="$goprograms apps/desktop"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/cbb/packaging" "$out"
out=$(cd "$out" && pwd)
cp "$root/LICENSE" "$work/cbb/"
notices >"$work/cbb/THIRD_PARTY_NOTICES"
if [ "$os" = windows ]; then
	cp "$bin" "$work/cbb/cbb.exe"
	cp "$(dirname "$bin")/cbbw.exe" "$work/cbb/cbbw.exe"
	if [ -n "$helper" ]; then
		cp "$helper" "$work/cbb/cbb-helper.exe"
	fi
	for server in $servers; do
		cp "$(dirname "$bin")/$server.exe" "$work/cbb/$server.exe"
	done
	if [ -n "$desktop" ]; then
		cp "$desktop" "$work/cbb/cbb-desktop.exe"
	fi
	cp -R "$root/packaging/windows" "$root/packaging/l10n" "$work/cbb/packaging/"
	rm -f "$out/cbb-$os-$name.zip"
	(cd "$work" && zip -qrX "$out/cbb-$os-$name.zip" cbb)
	echo "$out/cbb-$os-$name.zip"
	exit 0
fi
cp "$bin" "$work/cbb/cbb"
if [ -n "$helper" ]; then
	cp "$helper" "$work/cbb/cbb-helper"
fi
for server in $servers; do
	cp "$(dirname "$bin")/$server" "$work/cbb/$server"
done
cp -R "$root/packaging/$dir" "$root/packaging/tmux" "$root/packaging/update.sh" "$root/packaging/pair.sh" \
	"$root/packaging/l10n.sh" "$root/packaging/l10n" "$work/cbb/packaging/"
if [ -n "$desktop" ]; then
	cp "$desktop" "$work/cbb/cbb-desktop"
	cp "$root/apps/desktop/icon.png" "$work/cbb/packaging/linux/cbb.png"
fi
# OpenWrt runs the Linux binary, with its own installer.
if [ "$os" = linux ]; then
	cp -R "$root/packaging/openwrt" "$work/cbb/packaging/"
fi
# No AppleDouble files from macOS tar; every file root's, not the uid of
# the computer that packs it.
if tar --version 2>/dev/null | grep -q 'GNU tar'; then
	owner="--owner=0 --group=0 --numeric-owner"
else
	owner="--uid 0 --gid 0"
fi
# shellcheck disable=SC2086 # $owner is several words
COPYFILE_DISABLE=1 tar $owner -czf "$out/cbb-$os-$name.tar.gz" -C "$work" cbb
echo "$out/cbb-$os-$name.tar.gz"
