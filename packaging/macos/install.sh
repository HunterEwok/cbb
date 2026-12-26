#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Installs cbb on a Mac:
#
#   sudo sh install.sh [--in-place] [--port N] [--home-cgnat on|off] [--auto-update on|off] [--express | --no-firewall] path/to/cbb
#
# It creates the hidden _cbb user and group, installs the binary to
# /usr/local/bin, the service as a LaunchDaemon, the server of a hub as
# another one of the hidden user _cbb-hub, and the pasteboard agent as a
# LaunchAgent, adds the user who ran sudo to the group, asks whether the
# application firewall may let the service take connections, and starts or
# restarts both. --express (CBB_FIREWALL=express) allows it without asking
# and says so, --no-firewall (CBB_FIREWALL=no) does not and prints the
# commands that would; the answer is kept for later runs. With --in-place the agent and cbb in PATH run the binary
# where it is instead of a copy, for Homebrew, whose upgrades replace it
# there: the formula's caveats pass its opt path, and running this again
# after an upgrade restarts them on the new one. The service always runs a
# copy that only root can change, since it holds the group's keys and a
# Homebrew prefix belongs to the user. --port moves the member port from 8764
# to N, kept in /etc/cbb/cbb.env as on Linux until the
# next --port; --port 8764 goes back. --home-cgnat on (or CBB_HOME_CGNAT=1)
# counts 100.64.0.0/10, the carrier-grade NAT range, as the local network
# too, kept in the same file; --home-cgnat off goes back. --auto-update
# on|off (or CBB_AUTO_UPDATE) answers whether it updates itself once a day to
# a signed release, which it asks otherwise and keeps (packaging/update.sh);
# a Homebrew copy is left to brew upgrade. uninstall.sh removes it all again.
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
# The messages in the user's language (packaging/l10n.sh).
cbb_l10n=$(cd "$(dirname "$0")" && pwd)/../l10n
# shellcheck source=packaging/l10n.sh
. "$cbb_l10n.sh"

usage() {
	echo "usage: sudo sh install.sh [--in-place] [--port N] [--home-cgnat on|off] [--auto-update on|off] [--express | --no-firewall] path/to/cbb" >&2
	exit 2
}
inplace=no
port=
cgnat=${CBB_HOME_CGNAT:-}
firewall=${CBB_FIREWALL:-ask}
auto=
while [ $# -gt 1 ]; do
	case $1 in
	--in-place) inplace=yes ;;
	--express) firewall=express ;;
	--no-firewall) firewall=no ;;
	--port)
		port=$2
		shift
		;;
	--home-cgnat)
		case $2 in
		on) cgnat=1 ;;
		off) cgnat=0 ;;
		*) usage ;;
		esac
		shift
		;;
	--auto-update)
		case $2 in
		on | off) auto=$2 ;;
		*) usage ;;
		esac
		shift
		;;
	*) usage ;;
	esac
	shift
done
[ $# -eq 1 ] || usage
case $cgnat in
'' | 0 | 1) ;;
*)
	note install.sh "CBB_HOME_CGNAT is 1 or 0, not %s" "$cgnat"
	exit 2
	;;
esac
case $firewall in
ask | express | no) ;;
yes) firewall=ask ;; # what get.sh passed before --express
*)
	note install.sh "CBB_FIREWALL is ask, express or no, not %s" "$firewall"
	exit 2
	;;
esac
case $port in
'') ;;
*[!0-9]*) usage ;;
*)
	if [ "$port" -lt 1024 ] || [ "$port" -gt 65535 ]; then
		note install.sh "--port takes a port from 1024 to 65535"
		exit 2
	fi
	;;
esac
bin=$1
# A bare file name would be looked up in PATH, not here.
case $bin in
*/*) ;;
*) bin=./$bin ;;
esac
here=$(cd "$(dirname "$0")" && pwd)
if [ "$(id -u)" -ne 0 ]; then
	note install.sh "run it with sudo"
	exit 1
fi
if ! "$bin" version >/dev/null 2>&1; then
	note install.sh "%s does not run on this Mac" "$bin"
	exit 1
fi
# A build without cgo has no pasteboard: its agent would only exit, and
# launchd start it again, over and over.
if "$bin" version | grep -q 'no pasteboard support'; then
	note install.sh "%s was built without cgo, so it cannot link this Mac's clipboard; use a release build, or build it with CGO_ENABLED=1" "$bin"
	exit 1
fi

# account NAME GROUP_TITLE TITLE makes the hidden user and group NAME, unless
# they are there.
account() {
	if ! dscl . -read "/Groups/$1" >/dev/null 2>&1; then
		# A free ID below 500, so the account stays hidden.
		id=$(dscl . -list /Groups PrimaryGroupID | awk '{print $2}' | sort -n | awk 'BEGIN{n=300} $1==n{n++} END{print n}')
		dscl . -create "/Groups/$1" PrimaryGroupID "$id"
		dscl . -create "/Groups/$1" RealName "$2"
	fi
	gid=$(dscl . -read "/Groups/$1" PrimaryGroupID | awk '{print $2}')
	if ! dscl . -read "/Users/$1" >/dev/null 2>&1; then
		uid=$(dscl . -list /Users UniqueID | awk '{print $2}' | sort -n | awk -v n="$gid" '$1==n{n++} END{print n}')
		dscl . -create "/Users/$1" UniqueID "$uid"
		dscl . -create "/Users/$1" PrimaryGroupID "$gid"
		dscl . -create "/Users/$1" UserShell /usr/bin/false
		dscl . -create "/Users/$1" NFSHomeDirectory /var/empty
		dscl . -create "/Users/$1" RealName "$3"
		dscl . -create "/Users/$1" IsHidden 1
	fi
}
name=_cbb
hubname=_cbb-hub
account "$name" cbb "CBB service"
# The user of the hub's server, which reads nothing of the service's.
account "$hubname" cbb-hub "CBB hub server"

if [ "$inplace" = yes ]; then
	# launchd takes the path as it is: absolute, and plain enough for the plists.
	run=$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")
	case $run in
	*[!A-Za-z0-9/._+-]*)
		note install.sh "--in-place needs a path of letters, digits and / . _ + -, not %s" "$run"
		exit 2
		;;
	esac
	# A copy from an install without --in-place would shadow it in PATH;
	# on an Intel Mac /usr/local/bin/cbb is Homebrew's own link.
	if [ -f /usr/local/bin/cbb ] && [ ! -L /usr/local/bin/cbb ]; then
		rm -f /usr/local/bin/cbb
	fi
else
	run=/usr/local/bin/cbb
	if [ -L "$run" ]; then
		note install.sh "%s is a link, likely Homebrew's; run this with --in-place %s" "$run" "$run"
		exit 1
	fi
	install -d -m 0755 /usr/local/bin
	install -m 0755 "$bin" "$run"
	# cbb-helper, when the archive has it, beside cbb for the agent.
	if [ -f "$(dirname "$bin")/cbb-helper" ]; then
		install -m 0755 "$(dirname "$bin")/cbb-helper" /usr/local/bin/cbb-helper
	fi
	# cbb-owner-key too, which the agent runs in the user's session: never one
	# of another release, so an archive without it takes it away.
	if [ -f "$(dirname "$bin")/cbb-owner-key" ]; then
		install -m 0755 "$(dirname "$bin")/cbb-owner-key" /usr/local/bin/cbb-owner-key
	else
		rm -f /usr/local/bin/cbb-owner-key
	fi
	# Two servers that an install of 0.6 left there and nothing runs any more.
	rm -f /usr/local/bin/cbb-forward /usr/local/bin/cbb-relay
fi
# The socket's directory: members of the group may reach the socket, and
# only the service its state.
install -d -o "$name" -g "$name" -m 0750 "/Library/Application Support/cbb"
install -d -o "$name" -g "$name" -m 0700 "/Library/Application Support/cbb/state"
install -d -o "$name" -g "$name" -m 0750 /Library/Logs/cbb
# The hub's server: its folder lets the service in to the socket, and nobody
# to its data.
install -d -o "$hubname" -g "$name" -m 0750 "/Library/Application Support/cbb-hub"
install -d -o "$hubname" -g "$hubname" -m 0700 "/Library/Application Support/cbb-hub/data"
install -d -o "$hubname" -g "$hubname" -m 0750 /Library/Logs/cbb-hub
# The service's own copy, root's, in a folder of root's beside the service's
# folder, never inside it: the service's account could rename what its own
# folder holds, so only root replaces the program that starts as the service
# and that root runs here.
service="/Library/Application Support/cbb-bin/cbb"
install -d -o root -g wheel -m 0755 "/Library/Application Support/cbb-bin"
install -o root -g wheel -m 0755 "$run" "$service.new"
mv -f "$service.new" "$service"
# The rights that confirm an admin action of the user at the screen
# (docs/design.md, "Confirming admin actions"): the service, as _cbb, cannot
# write them, and without them the system's default rule would decide.
"$service" confirm-setup "$name" || note install.sh "the rights that confirm admin actions were not written; the Mac app asks for the administrator's password instead"
# Its helper beside it, root's as well, as cbb requires of its helper.
if [ -f "${run%/*}/cbb-helper" ]; then
	install -o root -g wheel -m 0755 "${run%/*}/cbb-helper" "${service%/*}/cbb-helper.new"
	mv -f "${service%/*}/cbb-helper.new" "${service%/*}/cbb-helper"
fi

daemon=tools.cbb
agent=tools.cbb.agent
hub=tools.cbb.hub
for p in "/Library/LaunchDaemons/$daemon.plist" "/Library/LaunchDaemons/$hub.plist" "/Library/LaunchAgents/$agent.plist"; do
	exe=$service
	[ "$p" = "/Library/LaunchAgents/$agent.plist" ] && exe=$run
	sed "s|<string>/usr/local/bin/cbb</string>|<string>$exe</string>|" "$here/$(basename "$p")" >"$p.new"
	chmod 0644 "$p.new"
	mv "$p.new" "$p"
done

user=${SUDO_USER:-}
if [ -n "$user" ] && [ "$user" != root ]; then
	dseditgroup -o edit -a "$user" -t user "$name"
fi

# The settings, in the file the service and cbb read as on Linux: the ones
# given, else the ones kept from before, else the defaults (port 8764,
# 100.64.0.0/10 over the internet).
env=/etc/cbb/cbb.env
install -d -m 0755 /etc/cbb
if [ -z "$port" ]; then
	port=$(sed -n 's/^CBB_PORT=//p' "$env" 2>/dev/null | tail -n 1)
fi
port=${port:-8764}
if [ -z "$cgnat" ]; then
	cgnat=$(sed -n 's/^CBB_HOME_CGNAT=//p' "$env" 2>/dev/null | tail -n 1)
fi
[ "$cgnat" = 1 ] || cgnat=0
# CBB_INTERFACES has no option: a line set by hand stays.
interfaces=$(sed -n 's/^CBB_INTERFACES=//p' "$env" 2>/dev/null | tail -n 1)
if [ "$port" = 8764 ] && [ "$cgnat" = 0 ] && [ -z "$interfaces" ]; then
	rm -f "$env"
else
	{
		echo "# Written by cbb's install.sh; change it with install.sh --port N and --home-cgnat on|off. A CBB_INTERFACES line is kept."
		if [ "$port" != 8764 ]; then
			echo "CBB_PORT=$port"
		fi
		if [ "$cgnat" = 1 ]; then
			echo "CBB_HOME_CGNAT=1"
		fi
		if [ -n "$interfaces" ]; then
			echo "CBB_INTERFACES=$interfaces"
		fi
	} >"$env"
	chmod 0644 "$env"
fi
if [ "$cgnat" = 1 ]; then
	say "100.64.0.0/10 counts as the local network on this Mac (--home-cgnat on)."
fi

# The service takes connections from phones, other Macs and small devices at
# home. With the application firewall on, an unsigned program gets none until
# it is listed; the firewall knows the program by its real path, not a link.
# It is listed only with the user's consent, kept in firewall.answer, and
# uninstall.sh takes the entry away.
fw=/usr/libexec/ApplicationFirewall/socketfilterfw
listed=/etc/cbb/firewall
answer=/etc/cbb/firewall.answer
# Where an installation before the service's copy moved kept it, in the
# service's folder: its entry is taken by the path it always held, never by
# what the service's account may have written there.
old="/Library/Application Support/cbb/bin"
if [ -e "/Library/Application Support/cbb/firewall" ] || [ -L "/Library/Application Support/cbb/firewall" ]; then
	if [ -x "$fw" ]; then
		"$fw" --remove "$old/cbb" >/dev/null 2>&1 || true
	fi
	rm -f "/Library/Application Support/cbb/firewall"
	[ -f "$answer" ] || echo yes >"$answer"
fi
rm -rf "$old"
if [ -x "$fw" ]; then
	# An installation from before the question listed the program without
	# one: that counts as a Yes, kept from now on, so that an update never
	# takes the listing away without an answer.
	earlier=
	if [ -f "$listed" ] && [ ! -f "$answer" ]; then
		earlier=yes
	fi
	if [ -f "$listed" ]; then
		"$fw" --remove "$(cat "$listed")" >/dev/null 2>&1 || true
		rm -f "$listed"
	fi
	on=
	if "$fw" --getglobalstate 2>/dev/null | grep -q enabled; then
		on=yes
	fi
	yes=$firewall
	how=
	if [ "$yes" = express ]; then
		how=$(t " (express installation)")
	elif [ "$yes" = ask ]; then
		yes=$(cat "$answer" 2>/dev/null || true)
		how=$(t " (as answered before)")
		if [ -n "$earlier" ]; then
			yes=yes how=$(t " (kept from an earlier installation)")
		fi
	fi
	# With the firewall off, nothing needs saying: a rule answered Yes
	# before is kept current for the day it is turned on, and nothing is
	# asked.
	if [ -n "$on" ] && [ "$yes" != yes ] && [ "$yes" != no ] && [ "$yes" != express ]; then
		say "The macOS firewall is on. The group's devices reach CBB on TCP %s and find it over mDNS (UDP 5353); CBB accepts them only from the local network." "$port"
		t "Let CBB allow itself through the firewall and keep that rule current? [y/N]"
		printf ' '
		yes=
		how=
		if (: </dev/tty) 2>/dev/null; then
			reply=
			read -r reply </dev/tty || reply=
			if is_yes "$reply"; then yes=yes; else yes=no; fi
		else
			echo
			say "No terminal to answer on; taken as No."
		fi
	fi
	case $yes in
	no) echo no >"$answer" ;;
	yes | express) echo yes >"$answer" ;;
	esac
	if [ "$yes" = yes ] || [ "$yes" = express ]; then
		"$fw" --add "$service" >/dev/null
		"$fw" --unblockapp "$service" >/dev/null
		echo "$service" >"$listed"
		if [ -n "$on" ]; then
			say "The macOS firewall is on: CBB allowed itself through it%s and keeps that rule current." "$how"
		fi
	elif [ -n "$on" ]; then
		say "The macOS firewall is on and blocks CBB, so the group's devices cannot reach this Mac. To allow it, run:"
		echo "  sudo $fw --add \"$service\""
		echo "  sudo $fw --unblockapp \"$service\""
		say "Or run the installer again with --express, and CBB does it for you."
	fi
fi

# uninstall.sh stays where get.sh's download does not: beside the program,
# as on Linux.
install -d -m 0755 /usr/local/share/cbb
install -m 0644 "$here/uninstall.sh" /usr/local/share/cbb/uninstall.sh
# uninstall.sh speaks the user's language too.
install -m 0644 "$here/../l10n.sh" /usr/local/share/cbb/l10n.sh
rm -rf /usr/local/share/cbb/l10n
cp -R "$here/../l10n" /usr/local/share/cbb/l10n

# restart DOMAIN LABEL PLIST stops the job if it runs and starts it again.
# bootout returns before launchd has let the job go, and a bootstrap in that
# moment fails with "5: Input/output error", so wait for it to be gone.
restart() {
	launchctl bootout "$1/$2" 2>/dev/null || true
	for _ in $(seq 50); do
		launchctl print "$1/$2" >/dev/null 2>&1 || break
		sleep 0.2
	done
	launchctl bootstrap "$1" "$3"
}

restart system "$hub" "/Library/LaunchDaemons/$hub.plist"
restart system "$daemon" "/Library/LaunchDaemons/$daemon.plist"
# answers waits up to 10 s until the service answers on its socket: in no
# group cbb status says so, which is an answer too. A command right after
# the installer then finds it running.
answers() { # cbb
	i=0
	while [ $i -lt 40 ]; do
		out=$("$1" status 2>&1) && return 0
		case $out in *"in a group"* | *"no group"*) return 0 ;; esac
		sleep 0.25
		i=$((i + 1))
	done
	note install.sh "the service did not answer within 10 s: %s" "$out"
	return 1
}
answers "$run" || true
# How this copy came, and automatic updates.
# shellcheck source=packaging/update.sh
. "$here/../update.sh"
update_setup "$run" "$bin" "$auto"
if [ -n "$user" ] && [ "$user" != root ]; then
	restart "gui/$(id -u "$user")" "$agent" "/Library/LaunchAgents/$agent.plist"
fi
if [ "$port" != 8764 ]; then
	say "CBB uses TCP port %s instead of 8764. If a firewall on the network limits incoming connections, allow TCP %s from the local network." "$port" "$port"
fi
# An update of a device in a group keeps its group: no need to join.
if [ -f "/Library/Application Support/cbb/state/identity.json" ]; then
	say "CBB is running on TCP port %s, in its group." "$port"
else
	say "CBB is running on TCP port %s." "$port"
fi
