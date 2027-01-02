#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# CBB's labels (docs/design.md, "Labels on Linux") in enforce on a real desktop
# with AppArmor, GNOME and a graphics card, which tools/e2e/labels.sh has not.
# Over SSH, from the unpacked Linux archive with this folder beside it:
#
#   sh labels-desktop.sh look                      # what is here; changes nothing
#   sudo sh labels-desktop.sh install path/to/cbb  # puts CBB in place of the one here, in enforce
#       the person signs out, waits twenty seconds and signs in
#   sudo sh labels-desktop.sh check                # the person does what the test's window says
#
# It never restarts the computer and changes no firewall and no network: a
# second device of the group runs beside the first, reached over the loopback.
# What was here before goes to $out/before, and the results to $out.
# The window says to the person: 1, click into it; 2, allow the paste in the
# system's question, with the switch for remote control on; 3, look at CBB's
# window and its icon; 4, all is done.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
out=/var/tmp/cbb-labels-desktop
labels=/usr/local/share/cbb/labels.sh
window=/usr/local/bin/cbb-desktop
port=18764
export LC_ALL=C.UTF-8 PATH="$PATH:/usr/local/bin:/usr/sbin:/sbin"

die() {
	echo "labels-desktop.sh: $*" >&2
	exit 1
}
# The person whose desktop is on the screen.
session=
for s in $(loginctl list-sessions --no-legend | awk '{ print $1 }'); do
	case $(loginctl show-session "$s" -p Class -p Type -p Active --value | tr '\n' ' ') in
	*wayland*user*yes* | *user*wayland*yes* | *x11*user*yes*) session=$s ;;
	esac
done
person=
[ -z "$session" ] || person=$(loginctl show-session "$session" -p Name --value)
uid=
[ -z "$person" ] || uid=$(id -u "$person")
# The programs of CBB's own units, by the name that each version gave them.
units() { grep -ls '/usr/local/bin/cbb' "$1"/*."$2" 2>/dev/null || true; }
# What must not change: the firewall's rules, the addresses, the start of the system.
kept() {
	cat /etc/ufw/*.rules 2>/dev/null | cksum
	ufw status 2>/dev/null | cksum
	# The system changes the temporary ones by itself.
	ip -o addr show scope global | awk '!/ temporary / { print $2, $4 }' | sort
	cat /proc/sys/kernel/random/boot_id
}

look() {
	echo "system: $(sed -n 's/^PRETTY_NAME=//p' /etc/os-release), Linux $(uname -r), $(uname -m)"
	echo "AppArmor: $(cat /sys/module/apparmor/parameters/enabled 2>/dev/null || echo none)"
	echo "the screen: ${person:-nobody}, $([ -z "$session" ] || loginctl show-session "$session" -p Type -p Desktop -p LockedHint --value | tr '\n' ' ')"
	echo "stays after the sign-out: $(loginctl show-user "${person:-root}" -p Linger --value 2>/dev/null || true)"
	echo "graphics: $(for d in /sys/class/drm/renderD*/device/driver; do basename "$(readlink -f "$d")"; done | tr '\n' ' ')"
	echo "TPM: $(ls /dev/tpmrm0 2>/dev/null || echo none)"
	echo "GTK for the test's window: $(python3 -c 'import gi; gi.require_version("Gtk", "4.0"); from gi.repository import Gtk; print(Gtk.get_major_version(), Gtk.get_minor_version())' 2>&1 | tail -n 1)"
	echo "free in /var/tmp: $(df -h --output=avail /var/tmp | tail -n 1)"
	echo "CBB here: $(cbb version 2>/dev/null | head -n 1 || true)"
	for f in $(units /etc/systemd/system service) $(units /etc/systemd/user service) $(units /etc/xdg/autostart desktop); do
		echo "  $f"
	done
	for f in /usr/local/bin/cbb* /var/lib/cbb /etc/cbb; do
		[ ! -e "$f" ] || echo "  $f"
	done
}

install_cbb() { # BINARY
	[ -x "$1" ] || die "no program $1"
	[ -n "$person" ] || die "nobody's desktop is on the screen"
	[ ! -e "$out/before" ] || die "$out/before is there: an installation of before"
	bin=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
	[ -f "$(dirname "$bin")/packaging/linux/install.sh" ] || die "no packaging beside $bin"
	install -d -m 700 "$out" "$out/before" "$out/quiet"
	look >"$out/look.txt" 2>&1
	kept >"$out/kept"
	# Every file of the CBB of before, with its keys, which a chip of this
	# computer sealed: the copy is of use here only.
	for f in $(units /etc/systemd/system service); do
		name=$(basename "$f" .service)
		echo "$name"
		systemctl disable --now "$name.service" >/dev/null 2>&1 || true
	done >"$out/before/services"
	for f in $(units /etc/systemd/system service) $(units /etc/systemd/user service) $(units /etc/xdg/autostart desktop) \
		$(ls -d /usr/local/bin/cbb* 2>/dev/null) $(sed 's,.*,/var/lib/& /etc/& /etc/systemd/system/&.service.d,' "$out/before/services"); do
		[ -e "$f" ] || continue
		install -d "$out/before$(dirname "$f")"
		mv "$f" "$out/before$f"
	done
	systemctl daemon-reload
	# The installer finds no firewall here, and so leaves the rules alone.
	for f in ufw firewall-cmd nft iptables; do
		printf '#!/bin/sh\nexit 1\n' >"$out/quiet/$f"
		chmod 755 "$out/quiet/$f"
	done
	(cd "$(dirname "$bin")" && SUDO_USER=$person PATH="$out/quiet:$PATH" sh packaging/linux/install.sh --auto-update off --no-firewall --no-pair "$bin") || die "the installer failed"
	sh "$labels" enforce
	[ "$(sh "$labels" status)" = "AppArmor: enforce" ] || die "status: $(sh "$labels" status)"
	kept | cmp -s - "$out/kept" || die "the firewall, an address or the start of the system is another one: $(kept | diff "$out/kept" - || true)"
	echo "installed. $person signs out now, waits twenty seconds and signs in; no SSH session of $person may be open then."
}

# as runs a command in the person's session.
as() { runuser -u "$person" -- env HOME="$(getent passwd "$person" | cut -d: -f6)" XDG_RUNTIME_DIR="/run/user/$uid" DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$uid/bus" "$@"; }
other() { CBB_STATE="$out/other/state" CBB_SOCKET="$out/other/control.sock" "$out/other/cbb" "$@"; }
# within waits for a command to succeed.
within() { # SECONDS COMMAND...
	end=$(($(date +%s) + $1))
	shift
	until "$@"; do
		[ "$(date +%s)" -lt "$end" ] || return 1
		sleep 0.3
	done
}
# tell gives the window its work, and waits until it did it.
tell() { # JSON
	printf '%s' "$1" >"$tmp/do~"
	mv "$tmp/do~" "$tmp/do"
	within 20 idle
}
idle() { [ ! -e "$tmp/do" ]; }
active() { [ "$(cat "$tmp/active" 2>/dev/null)" = "$1" ]; }
holds() { [ "$(cat "$tmp/text")" = "$1" ]; }
hex() { od -An -v -tx1 | tr -d ' \n'; }
text='text/plain;charset=utf-8'
copies() { # TEXT [TYPE DATA]
	more=
	[ $# -eq 1 ] || more=",[\"$2\",\"$(printf %s "$3" | hex)\"]"
	tell "{\"copy\":[[\"$text\",\"$(printf %s "$1" | hex)\"]$more]}"
}
# clipboard wants the window to read this of the clipboard.
clipboard() { # TYPE HEX
	rm -f "$tmp/clipboard"
	tell '{"read":1}' && within 10 test -e "$tmp/clipboard" &&
		python3 -c 'import json,sys; sys.exit(json.load(open(sys.argv[1])).get(sys.argv[2]) != sys.argv[3])' "$tmp/clipboard" "$1" "$2"
}
there() { [ "$(other paste 2>/dev/null)" = "$1" ]; }
paste() { # TEXT [-enter]
	sleep 1.5 # a device takes one paste a second
	text=$1
	shift
	printf '%s' "$text" | other paste -on "$this" "$@" 2>&1
}
# pasted wants a remote paste to arrive in the window, and nothing beside it.
pasted() { # TEXT
	tell '{"clear":1}'
	answer=$(paste "$1") || return 1
	within 5 holds "$1"
}
running() { ps -eo label:50,user,args | awk '/\/usr\/local\/bin\/cbb/ && !/awk/'; }
labelled() { running | grep -qF "$1"; }

failed=0
ok() { # NAME COMMAND...
	name=$1
	shift
	answer=
	if "$@"; then
		echo "ok    $name"
	else
		failed=$((failed + 1))
		echo "FAIL  $name${answer:+: $answer}"
	fi | tee -a "$out/results.txt"
	# The pipe is a shell of its own.
	failed=$(grep -c '^FAIL' "$out/results.txt" || true)
}

programs() {
	running >"$out/programs.txt"
	labelled 'cbb-service//&unconfined (enforce)' || labelled 'cbb-service (enforce)' || return 1
	grep -qE '^cbb \(enforce\) .*cbb agent' "$out/programs.txt"
}
icon() { grep -qE '^cbb-desktop \(enforce\) ' "$out/programs.txt"; }
text_out() { copies "from here $now" && within 15 there "from here $now"; }
text_in() {
	printf %s "to here $now" | other copy
	within 15 clipboard "$text" "$(printf %s "to here $now" | hex)"
}
html_out() {
	copies "bold $now" text/html "<b>bold $now</b>" && within 15 there "bold $now" || return 1
	rm -rf "$tmp/html"
	mkdir "$tmp/html"
	other paste -o "$tmp/html" >/dev/null && grep -qrF "<b>bold $now</b>" "$tmp/html"
}
picture() {
	python3 -c 'import struct, sys, zlib
part = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
lines = b"".join(b"\0" + b"".join(bytes((x * 4, y * 4, 99)) for x in range(64)) for y in range(64))
head = struct.pack(">IIBBBBB", 64, 64, 8, 2, 0, 0, 0)
sys.stdout.buffer.write(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", head) + part(b"IDAT", zlib.compress(lines)) + part(b"IEND", b""))'
}
# The other device asks for the files of a copy, as this one's person would.
comes() { # FILE
	rm -rf "$tmp/came"
	mkdir "$tmp/came"
	chown "$person" "$tmp/came"
	as cbb paste -o "$tmp/came" >/dev/null 2>&1 && cmp -s "$1" "$tmp"/came/*
}
picture_out() {
	picture >"$tmp/p.png"
	tell "{\"copy\":[[\"image/png\",\"$(hex <"$tmp/p.png")\"]]}" && within 15 comes "$tmp/p.png"
}
file_out() {
	echo "a file $now" >"$tmp/a file.txt"
	chmod 644 "$tmp/a file.txt"
	tell "{\"copy\":[[\"files\",[\"$tmp/a file.txt\"]]]}" && within 15 comes "$tmp/a file.txt"
}
secret_stays() {
	copies "before $now" && within 15 there "before $now" || return 1
	copies "hidden $now" x-kde-passwordManagerHint secret
	sleep 6
	there "before $now"
}
asked() {
	tell '{"clear":1,"say":"2"}'
	echo "-- the person: allow the paste in the system's question (2)"
	answer=$(paste "asked $now") || true
	within 30 active no && within 180 active yes
}
enter() {
	tell '{"clear":1}'
	answer=$(paste "a line" -enter) || return 1
	sleep 2
	[ "$(
		cat "$tmp/text"
		echo .
	)" = "a line
." ]
}
over() {
	for n in 1 2 3 4; do
		copies "the copy of before $n"
		pasted "over $n" || return 1
	done
}
agent_again() {
	as systemctl --user restart cbb-agent.service
	sleep 5
	pasted "after the agent started again"
}
locked() {
	loginctl lock-session "$session"
	within 15 is_locked || return 1
	answer=$(paste "behind the lock") && return 1
	unlocked || return 1
	pasted "after the lock"
}
action_lock() {
	cbb action enable lock -yes >/dev/null
	answer=$(other action -on "$this" lock 2>&1) || return 1
	within 15 is_locked || return 1
	unlocked
}
unlocked() {
	loginctl unlock-session "$session"
	within 30 is_open && within 60 active yes && sleep 2
}
is_open() { ! is_locked; }
is_locked() { [ "$(loginctl show-session "$session" -p LockedHint --value)" = yes ]; }
terminal() { [ "$(echo "ours $now" | as cbb copy && as cbb paste)" = "ours $now" ]; }
stranger() { [ "$(as python3 "$tmp/labels-client.py" api | tail -n 1)" = refused ]; }
drawn() {
	as systemd-run --user --quiet --collect "$window" || return 1
	sleep 8
	p=$(pgrep -u "$person" -o -x cbb-desktop) || return 1
	{
		cat "/proc/$p/attr/current"
		find "/proc/$p/fd" -lname '/dev/dri/*' -printf '%l\n' | sort | uniq -c
		grep -oE '/[^ ]*(dri|gallium|vulkan|EGL|drm)[^ ]*' "/proc/$p/maps" | sort -u
	} >"$out/graphics.txt" 2>&1
	grep -q /dev/dri/render "$out/graphics.txt"
}
modes() {
	for m in observe enforce; do
		sh "$labels" "$m" >/dev/null 2>&1 || return 1
		within 40 labelled "cbb-desktop ($([ $m = observe ] && echo complain || echo enforce))" || return 1
		within 40 labelled "cbb ($([ $m = observe ] && echo complain || echo enforce))" || return 1
	done
}
# What the system kept CBB from.
denials() { journalctl -k -o cat --no-pager --since "$start" | grep -E 'apparmor="(DENIED|ALLOWED)".*(profile|peer|label)="cbb' | sed -E 's/audit\([^)]*\)//; s/pid=[0-9]+//g' | sort | uniq -c; }
clean() { [ ! -s "$out/denials.txt" ]; }

second() {
	install -d -m 700 "$out/other" "$out/other/state"
	if ! other status >/dev/null 2>&1; then
		cp /usr/local/bin/cbb "$out/other/cbb"
		# Not through other, whose number would be a shell's.
		CBB_NAME=second CBB_STATE="$out/other/state" CBB_SOCKET="$out/other/control.sock" \
			"$out/other/cbb" service -port "$port" >"$out/other/log" 2>&1 9>&- &
		echo $! >"$out/other/pid"
		within 20 other status >/dev/null 2>&1 || die "no second device: $(tail -n 3 "$out/other/log")"
	fi
	# It runs as root and wrote polkit's actions for itself.
	cbb confirm-setup cbb
}
in_chip() { cbb status | grep -F '(this device)' | grep -q ' hardware '; }
digits() { code=$(tr -d '\033' <"$tmp/pair" | grep -oE '^ +[0-9]{4} [0-9]{4}$') && [ -n "$code" ]; }
online() { this=$(other status | awk 'length($NF) == 64 && !/this device/ && / online / { print $NF }') && [ -n "$this" ]; }
pairs() {
	online && return 0
	case $(cbb status 2>&1) in
	*'Not in a group'*)
		# What it says has the recovery key, and goes with the folder.
		[ -e /dev/tpmrm0 ] || set -- -keys-in-file
		(umask 077 && cbb new -yes "$@" >"$tmp/new" 2>&1) || die "no group: $(tail -n 1 "$tmp/new")"
		;;
	esac
	other pair </dev/null >"$tmp/pair" 2>&1 &
	joining=$!
	within 60 digits || die "no digits: $(tail -n 3 "$tmp/pair")"
	mkfifo "$tmp/typed"
	timeout 90 cbb pair -code <"$tmp/typed" >"$tmp/asked" 2>&1 &
	pairing=$!
	exec 7>"$tmp/typed"
	echo "$code" >&7
	within 60 grep -q '\[y/N\]' "$tmp/asked" || die "the devices do not find each other: $(tail -n 3 "$tmp/asked")"
	echo yes >&7
	exec 7>&-
	wait "$pairing" || die "no pair: $(tail -n 3 "$tmp/asked")"
	wait "$joining" || die "the second device did not come in: $(tail -n 3 "$tmp/pair")"
	within 60 online || die "the second device does not see this one"
}

finish() {
	[ -z "${tmp:-}" ] || as systemctl --user stop cbb-labels-window.service 2>/dev/null || true
	if [ -f "$out/other/pid" ]; then
		second=$(cat "$out/other/pid")
		kill "$second" 2>/dev/null || true
		wait "$second" 2>/dev/null || true
		rm -f "$out/other/pid"
	fi
	[ -z "${tmp:-}" ] || rm -rf "$tmp"
}

check() {
	[ -f "$out/kept" ] || die "run install first"
	[ -n "$person" ] || die "nobody's desktop is on the screen"
	exec 9>"$out/lock"
	flock -n 9 || die "another check runs"
	start=$(date '+%Y-%m-%d %H:%M:%S')
	now=$(date +%H%M%S)
	: >"$out/results.txt"
	tmp=$(mktemp -d /var/tmp/cbb-labels-window.XXXXXX)
	chown "$person" "$tmp"
	install -m 644 "$here/labels-client.py" "$here/labels-window.py" "$tmp/"
	trap finish EXIT
	trap 'exit 1' INT TERM

	ok "the service and the agent run under their labels" within 60 programs
	ok "the icon came by itself after the sign-in, under its label" icon
	agent=$(pgrep -u "$person" -o -f '^/usr/local/bin/cbb agent') || die "no agent runs for $person"
	case " $(sed -n 's/^Groups:[[:space:]]*//p' "/proc/$agent/status") " in
	*" $(getent group cbb | cut -d: -f3) "*) ;;
	*) die "$person's session began before the group cbb: sign out, wait twenty seconds, sign in" ;;
	esac
	second
	pairs
	[ ! -e /dev/tpmrm0 ] || ok "the computer's chip keeps the key of the group" in_chip
	cbb paste-receive on -enter >/dev/null
	as systemd-run --user --quiet --collect --unit=cbb-labels-window python3 "$tmp/labels-window.py" "$tmp"
	within 30 test -e "$tmp/active" || die "the test's window did not open"
	tell '{"say":"1"}'
	echo "-- the person: click into the window «CBB test» (1)"
	within 300 active yes || die "nobody clicked into the window"
	sleep 2

	ok "a text goes to the group" text_out
	ok "a text comes from the group" text_in
	ok "formatted text goes to the group" html_out
	ok "a picture is read" picture_out
	ok "a file is read" file_out
	ok "a secret stays here" secret_stays
	ok "cbb copy and cbb paste as the person" terminal
	ok "another program of the person's is refused" stranger
	if ! pasted "first $now"; then
		ok "the system asks the person about a paste" asked
	fi
	tell '{"say":"…"}'
	ok "a remote paste arrives" pasted "first $now"
	ok "with Enter" enter
	ok "four pastes over a copy of the person's" over
	ok "without a question after the agent started again" agent_again
	ok "refused on the locked screen, and the first after it arrives" locked
	ok "the action that locks the screen" action_lock
	tell '{"say":"3"}'
	echo "-- the person: look at CBB's window and its icon in the top bar (3)"
	ok "CBB's window uses the graphics card" drawn
	sleep 15
	ok "the window and the agent come back after each change of the mode" modes
	denials >"$out/denials.txt" || true
	ok "the system kept CBB from nothing" clean
	journalctl -u cbb -o cat --no-pager --since "$start" >"$out/service.txt"
	as journalctl --user -u cbb-agent -o cat --no-pager --since "$start" >"$out/agent.txt" 2>&1 || true
	journalctl -k -o cat --no-pager --since "$start" | grep -F 'apparmor=' >"$out/apparmor.txt" || true
	ok "the firewall, the addresses and the start of the system are as before" unchanged
	tell '{"say":"4"}' || true
	sleep 3
	echo "$(grep -c '^ok' "$out/results.txt") of $(grep -cE '^(ok|FAIL)' "$out/results.txt"); $(sh "$labels" status)"
	echo "the results: $out/*.txt; back: sudo sh $labels observe, or off"
	[ "$failed" = 0 ]
}
unchanged() { kept | cmp -s - "$out/kept"; }

case ${1:-} in
look) look ;;
install)
	if [ "$(id -u)" -ne 0 ] || [ $# -ne 2 ]; then die "sudo sh labels-desktop.sh install path/to/cbb"; fi
	install_cbb "$2"
	;;
check)
	[ "$(id -u)" -eq 0 ] || die "sudo sh labels-desktop.sh check"
	check
	;;
*)
	echo "usage: sh labels-desktop.sh look | sudo sh labels-desktop.sh install path/to/cbb | sudo sh labels-desktop.sh check" >&2
	exit 2
	;;
esac
