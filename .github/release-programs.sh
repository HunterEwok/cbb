#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# The programs a release target carries, one file name a line: the one
# list the release workflow builds and copies by, looks for the test
# hooks' line in (.github/hooks-marker.sh), and CI's builds of each target
# (.github/build-targets.sh, the rustmips job) build and check by, so that
# what a release names and what its build makes cannot part.
#
#   release-programs.sh rust|go|all|server GOOS GOARCH
#
# rust: the programs of packaging/build.sh's folder (cbb;
# cbbw.exe on Windows; the bug report receiver cbb-bug and the collector
# cbb-digest on Linux; cbb-owner-key, in Swift, on a Mac). go: the Go program beside cbb
# (cbb-helper), none on MIPS, where cbb runs alone. server: cbb-mailbox, which
# has an archive of its own (packaging/mailbox/archive.sh); none on Windows and
# MIPS.
set -eu
[ $# -eq 3 ] || { echo "usage: release-programs.sh rust|go|all|server GOOS GOARCH" >&2; exit 2; }
kind=$1 os=$2 arch=$3
exe=
[ "$os" != windows ] || exe=.exe
case $arch in
mips | mipsle) rust=cbb go= ;;
*)
	rust=cbb go=cbb-helper
	[ "$os" != windows ] || rust="cbb cbbw"
	# cbb-bug, the project's receiver of bug reports, and cbb-digest, its
	# collector, run on a Linux server.
	[ "$os" != linux ] || rust="cbb cbb-bug cbb-digest"
	# A Mac's owner key in the Secure Enclave (packaging/macos/owner-key.sh).
	[ "$os" != darwin ] || rust="cbb cbb-owner-key"
	;;
esac
case $kind in
server)
	case $os/$arch in windows/* | */mips*) list= ;; *) list=cbb-mailbox ;; esac
	exe=
	;;
rust) list=$rust ;;
go) list=$go ;;
all) list="$rust $go" ;;
*) echo "usage: release-programs.sh rust|go|all|server GOOS GOARCH" >&2; exit 2 ;;
esac
for p in $list; do
	echo "$p$exe"
done
