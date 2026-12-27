#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Removes what install.sh installed for cbb-mailbox, as root:
#
#   sh uninstall.sh [--purge]
#
# The server's key, the path of its link and its settings stay for a
# reinstall, with which the link stays the same; --purge removes them and the
# account too.
set -eu

if [ "${CBB_ERROR_DETAILS:-}" = 1 ]; then
	set -x
fi
failed() {
	rc=$1
	if [ "$rc" -ne 0 ] && [ "$rc" -ne 2 ] && [ "${CBB_ERROR_DETAILS:-}" != 1 ]; then
		note uninstall.sh "failed (exit status %s). For every command it ran: CBB_ERROR_DETAILS=1, and run it again." "$rc"
	fi
}
trap 'failed $?' EXIT
# The messages in the user's language (packaging/l10n.sh, beside this file
# where install.sh put it, or in the archive).
cbb_l10n=$(cd "$(dirname "$0")" && pwd)/l10n
[ -f "$cbb_l10n.sh" ] || cbb_l10n=${cbb_l10n%/l10n}/../l10n
# shellcheck source=packaging/l10n.sh
. "$cbb_l10n.sh"

purge=no
case ${1:-} in
'') ;;
--purge) purge=yes ;;
*)
	echo "usage: sh uninstall.sh [--purge]" >&2
	exit 2
	;;
esac
if [ "$(id -u)" -ne 0 ]; then
	note uninstall.sh "run it as root (sudo or doas)"
	exit 1
fi

conf=/etc/cbb-mailbox.conf
case $(uname -s) in
Darwin)
	data="/Library/Application Support/cbb-mailbox"
	launchctl bootout system/tools.cbb.mailbox 2>/dev/null || true
	rm -f /Library/LaunchDaemons/tools.cbb.mailbox.plist
	rm -rf /Library/Logs/cbb-mailbox
	account() {
		dscl . -delete /Users/_cbb-mailbox 2>/dev/null || true
		dscl . -delete /Groups/_cbb-mailbox 2>/dev/null || true
	}
	;;
FreeBSD)
	data=/var/db/cbb-mailbox
	conf=/usr/local/etc/cbb-mailbox.conf
	service cbb_mailbox onestop >/dev/null 2>&1 || true
	sysrc -q -x cbb_mailbox_enable 2>/dev/null || true
	rm -f /usr/local/etc/rc.d/cbb_mailbox
	account() { pw userdel cbb-mailbox 2>/dev/null || true; }
	;;
*)
	if [ -f /etc/openwrt_release ]; then
		data=/etc/cbb-mailbox
		if [ -x /etc/init.d/cbb-mailbox ]; then
			/etc/init.d/cbb-mailbox stop || true
			/etc/init.d/cbb-mailbox disable || true
		fi
		/etc/init.d/firewall reload >/dev/null 2>&1 || true
		rm -f /etc/init.d/cbb-mailbox /etc/capabilities/cbb-mailbox.json \
			/lib/upgrade/keep.d/cbb-mailbox /usr/bin/cbb-mailbox
		rm -rf /usr/share/cbb-mailbox
		# OpenWrt has no command that removes an account.
		account() { :; }
	else
		data=/var/lib/cbb-mailbox
		systemctl disable --now cbb-mailbox.service 2>/dev/null || true
		rm -f /etc/systemd/system/cbb-mailbox.service /etc/sysusers.d/cbb-mailbox.conf
		rmdir /etc/sysusers.d 2>/dev/null || true
		systemctl daemon-reload
		account() {
			userdel cbb-mailbox 2>/dev/null || true
			groupdel cbb-mailbox 2>/dev/null || true
		}
	fi
	;;
esac
rm -f /usr/local/bin/cbb-mailbox
rm -rf /usr/local/share/cbb-mailbox
if [ "$purge" = yes ]; then
	rm -rf "$data"
	rm -f "$conf"
	account
	say "The server is removed, with its key: its link does not work any more."
else
	say "The server is removed. Its key and the path of its link stay in %s for a reinstall; --purge removes them." "$data"
fi
