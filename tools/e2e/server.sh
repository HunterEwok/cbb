#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# get.sh --server on a real system, as root: it installs the server of
# packaging/mailbox, an update keeps the link, a new path makes another, wrong
# settings are told, and uninstall.sh leaves nothing.
#
#   sh server.sh RELEASE_DIR
#
# RELEASE_DIR holds get.sh as the release publishes it, the archive
# cbb-mailbox-<os>-<arch>.tar.gz and SHA256SUMS.
set -eu
rel=$1
get() { CBB_VERIFY=skip CBB_RELEASE_DIR="$rel" CBB_LANG=en sh "$rel/get.sh" --server; }
die() {
	echo "server.sh: $1" >&2
	exit 1
}

conf=/etc/cbb-mailbox.conf
prog=/usr/local/bin/cbb-mailbox
share=/usr/local/share/cbb-mailbox
user=cbb-mailbox
case $(uname -s) in
Darwin)
	data="/Library/Application Support/cbb-mailbox"
	user=_cbb-mailbox
	restart() { launchctl kickstart -k system/tools.cbb.mailbox; }
	;;
FreeBSD)
	conf=/usr/local/etc/cbb-mailbox.conf
	data=/var/db/cbb-mailbox
	restart() { service cbb_mailbox restart; }
	;;
*)
	data=/var/lib/cbb-mailbox
	restart() { systemctl restart cbb-mailbox; }
	if [ -f /etc/openwrt_release ]; then
		data=/etc/cbb-mailbox
		prog=/usr/bin/cbb-mailbox
		share=/usr/share/cbb-mailbox
		restart() { /etc/init.d/cbb-mailbox restart; }
	fi
	;;
esac
link() { "$prog" link server.example; }
# ruled tells whether fw4 lets the internet to the port; it loads the
# service's data a moment later.
ruled() {
	for _ in 1 2 3 4 5 6 7 8 9 10; do
		n=$(nft list ruleset | grep 'ubus:cbb-mailbox' | grep -c 'tcp dport 8765' || true)
		[ "$n" -ne "$1" ] || return 0
		sleep 1
	done
	die "$n rules of fw4 for the port, not $1"
}

get | tee /tmp/server.out
grep -q 'The server runs on TCP port 8765' /tmp/server.out
first=$(link)
case $first in
'cbb://server?addr=server.example%3A8765&path='*'&fp='*) ;;
*) die "the link: $first" ;;
esac
[ "$(find "$data" -prune -user "$user" -perm 700)" = "$data" ] || die "the folder is open to others than $user"
[ ! -f /etc/openwrt_release ] || ruled 1
if command -v curl >/dev/null 2>&1; then
	# Without the path nothing says what answers.
	answer=$(curl -sk -w '%{http_code}' https://127.0.0.1:8765/)
	[ "$answer" = 404 ] || die "to a stranger: $answer"
fi

get >/dev/null
[ "$(link)" = "$first" ] || die "an update changed the link"
"$prog" new-path
restart
i=0
until second=$(link 2>/dev/null); do
	i=$((i + 1))
	[ "$i" -lt 20 ] || die "no link after new-path"
	sleep 1
done
[ "$second" != "$first" ] || die "new-path kept the link"

cp "$conf" /tmp/server.conf 2>/dev/null || rm -f /tmp/server.conf
echo 'listen = nonsense' >"$conf"
if get >/tmp/server.out 2>&1; then die "a server with wrong settings was taken for one that runs"; fi
grep -q 'the server does not run; its log says why' /tmp/server.out || die "$(cat /tmp/server.out)"
if [ -f /tmp/server.conf ]; then cp /tmp/server.conf "$conf"; else rm "$conf"; fi

# A removal keeps the link for a reinstall, --purge does not.
sh "$share/uninstall.sh"
get >/dev/null
[ "$(link)" = "$second" ] || die "a reinstall changed the link"
sh "$share/uninstall.sh" --purge
[ ! -f /etc/openwrt_release ] || ruled 0
for f in "$conf" "$prog" "$share" "$data" /Library/Logs/cbb-mailbox \
	/Library/LaunchDaemons/tools.cbb.mailbox.plist /usr/local/etc/rc.d/cbb_mailbox \
	/etc/systemd/system/cbb-mailbox.service /etc/sysusers.d/cbb-mailbox.conf \
	/etc/init.d/cbb-mailbox /etc/capabilities/cbb-mailbox.json /lib/upgrade/keep.d/cbb-mailbox; do
	[ ! -e "$f" ] || die "uninstall.sh left $f"
done
if [ ! -f /etc/openwrt_release ] && id "$user" >/dev/null 2>&1; then die "uninstall.sh left the account $user"; fi
echo "server.sh: installed, updated, checked and removed"
