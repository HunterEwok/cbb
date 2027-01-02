# shellcheck shell=sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Stops the programs of CBB in the users' sessions, the desktop agents and the
# window, and starts them again, for install.sh and labels.sh, which sourced
# packaging/l10n.sh before.

# stop_agents CBB stops the agents that run in the users' sessions, from the
# user unit or the autostart entry.
stop_agents() { # cbb
	for dir in /run/user/*/systemd; do
		[ -d "$dir" ] || continue
		user=$(stat -c %U "$dir") || continue
		systemctl --user -M "$user@" stop cbb-agent.service >/dev/null 2>&1 || true
	done
	if command -v pkill >/dev/null 2>&1; then
		pkill -x -f "$1 agent" >/dev/null 2>&1 || true
	fi
}

# restart_agents CBB stops the agents that run in desktop sessions and starts
# the user unit again in each session that has one, so the clipboard links
# again without logging out and in. A desktop without graphical-session.target
# starts the agent again at its next login.
restart_agents() { # cbb
	if command -v pkill >/dev/null 2>&1; then
		pkill -x -f "$1 agent" >/dev/null 2>&1 || true
	fi
	for dir in /run/user/*/systemd; do
		[ -d "$dir" ] || continue
		user=$(stat -c %U "$dir") || continue
		if systemctl --user -M "$user@" is-active -q graphical-session.target 2>/dev/null; then
			systemctl --user -M "$user@" daemon-reload >/dev/null 2>&1 || true
			systemctl --user -M "$user@" reset-failed cbb-agent.service >/dev/null 2>&1 || true
			systemctl --user -M "$user@" restart cbb-agent.service >/dev/null 2>&1 ||
				note install.sh "the desktop agent of %s did not start again; it starts at their next login" "$user"
		fi
	done
}

# window_users names the users whose session has the window or its icon in the
# tray.
window_users() {
	command -v pgrep >/dev/null 2>&1 || return 0
	for p in $(pgrep -x cbb-desktop || true); do
		stat -c %U "/proc/$p" 2>/dev/null || true
	done | sort -u
}

# stop_window ends the windows and waits until they are gone: one that still
# ends would take a new one's place.
stop_window() {
	command -v pkill >/dev/null 2>&1 || return 0
	pkill -x cbb-desktop >/dev/null 2>&1 || true
	for _ in 1 2 3 4 5; do
		pgrep -x cbb-desktop >/dev/null 2>&1 || break
		sleep 1
	done
}

# restart_window WINDOW USERS starts the window again for these users, whom
# window_users named, as at their login: only the icon shows.
restart_window() { # window users
	[ -n "$2" ] || return 0
	stop_window
	for user in $2; do
		if ! systemctl --user -M "$user@" is-active -q graphical-session.target 2>/dev/null ||
			! systemd-run --user -M "$user@" --quiet --collect --slice=app.slice \
				--unit=app-tools.cbb.App@labels.service "$1" --quiet >/dev/null 2>&1; then
			note install.sh "the CBB app of %s did not start again; open it from the applications menu" "$user"
		fi
	done
}
