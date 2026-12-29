#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Installs or updates cbb-mailbox, a server of one's own
# (docs/admin/server.md), as root, on Linux with systemd, macOS, FreeBSD and
# OpenWrt 25.12 or later:
#
#   sh install.sh path/to/cbb-mailbox
#
# It installs the program, a user of its own, which reads nothing else on the
# machine, and the system's service, and starts or restarts it. The server
# makes its key and the secret path of its link at its first start. An update
# keeps them and the settings, so the link stays. On OpenWrt a rule of the
# service opens the port while the server runs; elsewhere nothing changes the
# firewall, and the last lines say what to open. uninstall.sh removes it all
# again.
set -eu

# A failure says so with its exit status; CBB_ERROR_DETAILS=1 shows every
# command as it runs, so that the output shows where and why it failed.
if [ "${CBB_ERROR_DETAILS:-}" = 1 ]; then
	set -x
fi
failed() {
	rc=$1
	if [ "$rc" -ne 0 ] && [ "$rc" -ne 2 ] && [ "${CBB_ERROR_DETAILS:-}" != 1 ]; then
		note install.sh "failed (exit status %s). For every command it ran: CBB_ERROR_DETAILS=1, and run it again." "$rc"
	fi
}
trap 'failed $?' EXIT
here=$(cd "$(dirname "$0")" && pwd)
# The messages in the user's language (packaging/l10n.sh), read before
# LC_ALL=C below.
cbb_l10n=$here/../l10n
# shellcheck source=packaging/l10n.sh
. "$cbb_l10n.sh"
export LC_ALL=C

if [ $# -ne 1 ]; then
	echo "usage: sh install.sh path/to/cbb-mailbox" >&2
	exit 2
fi
bin=$1
# A bare file name would be looked up in PATH, not here.
case $bin in
*/*) ;;
*) bin=./$bin ;;
esac

if [ "$(id -u)" -ne 0 ]; then
	note install.sh "run it as root (sudo or doas)"
	exit 1
fi
system=
case $(uname -s) in
Linux)
	if [ -f /etc/openwrt_release ]; then
		system=openwrt
	elif command -v systemctl >/dev/null 2>&1; then
		system=linux
	else
		note install.sh "systemd is required"
		exit 1
	fi
	;;
Darwin) system=macos ;;
FreeBSD) system=freebsd ;;
*)
	note install.sh "the server runs on Linux, macOS, FreeBSD and OpenWrt"
	exit 1
	;;
esac
if ! "$bin" version >/dev/null 2>&1; then
	note install.sh "%s does not run on this machine; is it built for %s?" "$bin" "$(uname -m)"
	exit 1
fi

# put MODE SOURCE TARGET puts a file there in one step, over a program that
# runs too; OpenWrt's busybox may have no install.
put() {
	mkdir -p "${3%/*}"
	cp "$2" "$3.new"
	chmod "$1" "$3.new"
	mv -f "$3.new" "$3"
}
# taken refuses an account of that name which is another's: it would read the
# server's key.
taken() {
	note install.sh "an account named %s exists here and is not this server's; it would get the server's key. Rename or remove it, then run install.sh again." "$1"
	exit 1
}

prog=/usr/local/bin/cbb-mailbox
share=/usr/local/share/cbb-mailbox
conf=/etc/cbb-mailbox.conf
sudo="sudo "
# Each system: the account, the service, how it starts, whether it runs, and
# where its log is.
case $system in
linux)
	title="cbb mailbox server"
	pw=$(getent passwd cbb-mailbox || true)
	if [ -n "$pw" ] && [ "$(printf '%s\n' "$pw" | cut -d: -f5)" != "$title" ]; then
		taken cbb-mailbox
	fi
	put 0644 "$here/cbb-mailbox.sysusers" /etc/sysusers.d/cbb-mailbox.conf
	systemd-sysusers /etc/sysusers.d/cbb-mailbox.conf
	put 0644 "$here/cbb-mailbox.service" /etc/systemd/system/cbb-mailbox.service
	start() {
		systemctl daemon-reload
		systemctl enable -q cbb-mailbox.service
		systemctl reset-failed cbb-mailbox.service 2>/dev/null || true
		systemctl restart cbb-mailbox.service
	}
	runs() { systemctl is-active -q cbb-mailbox.service; }
	log="journalctl -u cbb-mailbox"
	;;
macos)
	# shellcheck source=packaging/macos/account.sh
	. "$here/../macos/account.sh"
	account _cbb-mailbox cbb-mailbox "CBB server"
	install -d -o _cbb-mailbox -g _cbb-mailbox -m 0700 "/Library/Application Support/cbb-mailbox"
	install -d -o _cbb-mailbox -g _cbb-mailbox -m 0750 /Library/Logs/cbb-mailbox
	plist=/Library/LaunchDaemons/tools.cbb.mailbox.plist
	put 0644 "$here/tools.cbb.mailbox.plist" "$plist"
	start() {
		launchctl bootout system/tools.cbb.mailbox 2>/dev/null || true
		# launchd refuses a service that has not gone yet.
		i=0
		until launchctl bootstrap system "$plist" 2>/dev/null; do
			i=$((i + 1))
			if [ "$i" -ge 20 ]; then
				launchctl bootstrap system "$plist"
				return
			fi
			sleep 1
		done
	}
	runs() { launchctl print system/tools.cbb.mailbox 2>/dev/null | grep -q '^[[:space:]]*state = running'; }
	log="cat /Library/Logs/cbb-mailbox/server.log"
	;;
freebsd)
	conf=/usr/local/etc/cbb-mailbox.conf
	sudo=
	if pw=$(pw usershow cbb-mailbox 2>/dev/null); then
		[ "$(printf '%s\n' "$pw" | cut -d: -f8)" = "CBB server" ] || taken cbb-mailbox
	else
		pw groupshow cbb-mailbox >/dev/null 2>&1 || pw groupadd cbb-mailbox
		pw useradd cbb-mailbox -g cbb-mailbox -d /nonexistent -s /usr/sbin/nologin -c "CBB server"
	fi
	if [ -f /usr/local/etc/rc.d/cbb_mailbox ]; then
		service cbb_mailbox onestop >/dev/null 2>&1 || true
	fi
	put 0555 "$here/cbb_mailbox" /usr/local/etc/rc.d/cbb_mailbox
	start() {
		sysrc -q cbb_mailbox_enable=YES >/dev/null
		service cbb_mailbox start
	}
	runs() { pgrep -x cbb-mailbox >/dev/null; }
	log="grep cbb-mailbox /var/log/messages"
	;;
openwrt)
	if ! command -v apk >/dev/null 2>&1; then
		note install.sh "OpenWrt 25.12 or later is required (it installs packages with apk)"
		exit 1
	fi
	prog=/usr/bin/cbb-mailbox
	share=/usr/share/cbb-mailbox
	sudo=
	# OpenWrt's functions.sh reads unset variables, such as IPKG_INSTROOT.
	set +u
	# shellcheck disable=SC1091
	. /lib/functions.sh
	gid=$(group_add_next cbb-mailbox)
	if ! user_exists cbb-mailbox; then
		user_add cbb-mailbox "" "$gid" "CBB server" /var/run/cbb-mailbox /bin/false
	fi
	set -u
	[ -f "$conf" ] || put 0644 "$here/openwrt.conf" "$conf"
	mkdir -p /etc/cbb-mailbox
	chmod 0700 /etc/cbb-mailbox
	chown cbb-mailbox:cbb-mailbox /etc/cbb-mailbox
	put 0644 "$here/../openwrt/cbb.json" /etc/capabilities/cbb-mailbox.json
	put 0644 "$here/cbb-mailbox.keep" /lib/upgrade/keep.d/cbb-mailbox
	put 0755 "$here/cbb-mailbox.init" /etc/init.d/cbb-mailbox
	start() {
		/etc/init.d/cbb-mailbox enable
		if ! ubus call service list >/dev/null 2>&1; then
			# A root file system without procd, such as a container.
			say "The server is installed; procd is not running here, so it starts at the next boot."
			exit 0
		fi
		# procd answers "Command failed: Not found" when it stops a service that
		# it does not run yet.
		if ubus call service list '{"name":"cbb-mailbox"}' 2>/dev/null | grep -q '"cbb-mailbox"'; then
			/etc/init.d/cbb-mailbox restart
		else
			/etc/init.d/cbb-mailbox start
		fi
	}
	runs() { ubus call service list '{"name":"cbb-mailbox"}' 2>/dev/null | grep -q '"running": true'; }
	log="logread -e cbb-mailbox"
	;;
esac

put 0755 "$bin" "$prog"
# uninstall.sh speaks the user's language too: only in this one, as a
# router's flash is small.
put 0755 "$here/uninstall.sh" "$share/uninstall.sh"
put 0644 "$here/../l10n.sh" "$share/l10n.sh"
rm -rf "$share/l10n"
if [ -f "$cbb_l10n/$cbb_l10n_lang.tsv" ]; then
	put 0644 "$cbb_l10n/$cbb_l10n_lang.tsv" "$share/l10n/$cbb_l10n_lang.tsv"
fi
start

# It runs once it has its link and stays up for three seconds: a server that
# does not take its settings, or finds its port taken, ends at once.
i=0
up=0
while [ "$up" -lt 3 ]; do
	sleep 1
	i=$((i + 1))
	if runs && "$prog" link localhost >/dev/null 2>&1; then
		up=$((up + 1))
	else
		up=0
	fi
	if [ "$i" -ge 30 ]; then
		note install.sh "the server does not run; its log says why: %s" "$sudo$log"
		exit 1
	fi
done

port=$(sed -n 's/^[[:space:]]*listen[[:space:]]*=[^#]*:\([0-9]*\)[[:space:]]*\(#.*\)\{0,1\}$/\1/p' "$conf" 2>/dev/null | tail -n 1)
port=${port:-8765}
say "The server runs on TCP port %s." "$port"
if ! grep -q '^[[:space:]]*client-header[[:space:]]*=' "$conf" 2>/dev/null; then
	if [ "$system" = openwrt ]; then
		say "While it runs, this router lets connections from the internet to that port."
	else
		say "Open that port to the internet in this machine's firewall, and forward it in the router if the machine is behind one."
		if [ "$system" = linux ] && ufw status 2>/dev/null | grep -q '^Status: active'; then
			echo "  sudo ufw allow $port/tcp"
		elif [ "$system" = linux ] && firewall-cmd --state >/dev/null 2>&1; then
			echo "  sudo firewall-cmd --permanent --add-port=$port/tcp && sudo firewall-cmd --reload"
		fi
	fi
fi
say "Next, print the link for the group's main device, with the name or address of this machine on the internet: %s" "${sudo}cbb-mailbox link ADDRESS"
say "To remove the server: %s" "${sudo}sh $share/uninstall.sh"
