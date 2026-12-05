#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Runs one tools/stores command for stores.yml and writes what it printed to
# the run's summary under TITLE, so a run over all stores shows every store's
# answer on one page:
#
#   sh .github/store-run.sh TITLE COMMAND [ARGUMENT...]
#
# It exits with the command's status.
set -u

[ $# -ge 2 ] || {
	echo "usage: sh .github/store-run.sh TITLE COMMAND [ARGUMENT...]" >&2
	exit 2
}
title=$1
shift
out=$(mktemp)
trap 'rm -f "$out"' EXIT
status=0
"$@" >"$out" 2>&1 || status=$?
cat "$out"
summary=${GITHUB_STEP_SUMMARY:-/dev/null}
{
	echo "### $title"
	echo
	echo '```'
	cat "$out"
	echo '```'
	if [ "$status" -ne 0 ]; then
		echo
		echo "**failed** (exit status $status)"
	fi
	echo
} >>"$summary"
exit "$status"
