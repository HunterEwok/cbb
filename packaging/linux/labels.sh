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

# present says the mode that the system has, which everybody may ask: after a
# step that did not work it is another than the chosen one.
present() {
	if has_apparmor; then
		if [ ! -f "$profile" ]; then echo off; elif [ -L "$complain" ]; then echo observe; else echo enforce; fi
	elif has_selinux; then
		case $(cat "$switch" 2>/dev/null) in 1*) echo enforce ;; 0*) echo observe ;; *) echo off ;; esac
	else
		echo off
	fi
}
if [ "$1" = status ]; then
	if has_apparmor; then
		echo "AppArmor: $(present)"
	elif has_selinux; then
		echo "SELinux: $(present)"
	else
		echo "none"
	fi
	exit 0
fi
if [ "$(id -u)" -ne 0 ]; then
	note labels.sh "run it with sudo"
	exit 1
fi

# Where a step does not work, the labels stay as they were; without any the
# service goes by its socket's rights.
apparmor_off() {
	if [ -f "$profile" ]; then
		# A window that outlives its profile gets no signals from the panel.
		stop_window
		apparmor_parser -R "$profile" >/dev/null 2>&1 || true
	fi
	rm -f "$profile" "$complain"
}
# apparmor_loaded says whether the kernel has the profiles in this mode, and
# keeps what it has in out.
apparmor_loaded() { # complain|enforce
	out=$(grep '^cbb' /sys/kernel/security/apparmor/profiles 2>&1) || return 1
	for p in cbb cbb-desktop cbb-service; do
		printf '%s\n' "$out" | grep -qxF "$p ($1)" || return 1
	done
}
# The parser gets the profiles without the name of their file, by which it would
# go by the link of the mode of before.
apparmor_on() { # observe|enforce
	if ! out=$(apparmor_parser -Q -T -K <"$here/apparmor/cbb" 2>&1); then
		note labels.sh "this system's AppArmor does not take CBB's profiles: %s" "$out"
		return 1
	fi
	if [ "$1" = observe ]; then set -- "$1" complain -C; else set -- "$1" enforce; fi
	mode=$1 loaded=$2
	shift 2
	if ! out=$(apparmor_parser -r -T -K "$@" <"$here/apparmor/cbb" 2>&1) || ! apparmor_loaded "$loaded"; then
		note labels.sh "AppArmor did not load CBB's profiles: %s" "$out"
		[ -f "$profile" ] || apparmor_parser -R <"$here/apparmor/cbb" >/dev/null 2>&1 || true
		return 1
	fi
	# The system loads these as it starts.
	install -m 0644 "$here/apparmor/cbb" "$profile"
	if [ "$mode" = observe ]; then
		install -d -m 0755 "${complain%/*}"
		ln -sf "$profile" "$complain"
	else
		rm -f "$complain"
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
# policy runs a command that reads or changes SELinux's policy, and keeps what
# it says in out. One program at a time may, such as an update of the system,
# and the command itself waits for five seconds, or from libsemanage 3.12 on
# for as long as it takes: here it gets about two minutes. Each try begins with
# the command in before.
before=:
policy() { # command...
	tries=0
	until $before && out=$("$@" 2>&1); do
		case $out in *"Could not get direct "*) ;; *) return 1 ;; esac
		tries=$((tries + 1))
		[ "$tries" -lt 20 ] || return 1
		[ "$tries" -gt 1 ] || say "Another program is changing SELinux's policy; waiting for it."
		sleep 1
	done
}
selinux_off() {
	if policy semodule -l; then
		set --
		for m in cbb_observe cbb; do
			if printf '%s\n' "$out" | grep -qx "$m"; then set -- "$@" -r "$m"; fi
		done
		# At each try: a program may have started during the wait.
		before=stop_labelled
		[ $# -eq 0 ] || policy semodule "$@" || set -- failed
		before=:
	else
		set -- failed
	fi
	if [ "${1:-}" = failed ]; then
		note labels.sh "SELinux did not remove CBB's module: %s" "$out"
		return 1
	fi
	restorecon -RF "$cbb" "$window" /var/lib/cbb /run/cbb >/dev/null 2>&1 || true
}
# selinux_module puts the module in place, all of it or nothing, and turns its
# switch.
selinux_module() { # observe|enforce
	policy semodule -l || return 1
	if [ "$1" = observe ]; then
		set -- off -i "$here/selinux/cbb_observe.cil"
	elif printf '%s\n' "$out" | grep -qx cbb_observe; then
		set -- on -r cbb_observe
	else
		set -- on
	fi
	on=$1
	shift
	policy semodule -i "$here/selinux/cbb.cil" "$@" && policy setsebool -P cbb_check_labels "$on"
}
selinux_on() { # observe|enforce
	taken=yes
	if ! selinux_module "$1"; then
		note labels.sh "this system's SELinux does not take CBB's module: %s" "$out"
		[ -e "$switch" ] || return 1
		# The module of before needs the labels below on a new program too.
		taken=no
	fi
	restorecon -R /var/lib/cbb /run/cbb >/dev/null 2>&1 || true
	# Without it the service would refuse CBB's own programs.
	if ! label "$cbb" cbb_exec_t || ! label "$window" cbb_desktop_exec_t; then
		note labels.sh "SELinux did not label CBB's program: %s" "$out"
		selinux_off || true
		return 1
	fi
	[ "$taken" = yes ]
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
		selinux_off || true
	elif selinux_on "$mode"; then
		done=SELinux
	fi
fi

is=$(present)
if [ "$done" = no ] && [ "$mode" != off ] && [ "$is" != off ]; then
	note labels.sh "the labels stay as they were: %s" "$is"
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
	[ "$is" = off ] || exit 1
	say "The service no longer checks the labels of programs: any program of a user in the cbb group counts as CBB's."
elif [ "$done" = no ]; then
	[ "$is" = off ] || exit 1
	note labels.sh "no labels here: the rights of the service's socket decide"
	exit 1
elif [ "$mode" = enforce ]; then
	say "%s now labels CBB's programs, and the service refuses others the app API, remote pastes and quick actions." "$done"
else
	say "%s now labels CBB's programs, and the service only logs others: journalctl -u cbb" "$done"
fi
