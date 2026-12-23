#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Removes what install.sh installed on FreeBSD, as root:
#
#   sh /usr/local/share/cbb/uninstall.sh [--purge]
#
# It stops the service and its hub's server and removes the binary, the rc.d
# scripts and their rc.conf lines, the update's cron file and cbb update's folder, the settings
# in /usr/local/etc/cbb and the firewall rules that install.sh
# added, and only those. The device's keys
# and group, in /var/db/cbb, and the folder of the hub's server,
# /var/db/cbb-hub, stay for a reinstall unless --purge; the users and groups
# cbb and cbb-hub stay too, since files may
# still belong to them.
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
# where install.sh put it, or in the archive), read
# before LC_ALL=C below.
cbb_l10n=$(cd "$(dirname "$0")" && pwd)/l10n
[ -f "$cbb_l10n.sh" ] || cbb_l10n=${cbb_l10n%/l10n}/../l10n
# shellcheck source=packaging/l10n.sh
. "$cbb_l10n.sh"
export LC_ALL=C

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

if [ -x /usr/local/etc/rc.d/cbb ]; then
	service cbb onestop >/dev/null 2>&1 || true
fi
if [ -x /usr/local/etc/rc.d/cbb_hub ]; then
	service cbb_hub onestop >/dev/null 2>&1 || true
fi
sysrc -q -x cbb_enable cbb_hub_enable >/dev/null 2>&1 || true
share=/usr/local/share/cbb
if [ -f "$share/firewall.sh" ]; then
	sh "$share/firewall.sh" close
	sh "$share/firewall.sh" hub-close
fi
rm -f /usr/local/etc/rc.d/cbb /usr/local/etc/rc.d/cbb_hub /usr/local/etc/rc.d/cbb.sh /usr/local/bin/cbb /usr/local/bin/cbb-helper /usr/local/bin/cbb-forward /usr/local/bin/cbb-relay \
	/usr/local/etc/xdg/autostart/cbb-desktop.desktop /usr/local/etc/cron.d/cbb-update
rm -rf /var/db/cbb-update
# OPNsense: without the hook, the next filter reload drops the anchor.
if [ -f /usr/local/etc/inc/plugins.inc.d/cbb.inc ]; then
	rm -f /usr/local/etc/inc/plugins.inc.d/cbb.inc
	configctl filter reload >/dev/null 2>&1 || true
fi
rm -rf "$share" /usr/local/etc/cbb /var/run/cbb /var/run/cbb-hub
if [ "$purge" = yes ]; then
	rm -rf /var/db/cbb /var/db/cbb-hub
	say "CBB is removed, with this device's keys; it left its group."
else
	say "CBB is removed. Its keys stay in /var/db/cbb for a reinstall; --purge removes them."
fi
