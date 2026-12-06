#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# The group simulator's guided search (docs/testing.md, "The simulation"):
# libFuzzer drives the simulator's schedule of bytes (core/fuzz, target
# sim), keeps every input that runs new code of the core or reaches a new
# kind of group state, and stops when the search is enough.
#
#   sh tools/sim/fuzz.sh build                  build the target, print its path
#   sh tools/sim/fuzz.sh run OUT SECONDS [JOBS] search for SECONDS
#   sh tools/sim/fuzz.sh keep OUT [JOBS]        merge OUT's new inputs into the kept ones
#
# run starts from the kept schedules (core/fuzz/kept/sim) and writes the
# search's inputs to OUT/corpus, a failing input to OUT/crashes, its log
# to OUT/log.txt (each line with the second it came) and, at the end,
# whether the search was enough (go run ./tools/simcov enough). JOBS
# processes search at once (1 by default; libFuzzer's -fork). A failure
# the simulator expects (cbb_core::sim::KNOWN) is not one.
#
# keep merges the kept schedules and OUT/corpus into the fewest inputs
# that keep all the code they cover (libFuzzer's -merge=1, which is cargo
# fuzz cmin, with the group states hidden: with them nearly every input
# is new, and a pull request runs every kept one) and writes them back to
# core/fuzz/kept/sim, named by their SHA-1 as libFuzzer names them; JOBS
# processes share the merge (1 by default). Commit what changed.
#
# The build stays in ${SIM_FUZZ_TARGET:-/tmp/cbb-simfuzz}. It is cargo
# fuzz's build with one difference: only the core and the target get the
# fuzzer's coverage (tools/sim/rustc-sancov.sh).
set -eu

top=$(git rev-parse --show-toplevel)
target=${SIM_FUZZ_TARGET:-/tmp/cbb-simfuzz}
kept=$top/core/fuzz/kept/sim
# The longest schedule: its head and MAX_STEPS steps (core/src/sim).
max_len=3232

build() {
	(
		cd "$top/core/fuzz"
		RUSTC_WRAPPER="$top/tools/sim/rustc-sancov.sh" RUSTFLAGS="--cfg fuzzing" CARGO_TARGET_DIR=$target \
			cargo +nightly build --locked --release --bin sim >&2
	)
	echo "$target/release/sim"
}

case "${1:-}" in
build)
	build
	;;
run)
	[ $# -ge 3 ] || { echo "usage: sh tools/sim/fuzz.sh run OUT SECONDS [JOBS]" >&2; exit 2; }
	out=$2 seconds=$3 jobs=${4:-1}
	bin=$(build)
	mkdir -p "$out/corpus" "$out/crashes"
	start=$(date +%s)
	echo "start $start" >"$out/log.txt"
	# -fork keeps searching past a failure and saves each in crashes/.
	set +e
	"$bin" "$out/corpus" "$kept" -fork="$jobs" -ignore_crashes=1 -max_total_time="$seconds" \
		-max_len=$max_len -len_control=0 -rss_limit_mb=4096 -timeout=120 \
		-artifact_prefix="$out/crashes/" -print_final_stats=1 2>&1 |
		while IFS= read -r line; do
			echo "$(($(date +%s) - start)) $line"
		done >>"$out/log.txt"
	set -e
	(cd "$top" && go run ./tools/simcov enough "$out/log.txt")
	if [ -n "$(ls -A "$out/crashes" 2>/dev/null)" ]; then
		echo "failures found: $out/crashes (replay: SIM_BYTES=FILE cargo test -p cbb-core --lib sim::)"
		exit 1
	fi
	;;
keep)
	[ $# -ge 2 ] || { echo "usage: sh tools/sim/fuzz.sh keep OUT [JOBS]" >&2; exit 2; }
	out=$2 jobs=${3:-1}
	bin=$(build)
	work=$(mktemp -d)
	# merge DIR INPUTS...: the inputs that add code to DIR's, into DIR.
	merge() {
		SIM_FACTS=0 "$bin" -merge=1 -use_counters=0 -max_len=$max_len -rss_limit_mb=4096 -timeout=120 \
			-merge_control_file="$1.control" "$@" >"$1.txt" 2>&1 || {
			cat "$1.txt" >&2
			return 1
		}
	}
	# A merge replays each input once, in one process: JOBS merges each
	# take a share of the new inputs against the kept ones, and a last
	# merge folds what they kept.
	i=0
	for f in "$out"/corpus/*; do
		[ -f "$f" ] || continue
		mkdir -p "$work/in$((i % jobs))"
		cp "$f" "$work/in$((i % jobs))/"
		i=$((i + 1))
	done
	pids=
	for part in "$work"/in*; do
		[ -d "$part" ] || continue
		mkdir "$part.out"
		merge "$part.out" "$kept" "$part" &
		pids="$pids $!"
	done
	for pid in $pids; do
		wait "$pid"
	done
	# Each share's merge kept the kept ones too: fold only what it added.
	mkdir "$work/added" "$work/merged"
	for f in "$work"/in*.out/*; do
		[ -f "$f" ] || continue
		[ -e "$kept/${f##*/}" ] || cp "$f" "$work/added/"
	done
	merge "$work/merged" "$kept" "$work/added"
	cp "$work"/merged.txt "$out/merge.txt"
	find "$kept" -type f ! -name '.*' -delete
	cp "$work"/merged/* "$kept"/
	rm -rf "$work"
	echo "kept: $(find "$kept" -type f ! -name '.*' | wc -l) schedules, $(cat "$kept"/* | wc -c) bytes"
	;;
*)
	echo "usage: sh tools/sim/fuzz.sh build|run OUT SECONDS [JOBS]|keep OUT [JOBS]" >&2
	exit 2
	;;
esac
