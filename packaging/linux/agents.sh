# shellcheck shell=sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Stops the desktop agents and starts them again, for install.sh and labels.sh,
# which sourced packaging/l10n.sh before.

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
