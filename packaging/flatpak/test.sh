#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Tries the Flatpak of the Linux app (docs/flatpak.md) in its sandbox:
#
#   sh packaging/flatpak/test.sh FILE.flatpak
#
# installs it for this user, opens it on a screen and on D-Bus buses of its
# own, and removes it with its data. It needs Xvfb (xvfb-run), dbus-daemon and
# gdbus, and refuses where the app is installed already. Where it fails it
# writes what the app said and logged.
set -eu

id=tools.cbb.CBB
if [ "${1:-}" = --on-a-screen ]; then
	# The system's bus is one of the test's too: no program of this computer hears the app.
	export DBUS_SYSTEM_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS"
	exec dbus-run-session -- sh "$0" --inside "$2"
fi
if [ "${1:-}" = --inside ]; then
	said=$2
	data="$HOME/.var/app/$id"
	flatpak run --user --env=CBB_LANG=en "$id" >"$said" 2>&1 &
	window() {
		gdbus introspect --session --dest "$id" --object-path /tools/cbb/CBB/window 2>/dev/null | grep -q 'node 1 '
	}
	wrong=
	n=0
	until window && [ -n "$(ls "$data/data/cbb/engine" 2>/dev/null)" ]; do
		n=$((n + 1))
		if [ $n -gt 60 ]; then
			wrong="no window, or no engine, after a minute"
			break
		fi
		sleep 1
	done
	log="$data/.local/state/cbb/app.log"
	if [ -z "$wrong" ]; then
		if [ "$(stat -c %a "$data/data/cbb/engine")" != 700 ]; then
			wrong="others can read the engine's folder"
		elif grep -q 'no icon in the panel' "$log"; then
			wrong="the app cannot reach the panel"
		fi
	fi
	flatpak kill "$id" || true
	wait || true
	if [ -n "$wrong" ]; then
		echo "$wrong" >&2
		cat "$said" "$log" >&2 || true
		exit 1
	fi
	echo "The app opened in its sandbox: its window, its engine and its way to the panel are there."
	exit 0
fi

if [ $# -ne 1 ]; then
	echo "usage: sh packaging/flatpak/test.sh FILE.flatpak" >&2
	exit 2
fi
if flatpak info --user "$id" >/dev/null 2>&1 || [ -e "$HOME/.var/app/$id" ]; then
	echo "$id is installed or has data here already" >&2
	exit 1
fi
said=$(mktemp)
trap 'flatpak uninstall --user -y --noninteractive --delete-data "$id" >/dev/null 2>&1 || true; rm -f "$said"' EXIT
flatpak install --user -y --noninteractive "$1"
xvfb-run -a -s "-screen 0 1280x1024x24" dbus-run-session -- sh "$0" --on-a-screen "$said"
