#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Builds and runs the Aurora app's tests on the computer (tests.pro), with
# desktop Qt 5 (qtdeclarative5-dev, qttools5-dev-tools, and the QML modules
# QtQuick 2 and QtQuick.Window 2) and the core built for the computer:
#   run.sh [LCOV]
# The phone as a Bluetooth keyboard is tried on a bus of the test's own, for
# which dbus-daemon is there.
# With LCOV, it builds with coverage and writes the lines of src/ that ran
# there, for tools/coverage's row cpp-aurora (docs/testing.md, "Coverage").
# It builds the core with cargo unless CBB_FFI_LIB names a libcbb_ffi.a.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../.." && pwd)
src=$root/apps/silica/src
out=${TMPDIR:-/tmp}/cbb-silica-test
rm -rf "$out"
mkdir -p "$out/translations"

lib=${CBB_FFI_LIB:-}
if [ -z "$lib" ]; then
	(cd "$root" && cargo build --locked -p cbb-ffi)
	lib=$root/target/debug/libcbb_ffi.a
fi

tools=$(pkg-config --variable=host_bins Qt5Core)
jobs=$(nproc 2>/dev/null || echo 2)
(cd "$out" && "$tools/qmake" "$here/tests.pro" "CBB_FFI_LIB=$lib" ${1:+CONFIG+=coverage} && make -s -j"$jobs")
for lang in en ru; do
	"$tools/lrelease" -silent -idbased "$root/apps/silica/translations/cbb-$lang.ts" -qm "$out/translations/cbb-$lang.qm"
done

# Each in its own folder, as the gcov files lie there. The walks are many, so
# they run in as many processes as there are processors; each test is an app of
# its own.
(cd "$out/units" && ./units)
(cd "$out/bluetooth" && ./bluetooth)
(cd "$out/pages" && ./pages)
cd "$out/walks"
./walks -functions | tr -d '()' >functions
i=0
pids=
while [ "$i" -lt "$jobs" ]; do
	# shellcheck disable=SC2046 # the names are words on purpose
	./walks $(awk -v n="$jobs" -v i="$i" 'NR % n == i' functions) >"$i.log" 2>&1 &
	pids="$pids $!"
	i=$((i + 1))
done
failed=0
for pid in $pids; do
	wait "$pid" || failed=1
done
cat ./*.log
[ "$failed" = 0 ] || { echo "run.sh: a walk failed" >&2; exit 1; }
# Every walk ran, and none is missing behind a process that ended early.
passed=$(cat ./*.log | sed -n 's/^PASS *: SilicaTest::\([A-Za-z]*\)(.*/\1/p' | sort -u | grep -cv '^\(init\|cleanup\)TestCase$')
[ "$passed" = "$(wc -l <functions)" ] || { echo "run.sh: $passed of $(wc -l <functions) walks ran" >&2; exit 1; }

if [ $# -ge 1 ]; then
	# src/api is written by api/gen.sh, not by hand.
	gcovr --root "$root" --filter "$src/" --exclude "$out/" --exclude "$src/api/" --lcov "$1" "$out"
	# The paths from the repository's root, as the other rows name them.
	sed -i "s|^SF:$root/|SF:|" "$1"
	echo "run.sh: the coverage of src/ is in $1"
fi
