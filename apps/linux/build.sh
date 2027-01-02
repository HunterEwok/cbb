#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Builds the Linux app for the installer, on a computer of the architecture it
# is for, and puts it into OUT with its crates' notices:
#
#   sh apps/linux/build.sh [--inside] OUT
#
# writes OUT/cbb-desktop and OUT/cbb-desktop-notices, which
# packaging/archive.sh packs. It needs GTK 4.14 and libadwaita 1.5 to build
# on (Debian and Ubuntu: libgtk-4-dev libadwaita-1-dev). --inside builds the
# app with the engine in it, for a sandbox without the service (docs/apps.md,
# "The Linux app"). CBB_VERSION names the version that this one tells.
set -eu

inside=
if [ "${1:-}" = --inside ]; then
	inside=yes
	shift
fi
if [ $# -ne 1 ]; then
	echo "usage: sh apps/linux/build.sh [--inside] OUT" >&2
	exit 2
fi
mkdir -p "$1"
out=$(cd "$1" && pwd)
set --
[ -z "$inside" ] || set -- --features inside
cd "$(dirname "$0")/../.."
target=$(rustc -vV | sed -n 's/^host: //p')
# The crates' sources are named from /cargo, as in packaging/build.sh.
remap="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
cargo build --locked --release --manifest-path apps/linux/Cargo.toml --target "$target" \
	--config "target.$target.rustflags=[\"$remap\"]" "$@" >&2
cp "apps/linux/target/$target/release/cbb-desktop" "$out/"
sh packaging/notices.sh "$target" cbb-desktop >"$out/cbb-desktop-notices"
