#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Checks that every processor an Android app's APK or bundle carries libraries
# for has the Rust core (libcbb_ffi.so) among them:
#   sh abis.sh FILE...
# A library of a dependency (JNA, Conscrypt, CameraX) brings its own folder for
# each processor it is built for; a store then offers the app to such a phone,
# and without the core there the app stops at its start. Run on the phone app's
# APKs and bundles, not on the Wear OS app's, which has no core.
set -eu

[ $# -gt 0 ] || {
	echo "usage: abis.sh FILE..." >&2
	exit 2
}
bad=0
for f in "$@"; do
	# An APK keeps them under lib/<abi>/, a bundle under base/lib/<abi>/.
	libs=$(unzip -Z1 "$f" | sed -n 's#^\(base/\)\{0,1\}lib/\([^/]*\)/\([^/]*\)$#\2 \3#p')
	abis=$(printf '%s\n' "$libs" | cut -d' ' -f1 | sort -u)
	[ -n "$abis" ] || {
		echo "abis.sh: $f has no native libraries" >&2
		bad=1
		continue
	}
	for abi in $abis; do
		if printf '%s\n' "$libs" | grep -qx "$abi libcbb_ffi.so"; then
			echo "$f: $abi has the core"
		else
			echo "abis.sh: $f: $abi has libraries but no libcbb_ffi.so" >&2
			bad=1
		fi
	done
done
exit $bad
