#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Builds the Linux app with the engine in it and installs it with its entry
# for the menu, its icon, its description for the stores and the licenses. It
# runs inside flatpak-builder (docs/flatpak.md), from the root of the sources:
#
#   sh packaging/flatpak/install.sh
#
# FLATPAK_DEST, which flatpak-builder sets, is where it installs to. With the
# crates in cargo/vendor, as flatpak-cargo-generator and build.sh lay them
# out, cargo needs no network. CBB_VERSION is the version that the app tells,
# by default the newest release in the description.
set -eu

dest=${FLATPAK_DEST:?flatpak-builder sets it}
cd "$(dirname "$0")/../.."
id=tools.cbb.CBB
about=packaging/linux/$id.metainfo.xml
if [ -z "${CBB_VERSION:-}" ]; then
	CBB_VERSION=$(sed -n 's/.*<release version="\([^"]*\)".*/\1/p' "$about" | head -n 1)
fi
export CBB_VERSION
if [ -d cargo/vendor ]; then
	export CARGO_HOME="$PWD/cargo" CARGO_NET_OFFLINE=true
fi

built=$(mktemp -d)
trap 'rm -rf "$built"' EXIT
sh apps/linux/build.sh --inside "$built"
install -Dm0755 "$built/cbb-desktop" "$dest/bin/cbb-desktop"
install -Dm0644 "packaging/linux/$id.desktop" "$dest/share/applications/$id.desktop"
desktop-file-edit --set-key=Exec --set-value='cbb-desktop %u' "$dest/share/applications/$id.desktop"
install -Dm0644 apps/linux/cbb.png "$dest/share/icons/hicolor/256x256/apps/$id.png"
install -Dm0644 "$about" "$dest/share/metainfo/$id.metainfo.xml"
install -Dm0644 LICENSE "$dest/share/licenses/$id/LICENSE"
install -Dm0644 "$built/cbb-desktop-notices" "$dest/share/licenses/$id/THIRD_PARTY_NOTICES"
