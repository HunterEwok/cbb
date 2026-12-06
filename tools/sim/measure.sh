#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Measures what the group simulator reaches: builds cbb-core's tests with
# coverage (nightly, branches too), runs the given sets of runs and prints,
# for each file of the core's group rules (records, copies, join,
# commands), its lines, regions and branches, then the simulator's
# counters of rare events summed over the runs (docs/testing.md, "The
# simulation").
#
#   sh tools/sim/measure.sh OUT SET...
#   sh tools/sim/measure.sh OUT report     the table again from OUT
#
# Each SET is NAME:FIRST:COUNT[:VAR=VALUE,...] for seeds, as seeds.sh
# takes them (plain:0:1000, small:0:1000:SIM_SMALL=1), NAME:bytes:PATH
# for the schedules of a file or folder in one process
# (kept:bytes:core/fuzz/kept/sim), or NAME:each:DIR for one process per
# schedule of DIR. With SPLIT=1 each process also gets its own export in
# OUT/cases, for the rules page.
# The runs go 100 seeds to a process, JOBS (the cores by default) at once.
# OUT gets each run's output, the merged profile OUT/sim.profdata, the
# table OUT/table.txt and llvm-cov's export OUT/coverage.json, which
# `go run ./tools/simcov rules` reads. The build stays in
# ${COV_TARGET:-/tmp/cbb-simcov}, so a second run builds only what changed.
set -eu

[ $# -ge 2 ] || {
	echo "usage: sh tools/sim/measure.sh OUT NAME:FIRST:COUNT[:VAR=VALUE,...]|NAME:bytes:PATH..." >&2
	exit 2
}
out=$1
shift
top=$(git rev-parse --show-toplevel)
target=${COV_TARGET:-/tmp/cbb-simcov}
jobs=${JOBS:-$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)}
mkdir -p "$out/prof" "$out/runs"
out=$(cd "$out" && pwd)

tools=$(rustc +nightly --print sysroot)/lib/rustlib/$(rustc +nightly -vV | sed -n 's/^host: //p')/bin
[ -x "$tools/llvm-cov" ] || rustup component add --toolchain nightly llvm-tools

cd "$top"
# Only the core is measured, so only the core is instrumented
# (rustc-sancov.sh's reason: SHA-256 under SLH-DSA would take most of the
# time); --cfg coverage goes to every crate, as cargo llvm-cov sets it.
# A build script that links the core writes a profile too: into the build
# directory, not the repository.
CARGO_TARGET_DIR=$target RUSTFLAGS="--cfg coverage" RUSTC_WRAPPER="$top/tools/sim/rustc-coverage.sh" \
	LLVM_PROFILE_FILE="$target/build-%p-%m.profraw" cargo +nightly test --locked --release -p cbb-core --lib --no-run 2>"$out/build.txt" || {
	cat "$out/build.txt" >&2
	exit 1
}
bin=$(sed -n 's/^ *Executable unittests src\/lib.rs (\(.*\))$/\1/p' "$out/build.txt" | tail -n 1)
[ -x "$bin" ] || { echo "coverage: no test binary in $out/build.txt" >&2; exit 1; }

if [ "$1" = report ]; then
	# Only the table again, from the profile and the runs' outputs in OUT.
	set --
	seconds=$(sed -n 's/^wall time: \([0-9]*\) s.*/\1/p' "$out/table.txt" 2>/dev/null || echo 0)
else
list=$out/.runs
: >"$list"
for set in "$@"; do
	name=$(echo "$set" | cut -d: -f1)
	first=$(echo "$set" | cut -d: -f2)
	if [ "$first" = each ]; then
		dir=$(cd "$(echo "$set" | cut -d: -f3-)" && pwd)
		for f in "$dir"/*; do
			[ -f "$f" ] && echo "$name-$(basename "$f") SIM_BYTES=$f" >>"$list"
		done
		continue
	fi
	if [ "$first" = bytes ]; then
		echo "$name-bytes SIM_BYTES=$(cd "$(dirname "$(echo "$set" | cut -d: -f3-)")" && pwd)/$(basename "$(echo "$set" | cut -d: -f3-)")" >>"$list"
		continue
	fi
	count=$(echo "$set" | cut -d: -f3)
	vars=$(echo "$set" | cut -d: -f4 | tr ',' ' ')
	n=$first
	while [ "$n" -lt $((first + count)) ]; do
		left=$((first + count - n))
		[ "$left" -lt 100 ] || left=100
		# No blank at the end: xargs -L takes it to go on on the next line.
		echo "$name-$n SIM_ALL=1 SIM_FIRST=$n SIM_SEEDS=$left${vars:+ $vars}" >>"$list"
		n=$((n + 100))
	done
done

start=$(date +%s)
export BIN="$bin"
# One line of the list: a name, then the environment of its runs.
cat >"$out/.run" <<'EOF'
out=$1 name=$2
shift 2
env LLVM_PROFILE_FILE="$out/prof/$name-%p.profraw" "$@" "$BIN" sim::groups_under_faults_agree --exact --nocapture \
	>"$out/runs/$name.txt" 2>&1 || true
EOF
xargs -P "$jobs" -L 1 sh "$out/.run" "$out" <"$list"
seconds=$(($(date +%s) - start))
rm -f "$list" "$out/.run"

"$tools/llvm-profdata" merge -sparse "$out"/prof/*.profraw -o "$out/sim.profdata"
if [ "${SPLIT:-0}" = 1 ]; then
	# One export of the record rules' files for each run, for the rules
	# page's first kept case (go run ./tools/simcov rules -cases).
	mkdir -p "$out/cases"
	for f in "$out"/runs/*.txt; do
		name=$(basename "$f" .txt)
		"$tools/llvm-profdata" merge -sparse "$out/prof/$name"-*.profraw -o "$out/cases/$name.profdata"
		"$tools/llvm-cov" export -format=text -instr-profile="$out/cases/$name.profdata" "$bin" \
			"$top"/core/src/records/*.rs >"$out/cases/$name.json"
		rm -f "$out/cases/$name.profdata"
	done
fi
rm -f "$out"/prof/*.profraw
fi
keep='(^|/)(records|copies|join|commands)/'
"$tools/llvm-cov" export -summary-only=false -format=text -instr-profile="$out/sim.profdata" "$bin" \
	>"$out/coverage.json"
{
	echo "runs: ${*:-$(sed -n "s/^runs: //p" "$out/table.txt" 2>/dev/null)}"
	echo "wall time: ${seconds} s on $jobs cores"
	printf '%-36s %19s %19s %19s\n' file lines regions branches
	"$tools/llvm-cov" report -instr-profile="$out/sim.profdata" "$bin" -show-branch-summary \
		-ignore-filename-regex='(/tests/|/tests\.rs|\.cargo/|rustc/)' 2>/dev/null |
		awk -v keep="$keep" '
			$1 ~ keep && $1 !~ /tests/ {
				# llvm-cov leaves out the common start of the paths, core/src/
				f = $1; sub(/^.*core\/src\//, "", f); f = "core/src/" f
				# Regions, missed, cover, functions, missed, executed, lines, missed, cover, branches, missed, cover
				printf "%-36s %7s %11s %7s %11s %7s %11s\n", f, $10, ($8 - $9) "/" $8, $4, ($2 - $3) "/" $2, $13, ($11 - $12) "/" $11
			}'
	echo
	cat "$out"/runs/*.txt | sed -n 's/^sim counters: //p' | tr ' ' '\n' | awk -F= '
		NF == 2 { sum[$1] += $2; if (!($1 in seen)) { seen[$1] = 1; order[++n] = $1 } }
		END { printf "counters:"; for (i = 1; i <= n; i++) printf " %s=%d", order[i], sum[order[i]]; print "" }'
	echo "failures:"
	cat "$out"/runs/*.txt | sed -n 's/^\(sim seed [0-9]* failed\|kept seed .* failed\|schedule .* failed\): //p' |
		sed 's/m[0-9][0-9]*/mN/g; s/[0-9][0-9]* readers of [0-9][0-9]*/K readers of N/' | sort | uniq -c | sort -rn
} >"$out/table.new"
mv "$out/table.new" "$out/table.txt"
cat "$out/table.txt"
