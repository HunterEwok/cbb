#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Builds the project's own Flatpak of the Linux app (docs/flatpak.md):
#
#   sh packaging/flatpak/build.sh OUT
#
# writes OUT/tools.cbb.CBB.flatpak. It needs flatpak-builder and, from
# Flathub, the runtime, the SDK and the Rust extension that
# packaging/flatpak/tools.cbb.CBB.yml names; with --install-deps it gets those for
# this user. cargo fetches the crates first, and the build itself has no
# network. CBB_VERSION is the version that the app tells, "dev" by default.
set -eu

deps=
if [ "${1:-}" = --install-deps ]; then
	deps=--install-deps-from=flathub
	shift
fi
if [ $# -ne 1 ]; then
	echo "usage: sh packaging/flatpak/build.sh [--install-deps] OUT" >&2
	exit 2
fi
mkdir -p "$1"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")/../.."
id=tools.cbb.CBB
work=$(mktemp -d "$out/work.XXXXXX")
trap 'rm -rf "$work"' EXIT

mkdir "$work/source"
# What git has or would take; a file that is deleted and not yet committed is passed over.
git ls-files -z --cached --others --exclude-standard |
	tar --null -T - --ignore-failed-read -cf - | tar -xf - -C "$work/source"
(
	cd "$work/source"
	mkdir cargo
	cargo vendor --locked --versioned-dirs --manifest-path apps/linux/Cargo.toml cargo/vendor >cargo/config.toml
)
tar -cf "$work/source.tar" -C "$work/source" .
rm -rf "$work/source"
echo "${CBB_VERSION:-dev}" >"$work/version"
cp "packaging/flatpak/$id.yml" "$work/"

cd "$work"
flatpak-builder --user ${deps:+"$deps"} --disable-rofiles-fuse --force-clean --default-branch=stable --state-dir="$work/state" --repo="$work/repo" app "$id.yml"
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo "$work/repo" "$out/$id.flatpak" "$id" stable
echo "$out/$id.flatpak"
