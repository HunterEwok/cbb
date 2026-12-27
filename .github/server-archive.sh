#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Builds the server cbb-mailbox for one target as a release does, checks that
# it carries no test hooks, and packs its archive:
#
#   server-archive.sh GOOS/GOARCH[/GOARM] OUTDIR [SIGN COMMAND...]
#
# SIGN COMMAND, a Mac's, gets the program's path as its last argument before
# it is packed. It prints the archive's name.
set -eu
[ $# -ge 2 ] || { echo "usage: server-archive.sh GOOS/GOARCH[/GOARM] OUTDIR [SIGN COMMAND...]" >&2; exit 2; }
target=$1 out=$2
shift 2
name=${target#*/}
case $name in arm/*) name=armv${name#arm/} ;; esac
dir=$(sh packaging/build.sh "$target" cbb-mailbox)
sh .github/hooks-marker.sh absent "$dir/cbb-mailbox" >&2
[ $# -eq 0 ] || "$@" "$dir/cbb-mailbox" >&2
notices=$(mktemp)
trap 'rm -f "$notices"' EXIT
triple=${dir%/release}
sh packaging/notices.sh "${triple##*/}" cbb-mailbox >"$notices"
RUST_NOTICES=$notices sh packaging/mailbox/archive.sh "$dir/cbb-mailbox" "${target%%/*}" "$name" "$out"
