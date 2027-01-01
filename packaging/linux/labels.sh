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
kept=/etc/cbb/labels
profile=/etc/apparmor.d/cbb
complain=/etc/apparmor.d/force-complain/cbb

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

if [ "$1" = status ]; then
	if has_apparmor; then
		echo "AppArmor: $(chosen)"
	elif has_selinux; then
		echo "SELinux: $(chosen)"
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

selinux_off() {
	for m in cbb_observe cbb; do
		if semodule -l 2>/dev/null | grep -qx "$m"; then
			semodule -r "$m" >/dev/null 2>&1 || true
		fi
	done
	restorecon -RF "$cbb" /var/lib/cbb /run/cbb >/dev/null 2>&1 || true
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
		note labels.sh "this system's SELinux does not take CBB's module, which needs SELinux's tools 3.6 or newer: %s" "$out"
		return 1
	fi
	if [ "$mode" = enforce ]; then on=on; else on=off; fi
	setsebool -P cbb_check_labels "$on"
	restorecon -R /var/lib/cbb /run/cbb >/dev/null 2>&1 || true
	# Only systemd may start the domain that labels the program file
	# (selinux/cbb.cil).
	if ! out=$(systemd-run --quiet --wait --collect --pipe \
		-p SELinuxContext=system_u:system_r:cbb_label_t:s0 \
		/usr/bin/chcon -u system_u -t cbb_exec_t "$cbb" 2>&1); then
		selinux_off
		note labels.sh "SELinux did not label CBB's program: %s" "$out"
		return 1
	fi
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
	systemctl try-restart cbb.service || true
	# shellcheck source=packaging/linux/agents.sh
	. "$here/agents.sh"
	restart_agents "$cbb"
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
