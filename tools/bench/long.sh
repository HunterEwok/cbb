#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# The bench's long runs, one command each, on a Linux computer with Docker,
# Go and Rust, as a user that may use Docker. Each builds the program of this
# checkout as a release has it, runs by itself and shows its log:
#
#   sh tools/bench/long.sh fleet                 every scenario, about 90 min
#   sh tools/bench/long.sh time                  the devices with other clocks
#   sh tools/bench/long.sh repeat SCENARIO [N]   one scenario N (20) times
#   sh tools/bench/long.sh updates               updates from older releases
#   sh tools/bench/long.sh soak [HOURS]          three members, copies and kills
#   sh tools/bench/long.sh load [HOURS]          eight members under load
#   sh tools/bench/long.sh group [HOURS]         the soak of the bench (E10)
#
#   sh tools/bench/long.sh follow NAME           show the log of a run again
#   sh tools/bench/long.sh stop NAME             end a run, with its report
#
# Ctrl-C or a closed terminal ends the view, not the run. HOURS is 1 unless
# given. A run is a folder NAME in CBB_LONG_DIR (~/cbb-long): log.txt, whose
# last line is the result, and the reports. A run of the same name puts the
# one before it into NAME.old. One of fleet, time, repeat, updates and group
# runs at a time, for each removes the containers that another left; soak and
# load run beside it.
set -eu

self=$(cd "$(dirname "$0")" && pwd)/long.sh
root=$(cd "$(dirname "$0")/../.." && pwd)
runs=${CBB_LONG_DIR:-$HOME/cbb-long}

usage() {
	sed -n '/^#   sh tools/s/^#   //p' "$self" >&2
	exit 2
}

number() {
	case $1 in '' | *[!0-9]* | 0*) usage ;; esac
}

alive() { [ -f "$1/pid" ] && kill -0 "$(cat "$1/pid")" 2>/dev/null; }

follow() {
	[ -f "$runs/$1/log.txt" ] || {
		echo "long.sh: no run $1 in $runs" >&2
		exit 1
	}
	if alive "$runs/$1"; then
		tail -n +1 -f --pid="$(cat "$runs/$1/pid")" "$runs/$1/log.txt"
	else
		cat "$runs/$1/log.txt"
	fi
	case $(tail -n 1 "$runs/$1/log.txt") in
	"RESULT PASS"*) ;;
	*) exit 1 ;;
	esac
}

# work is the run itself, in the background, with the log as its output.
work() {
	name=$1
	shift
	out=$runs/$name
	trap 'echo "RESULT FAIL: $name ended early, log $out/log.txt"' EXIT
	trap 'exit 1' TERM
	cd "$root"
	arch=$(go env GOARCH)
	echo "$(date -u +%FT%TZ) $name, commit $(git rev-parse --short HEAD), linux/$arch, $(nproc) cores"
	echo "building"
	mkdir -p "$out/bin"
	if [ "$1" = time ]; then
		# libfaketime gets into no static program.
		cargo build -q --locked --release --bin cbb
		cp target/release/cbb "$out/bin/cbb"
	else
		cp "$(sh packaging/build.sh "linux/$arch" | tail -n 1)/cbb" "$out/bin/cbb"
	fi
	CGO_ENABLED=0 go build -trimpath -o "$out/bin/cbb-helper" ./cmd/cbb-helper
	go build -o "$out/bin/bench" ./tools/bench
	echo "$(date -u +%FT%TZ) built, starting"
	status=0
	began=$(date +%s)
	if [ "$1" = soak ]; then
		export SOAK_NAME="$name" SOAK_DIR="$out/stand" SOAK_PROFILE="$2" SOAK_FOR="$3"
		sh tools/soak/soak.sh run "$out/bin" || true
		sh tools/soak/soak.sh stop >/dev/null
		grep -q 'soak verdict PASS' "$out/stand.log" || status=1
		# A stand that ended early proves nothing of the hours it did not run.
		took=$(($(date +%s) - began))
		if [ "$took" -lt "$3" ]; then
			echo "it ran $((took / 60)) of $(($3 / 60)) minutes"
			status=1
		fi
	else
		"$out/bin/bench" -cbb "$out/bin/cbb" -report "$out/report" "$@" &
		echo $! >"$out/worker"
		wait $! || status=$?
	fi
	trap - EXIT
	if [ -f "$out/stopped" ]; then
		echo "RESULT STOPPED: $name did not run to its end, log $out/log.txt"
	elif [ "$status" = 0 ]; then
		echo "RESULT PASS: $name, log $out/log.txt"
	else
		echo "RESULT FAIL: $name ended with $status, log $out/log.txt"
	fi
}

start() {
	name=$1
	out=$runs/$name
	docker info >/dev/null 2>&1 || {
		echo "long.sh: Docker does not answer this user" >&2
		exit 1
	}
	if alive "$out"; then
		echo "long.sh: $name runs already: sh tools/bench/long.sh follow $name" >&2
		exit 1
	fi
	if [ "$2" != soak ]; then
		for d in "$runs"/*; do
			if [ -f "$d/bench" ] && alive "$d"; then
				echo "long.sh: $(basename "$d") runs, and two of these remove each other's containers" >&2
				exit 1
			fi
		done
	fi
	mkdir -p "$runs"
	if [ -d "$out" ]; then
		rm -rf "$out.old"
		mv "$out" "$out.old"
	fi
	mkdir "$out"
	[ "$2" = soak ] || : >"$out/bench"
	: >"$out/log.txt"
	setsid nohup sh "$self" work "$@" </dev/null >"$out/log.txt" 2>&1 &
	echo $! >"$out/pid"
	follow "$name"
}

case ${1:-} in
fleet) start fleet fleet ;;
time) start time time ;;
repeat)
	[ -n "${2:-}" ] || usage
	number "${3:-20}"
	start repeat -repeat "${3:-20}" -scenario "$2" fleet
	;;
updates) start updates -scenario I8-update fleet ;;
soak | load)
	number "${2:-1}"
	profile=calm
	[ "$1" = soak ] || profile=load
	start "$1" soak "$profile" "$((${2:-1} * 3600))"
	;;
group)
	number "${2:-1}"
	start group -scenario E10-soak -soak-for "${2:-1}h" fleet
	;;
follow)
	[ $# -eq 2 ] || usage
	follow "$2"
	;;
stop)
	[ $# -eq 2 ] || usage
	alive "$runs/$2" || {
		echo "long.sh: $2 does not run" >&2
		exit 1
	}
	: >"$runs/$2/stopped"
	if [ -f "$runs/$2/stand/soak.pid" ]; then
		kill "$(cat "$runs/$2/stand/soak.pid")"
	elif [ -f "$runs/$2/worker" ]; then
		kill -INT "$(cat "$runs/$2/worker")"
	else
		# It still builds.
		kill -- "-$(cat "$runs/$2/pid")"
	fi
	follow "$2"
	;;
work)
	shift
	work "$@"
	;;
*) usage ;;
esac
