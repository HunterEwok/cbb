#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# The labels that AppArmor or SELinux puts on CBB's programs, by which the
# service tells them from a user's other programs (docs/design.md, "Labels on
# Linux"):
#
#   sudo sh /usr/local/share/cbb/labels.sh observe   # log what would be refused
#   sudo sh /usr/local/share/cbb/labels.sh enforce   # refuse it
#   sudo sh /usr/local/share/cbb/labels.sh off       # no profiles, no labels
#   sh /usr/local/share/cbb/labels.sh status
#
# install.sh runs "labels.sh setup", which puts the profiles in place as
# /etc/cbb/labels says, and observes until somebody chose; uninstall.sh runs
# "labels.sh remove". A system with neither AppArmor nor SELinux's targeted
# policy has nothing to set up: there the rights of the service's socket decide
# alone.
set -eu

# A failure says so with its exit status; CBB_ERROR_DETAILS=1 shows every
# command as it runs, so that the output shows where and why it failed.
if [ "${CBB_ERROR_DETAILS:-}" = 1 ]; then
	set -x
fi
here=$(cd "$(dirname "$0")" && pwd)
# The messages in the user's language: beside this file where install.sh put
# it, or in the archive.
cbb_l10n=$here/l10n
[ -f "$cbb_l10n.sh" ] || cbb_l10n=$here/../l10n
# shellcheck source=packaging/l10n.sh
. "$cbb_l10n.sh"
# shellcheck source=packaging/linux/agents.sh
. "$here/agents.sh"
export LC_ALL=C

usage() {
	echo "usage: sudo sh labels.sh observe|enforce|off | status" >&2
	exit 2
}
[ $# -eq 1 ] || usage
case $1 in
setup | remove | observe | enforce | off | status) ;;
*) usage ;;
esac

cbb=/usr/local/bin/cbb
window=/usr/local/bin/cbb-desktop
kept=/etc/cbb/labels
profile=/etc/apparmor.d/cbb
complain=/etc/apparmor.d/force-complain/cbb
switch=/sys/fs/selinux/booleans/cbb_check_labels

has_apparmor() {
	[ "$(cat /sys/module/apparmor/parameters/enabled 2>/dev/null)" = Y ] &&
		command -v apparmor_parser >/dev/null 2>&1 && [ -d /etc/apparmor.d ]
}
has_selinux() {
	[ -e /sys/fs/selinux/enforce ] && command -v semodule >/dev/null 2>&1 &&
		grep -qs '^SELINUXTYPE=targeted' /etc/selinux/config
}
chosen() {
	case $(cat "$kept" 2>/dev/null) in
	enforce) echo enforce ;;
	off) echo off ;;
	*) echo observe ;;
	esac
}

# Both say what is there, which everybody may ask: a step that did not work took
# the profiles away.
if [ "$1" = status ]; then
	if has_apparmor; then
		if [ -f "$profile" ]; then echo "AppArmor: $(chosen)"; else echo "AppArmor: off"; fi
	elif has_selinux; then
		if [ -e "$switch" ]; then echo "SELinux: $(chosen)"; else echo "SELinux: off"; fi
	else
		echo "none"
	fi
	exit 0
fi
if [ "$(id -u)" -ne 0 ]; then
	note labels.sh "run it with sudo"
	exit 1
fi

# Where a step does not work, the service goes by its socket's rights, as
# without labels.
apparmor_off() {
	if [ -f "$profile" ]; then
		apparmor_parser -R "$profile" >/dev/null 2>&1 || true
	fi
	rm -f "$profile" "$complain"
}
apparmor_on() { # observe|enforce
	if ! out=$(apparmor_parser -Q -T -K "$here/apparmor/cbb" 2>&1); then
		apparmor_off
		note labels.sh "this system's AppArmor does not take CBB's profiles: %s" "$out"
		return 1
	fi
	install -m 0644 "$here/apparmor/cbb" "$profile"
	if [ "$1" = observe ]; then
		install -d -m 0755 "${complain%/*}"
		ln -sf "$profile" "$complain"
	else
		rm -f "$complain"
	fi
	if ! out=$(apparmor_parser -r -T "$profile" 2>&1); then
		apparmor_off
		note labels.sh "AppArmor did not load CBB's profiles: %s" "$out"
		return 1
	fi
}

# labelled lists the processes in CBB's domains, other than those that run
# this script: cbb update may.
labelled() {
	above=" " p=$$
	while [ "${p:-0}" -gt 1 ]; do
		above="$above$p "
		p=$(sed -n 's/^PPid:[[:space:]]*//p' "/proc/$p/status" 2>/dev/null) || p=
	done
	for d in /proc/[0-9]*; do
		case $(tr -d '\0' 2>/dev/null <"$d/attr/current") in
		*:cbb_t:* | *:cbb_client_t:* | *:cbb_desktop_t:*)
			case $above in *" ${d#/proc/} "*) ;; *) echo "${d#/proc/}" ;; esac
			;;
		esac
	done 2>/dev/null
}
# stop_labelled ends them: without the module nobody, not even systemd, may
# end a process that it labelled.
stop_labelled() {
	[ -e "$switch" ] || return 0
	systemctl stop cbb.service >/dev/null 2>&1 || true
	stop_agents "$cbb"
	for signal in TERM TERM TERM TERM TERM KILL; do
		pids=$(labelled)
		[ -n "$pids" ] || return 0
		for p in $pids; do
			kill -s "$signal" "$p" 2>/dev/null || true
		done
		sleep 1
	done
}
selinux_off() {
	stop_labelled
	for m in cbb_observe cbb; do
		if semodule -l 2>/dev/null | grep -qx "$m"; then
			semodule -r "$m" >/dev/null 2>&1 || true
		fi
	done
	restorecon -RF "$cbb" "$window" /var/lib/cbb /run/cbb >/dev/null 2>&1 || true
}
selinux_on() { # observe|enforce
	if [ "$1" = observe ]; then
		set -- "$1" -i "$here/selinux/cbb_observe.cil"
	elif semodule -l | grep -qx cbb_observe; then
		set -- "$1" -r cbb_observe
	fi
	mode=$1
	shift
	if ! out=$(semodule -i "$here/selinux/cbb.cil" "$@" 2>&1); then
		selinux_off
		note labels.sh "this system's SELinux does not take CBB's module: %s" "$out"
		return 1
	fi
	if [ "$mode" = enforce ]; then on=on; else on=off; fi
	setsebool -P cbb_check_labels "$on"
	restorecon -R /var/lib/cbb /run/cbb >/dev/null 2>&1 || true
	if ! label "$cbb" cbb_exec_t || ! label "$window" cbb_desktop_exec_t; then
		selinux_off
		note labels.sh "SELinux did not label CBB's program: %s" "$out"
		return 1
	fi
}
# label gives a program file its type, where the file is there. Only systemd
# may start the domain that does (selinux/cbb.cil).
label() { # file type
	[ -e "$1" ] || return 0
	out=$(systemd-run --quiet --wait --collect --pipe \
		-p SELinuxContext=system_u:system_r:cbb_label_t:s0 \
		/usr/bin/chcon -u system_u -t "$2" "$1" 2>&1)
}

case $1 in
setup) mode=$(chosen) ;;
remove) mode=off ;;
*)
	mode=$1
	install -d -m 0755 "${kept%/*}"
	echo "$mode" >"$kept"
	;;
esac
# CBB lies elsewhere on SteamOS, which has neither.
[ -x "$cbb" ] || mode=off

# Before SELinux's module goes, which ends the window too.
open=$(window_users)
done=no
if has_apparmor; then
	if [ "$mode" = off ]; then
		apparmor_off
	elif apparmor_on "$mode"; then
		done=AppArmor
	fi
elif has_selinux; then
	if [ "$mode" = off ]; then
		selinux_off
	elif selinux_on "$mode"; then
		done=SELinux
	fi
fi

# install.sh and uninstall.sh start and stop everything themselves.
case $1 in setup | remove) exit 0 ;; esac
if command -v systemctl >/dev/null 2>&1; then
	if systemctl is-enabled -q cbb.service 2>/dev/null; then
		systemctl reset-failed cbb.service >/dev/null 2>&1 || true
		systemctl restart cbb.service || true
	fi
	restart_agents "$cbb"
	restart_window "$window" "$open"
fi
if [ "$mode" = off ]; then
	say "The service no longer checks the labels of programs: any program of a user in the cbb group counts as CBB's."
elif [ "$done" = no ]; then
	note labels.sh "no labels here: the rights of the service's socket decide"
	exit 1
elif [ "$mode" = enforce ]; then
	say "%s now labels CBB's programs, and the service refuses others the app API, remote pastes and quick actions." "$done"
else
	say "%s now labels CBB's programs, and the service only logs others: journalctl -u cbb" "$done"
fi
