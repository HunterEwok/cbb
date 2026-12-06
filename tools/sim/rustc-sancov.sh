#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# A rustc wrapper (RUSTC_WRAPPER) for the simulator's fuzz target: it adds
# libFuzzer's coverage only to the core and the target, not to the
# libraries under them. cargo fuzz instruments every crate, and SHA-256
# inside SLH-DSA's signing then takes nine tenths of a run: built this way
# a run is about five times faster, and the fuzzer still sees every branch
# of the core's rules. Comparisons are not traced: the simulator turns its
# bytes into choices by ranges, never compares them with a constant, and
# tracing every comparison of the core took a quarter of a run.
# tools/sim/fuzz.sh sets it.
rustc=$1
shift
case " $* " in
*" --crate-name cbb_core "* | *" --crate-name sim "*)
	exec "$rustc" "$@" -Cpasses=sancov-module \
		-Cllvm-args=-sanitizer-coverage-level=4 \
		-Cllvm-args=-sanitizer-coverage-inline-8bit-counters \
		-Cllvm-args=-sanitizer-coverage-pc-table
	;;
esac
exec "$rustc" "$@"
