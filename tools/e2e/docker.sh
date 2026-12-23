#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Test of the cbb image: a container of it, run as the compose file runs it
# (its own user, a read-only root file system, no capabilities), starts,
# answers its commands, refuses to make a group, and starts again.
#
#   sh tools/e2e/docker.sh IMAGE
#
# The containers and the volumes are removed at the end.
set -eu

image=$1
run=cbdock-$$
tmp=$(mktemp -d)
members="allowed plain"

say() { printf '== %s\n' "$*"; }
fail() {
	printf 'FAIL: %s\n' "$*" >&2
	for m in $members; do
		echo "--- log of $m" >&2
		docker logs "$run-$m" 2>&1 | tail -20 >&2 || true
	done
	exit 1
}
cleanup() {
	for c in $members; do docker rm -f "$run-$c" >/dev/null 2>&1 || true; done
	for m in $members; do docker volume rm "$run-$m" >/dev/null 2>&1 || true; done
	rm -rf "$tmp"
}
trap cleanup EXIT

cb() { # member, arguments...
	m=$1
	shift
	docker exec -i "$run-$m" cbb "$@"
}

# eventually runs a command until it succeeds, for up to 20 seconds.
eventually() {
	what=$1
	shift
	i=0
	until "$@" >/dev/null 2>&1; do
		i=$((i + 1))
		[ $i -lt 40 ] || fail "$what"
		sleep 0.5
	done
}

# start runs the image as packaging/docker/compose.home.yaml does. Only the
# container allowed may hold a group's keys in its volume (CBB_KEYS_IN_FILE).
start() {
	keys=no
	[ "$1" != allowed ] || keys=yes
	docker run -d --name "$run-$1" --hostname "host-$1" \
		-e CBB_KEYS_IN_FILE=$keys --read-only --tmpfs /run/cbb:uid=65532,gid=65532,mode=0750 \
		--cap-drop ALL --security-opt no-new-privileges \
		-v "$run-$1:/var/lib/cbb" "$image" >/dev/null
}

say "starting two containers"
[ "$(docker inspect -f '{{.Config.User}}' "$image")" = "65532:65532" ] || fail "the image does not run as its own user"
for m in $members; do start "$m"; done
for m in $members; do
	eventually "$m starts" cb "$m" status
done
[ "$(cb plain version | head -n 1)" != "" ] || fail "cbb version says nothing"

say "a container whose user did not allow keys in a file makes no group"
cb plain new >"$tmp/new.out" 2>&1 && fail "plain made a group"
grep -q CBB_KEYS_IN_FILE=yes "$tmp/new.out" || fail "plain's refusal does not say how to allow it: $(cat "$tmp/new.out")"
cb allowed new >"$tmp/new.out" 2>&1 || ! grep -q CBB_KEYS_IN_FILE "$tmp/new.out" ||
	fail "allowed is refused too: $(cat "$tmp/new.out")"

say "it stops when told and starts again with its volume"
docker stop -t 10 "$run-plain" >/dev/null
[ "$(docker inspect -f '{{.State.ExitCode}}' "$run-plain")" = 0 ] || fail "plain did not end by itself"
docker start "$run-plain" >/dev/null
eventually "plain starts again" cb plain status

say "PASS"
