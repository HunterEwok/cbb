#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# CBB's labels (docs/design.md, "Labels on Linux") on the kernel of this
# computer, with AppArmor or SELinux's targeted policy. It installs cbb as its
# users do, asks the service as a program without the label, with it and with
# one it gave itself, in each mode of labels.sh, and removes everything. In place
# of the app's window, which needs GTK and a desktop, runs a program in its file:
#
#   sudo sh tools/e2e/labels.sh path/to/cbb    # cbb-helper beside it
#
# For a computer that exists only for this: it makes a group, a user and a rule
# of polkit's that says yes in the person's place. Needs python3 and polkit.
set -eu

cd "$(dirname "$0")/../.."
bin=$1
user=cbb-labels
client=/usr/local/libexec/cbb-labels-client.py
window=/usr/local/bin/cbb-desktop
by=python3
labels=/usr/local/share/cbb/labels.sh
rule=/etc/polkit-1/rules.d/10-cbb-labels-test.rules
tmp=$(mktemp -d)
chmod 755 "$tmp"
export LC_ALL=C.UTF-8 PATH="$PATH:/usr/local/bin:/usr/sbin"

die() {
	echo "labels.sh: $*" >&2
	journalctl -u cbb --no-pager -n 40 >&2 || true
	exit 1
}
step() { echo "== $*"; }
[ ! -e /var/lib/cbb ] || die "cbb was installed here before"

if [ "$(cat /sys/module/apparmor/parameters/enabled 2>/dev/null)" = Y ]; then
	system=AppArmor
	service_label=cbb-service
elif [ "$(getenforce 2>/dev/null)" = Enforcing ]; then
	system=SELinux
	service_label=:cbb_t:
else
	die "neither AppArmor nor an enforcing SELinux here"
fi
echo "$system on $(uname -r)"

knob=/proc/sys/kernel/apparmor_restrict_unprivileged_unconfined
was=$(cat "$knob" 2>/dev/null || true)
cleanup() {
	[ -z "$was" ] || echo "$was" >"$knob"
	[ "$system" = AppArmor ] || setenforce 1
	pkill -u "$user" 2>/dev/null || true
	pkill -f "^$tmp/other/cbb" 2>/dev/null || true
	shutdown -c 2>/dev/null || true
	ip link del cbb-labels 2>/dev/null || true
	ip netns del cbb-labels 2>/dev/null || true
	[ ! -f /usr/local/share/cbb/uninstall.sh ] || sh /usr/local/share/cbb/uninstall.sh --purge >/dev/null 2>&1 || true
	rm -rf "$tmp" "$client" "$window" "$rule" /etc/apparmor.d/local/cbb-service
	userdel -rf "$user" >/dev/null 2>&1 || true
}
trap cleanup EXIT

# as runs a command as the test's user, in root's own SELinux domain, which is
# that of a user's login too. A system may set the XDG folders for everyone, to
# those of another user.
as() {
	runuser -u "$user" -- env -u XDG_CONFIG_HOME -u XDG_STATE_HOME -u XDG_DATA_HOME -u XDG_CACHE_HOME \
		HOME="$tmp/home" XDG_RUNTIME_DIR="$tmp/home" TMUX="$tmp/none,1,0" "$@"
}
# asks wants the last line that the client, which $by runs, prints to be this.
asks() { # ANSWER ARGS...
	want=$1
	shift
	out=$(as "$by" "$client" "$@" </dev/null 2>&1) || true
	case $(echo "$out" | tail -n 1) in "$want"*) ;; *) die "a program that asks $* ($by): $(echo "$out" | tr '\n' ' '), not $want" ;; esac
}
# until_ok waits for a command to succeed.
until_ok() {
	i=0
	until "$@"; do
		i=$((i + 1))
		[ "$i" -lt 150 ] || die "never came: $*"
		sleep 0.2
	done
}
says() { journalctl -u cbb -o cat --no-pager --after-cursor="$cursor" | grep -qF "$1"; }
mark() { cursor=$(journalctl -u cbb -n 1 -o cat --show-cursor --no-pager | sed -n 's/^-- cursor: //p'); }
may_paste() { ! cbb paste-receive | grep -q 'Nothing here can paste yet'; }
may_not_paste() { ! may_paste; }

# offers starts a program that offers to take pastes, and waits until the
# service took the offer, or said that it does not.
offers() { # taken|refused COMMAND...
	want=$1
	shift
	mark
	: >"$tmp/log"
	mkfifo "$tmp/stop"
	(as "$@" <"$tmp/stop" >"$tmp/log" 2>&1 || true) &
	exec 9>"$tmp/stop"
	if [ "$want" = taken ]; then
		until_ok may_paste
		if says 'it gets neither'; then die "the service took the offer and logged that it did not: $*"; fi
	else
		until_ok says 'it gets neither'
		may_not_paste || die "the service took an offer of $*"
	fi
	pid=$(pgrep -u "$user" -n -f 'paste-helper tmux|labels-client.py.* offer') || die "no $* runs: $(cat "$tmp/log")"
	[ -z "${debugged:-}" ] || asks "$debugged" debug "$pid"
	exec 9>&-
	pkill -u "$user" -f 'paste-helper tmux' || true
	wait
	rm "$tmp/stop"
	until_ok may_not_paste
}
# lives keeps programs of CBB's running while "$@" changes the labels under
# them and under the service, which leaves no process that nobody may end.
lives() {
	mkfifo "$tmp/live"
	(as cbb paste-helper tmux <"$tmp/live" >/dev/null 2>&1 || true) &
	(as "$window" "$client" offer <"$tmp/live" >/dev/null 2>&1 || true) &
	exec 8>"$tmp/live"
	until_ok may_paste
	until_ok pgrep -x cbb-desktop >/dev/null
	"$@" 8>&-
	case $* in
	update) pgrep -x cbb-desktop >/dev/null || die "an update that changed no label ended the window" ;;
	*) if pgrep -x cbb-desktop >/dev/null; then die "the window kept its label through $*"; fi ;;
	esac
	left=$(ps -eo label=,pid=,args= | awk '$1 ~ /:unlabeled_t:/')
	[ -z "$left" ] || die "processes that nobody may end stayed after $*: $left"
	exec 8>&-
	wait
	rm "$tmp/live"
}
mode() {
	sh "$labels" "$1"
	# In one pipe with systemctl, its service may not have taken its label yet.
	until_ok cbb status >/dev/null 2>&1
}
runs_as() { ps -o label= -p "$(systemctl show -p MainPID --value cbb)"; }
# A change that only the person may make: of itself it is refused, whatever
# the label, and with a yes it goes.
confirms() {
	rm -f "$rule"
	if out=$(as cbb paste-receive on 2>&1); then die "a change went through without the person: $out"; fi
	case $out in *'cannot confirm the admin action'*) ;; *) die "without the person: $out" ;; esac
	cat >"$rule" <<-EOF
		polkit.addRule(function(action, subject) {
		  if (action.id.indexOf("tools.cbb.") == 0 && subject.user == "$user") return polkit.Result.YES;
		});
	EOF
	chmod 644 "$rule"
	i=0
	# polkit reads the rule again on its own, a moment later.
	until out=$(as cbb paste-receive on 2>&1); do
		i=$((i + 1))
		[ "$i" -lt 20 ] || die "the person's yes does not count: $out"
		sleep 0.5
	done
}
# other runs cbb as a second device, in a network of its own beside this one
# and without a label.
other() { ip netns exec cbb-labels env CBB_STATE="$tmp/other/state" CBB_SOCKET="$tmp/other/control.sock" "$tmp/other/cbb" "$@"; }
pairs() {
	ip netns add cbb-labels
	ip link add cbb-labels type veth peer name cbb-other
	ip link set cbb-other netns cbb-labels
	ip addr add 192.168.77.1/24 dev cbb-labels
	ip link set cbb-labels up
	ip netns exec cbb-labels ip addr add 192.168.77.2/24 dev cbb-other
	ip netns exec cbb-labels ip link set cbb-other up
	ip netns exec cbb-labels ip link set lo up
	install -d -m 700 "$tmp/other" "$tmp/other/state"
	cp "$bin" "$tmp/other/cbb"
	other service >"$tmp/other/log" 2>&1 &
	until_ok other status >/dev/null 2>&1
	# The second one runs as root and wrote polkit's actions for itself.
	cbb confirm-setup cbb
	other pair </dev/null >"$tmp/other/pair" 2>&1 &
	joining=$!
	until_ok shows_digits
	mkfifo "$tmp/typed"
	timeout 60 cbb pair -code <"$tmp/typed" >"$tmp/asked" 2>&1 &
	pairing=$!
	exec 7>"$tmp/typed"
	echo "$digits" >&7
	# The question comes once it found the other device.
	until_ok grep -q '\[y/N\]' "$tmp/asked"
	echo yes >&7
	exec 7>&-
	wait "$pairing" || die "no pair: $(tail -n 3 "$tmp/asked")"
	# A device that came in lets its service reach the group's server and starts
	# it again. The second one does that to the only cbb.service here.
	wait "$joining" || die "the second device did not come in: $(tail -n 3 "$tmp/other/pair")"
	until_ok cbb status >/dev/null 2>&1
	until_ok both_here
}
shows_digits() {
	digits=$(tr -d '\033' <"$tmp/other/pair" | grep -oE '^ +[0-9]{4} [0-9]{4}$') && [ -n "$digits" ]
}
both_here() {
	this=$(other status | awk 'length($NF) == 64 && !/this device/ && / online / { print $NF }') && [ -n "$this" ]
}
got() { [ "$("$1" paste 2>/dev/null)" = "$2" ]; }

# What CBB itself was kept from, or would be in enforce.
denials() {
	{
		journalctl -o cat --no-pager --since "$start" _TRANSPORT=kernel + _TRANSPORT=audit
		cat /var/log/audit/audit.log 2>/dev/null || true
	} | if [ "$system" = AppArmor ]; then
		grep -E 'apparmor="(DENIED|ALLOWED)".*profile="cbb'
	else
		# Not what the test's own runcon asks for.
		grep -E 'avc: +denied.*(scontext=[^ ]*:cbb_(t|client_t|desktop_t|label_t):|scontext=[^ ]*:init_t:[^ ]* tcontext=[^ ]*:cbb_)' |
			grep -v 'comm="runcon"'
	fi | sort -u || true
}

start=$(date '+%Y-%m-%d %H:%M:%S')
[ ! -f /var/log/audit/audit.log ] || : >/var/log/audit/audit.log
step "install.sh labels the programs and only observes"
CBB_FIREWALL=no sh packaging/linux/install.sh --auto-update off --no-pair "$bin" >"$tmp/out" 2>&1 || die "$(cat "$tmp/out")"
if grep -q '^labels.sh: ' "$tmp/out"; then die "$(cat "$tmp/out")"; fi
[ "$(sh "$labels" status)" = "$system: observe" ] || die "status: $(sh "$labels" status)"
useradd -M -G cbb "$user"
install -d -o "$user" -m 700 "$tmp/home"
install -D -m 755 tools/e2e/labels-client.py "$client"
cp "$(python3 -c 'import os, sys; print(os.path.realpath(sys.executable))')" "$window"
chmod 755 "$window"
install -o "$user" -m 755 "$window" "$tmp/home/cbb-desktop"
until_ok cbb status >/dev/null 2>&1
case $(runs_as) in *"$service_label"*) ;; *) die "the service runs as $(runs_as)" ;; esac
echo "the service runs as $(runs_as)"
cbb new -yes -keys-in-file >/dev/null
cbb paste-receive on >/dev/null
mark
asks answered api
until_ok says 'it is let through while labels are only observed'
offers taken python3 "$client" offer
offers taken cbb paste-helper tmux
confirms

step "enforce refuses a program without the label, and takes cbb"
mode enforce
mark
asks refused api
until_ok says 'api/client (REFUSED)'
offers refused python3 "$client" offer
offers taken cbb paste-helper tmux
by=$window
asks answered api
offers taken "$window" "$client" offer
by=$tmp/home/cbb-desktop
asks refused api
by=python3
[ "$(echo ours | as cbb copy && as cbb paste)" = ours ] || die "cbb copy and cbb paste as a user"
[ "$(python3 "$client" api | tail -n 1)" = answered ] || die "root was refused"
confirms

step "the service reaches another device, and the system's tools for quick actions"
: >"$tmp/asked"
pairs
echo "from here" | cbb copy
until_ok got other "from here"
echo "from there" | other copy
until_ok got cbb "from there"
head -c 300000 /dev/urandom >"$tmp/file"
other send -on "$this" "$tmp/file" >/dev/null
install -d "$tmp/came"
until_ok cbb paste -o "$tmp/came" >/dev/null 2>&1
cmp "$tmp/file" "$tmp/came/file"
for action in lock reboot cancel-shutdown; do
	cbb action enable "$action" -yes >/dev/null
	sleep 1.1 # one action a second from one device
	other action -on "$this" "$action"
	[ "$action" != reboot ] || [ -e /run/systemd/shutdown/scheduled ] || die "no reboot is planned"
done
[ ! -e /run/systemd/shutdown/scheduled ] || die "the reboot was not called off"
pkill -f "^$tmp/other/cbb"

if [ "$system" = AppArmor ]; then
	if [ -n "$was" ]; then
		# The known limit (docs/threat-model.md): without this setting of the
		# system's a program may give itself the label.
		step "a label that a program gave itself"
		echo 0 >"$knob"
		asks answered --become cbb api
		asks answered --become cbb-desktop api
		echo 1 >"$knob"
		# With it the service starts under two labels too, its own and systemd's.
		mode enforce >/dev/null
		mark
		asks refused api
		asks refused --become cbb api
		asks refused --become cbb-desktop api
		until_ok says 'has the label cbb//&unconfined (enforce)'
		offers refused python3 "$client" --become cbb offer
		echo "$was" >"$knob"
	fi
	step "a profile that only complains is none to an enforcing service"
	sed 's/^profile cbb .*flags=(/&complain,/' packaging/linux/apparmor/cbb | apparmor_parser -r -K
	offers refused cbb paste-helper tmux
	says 'has the label cbb (complain)' || die "the refused label is another one"
	sed 's/^profile cbb-desktop .*flags=(/&complain,/' packaging/linux/apparmor/cbb | apparmor_parser -r -K
	offers refused "$window" "$client" offer
	says 'has the label cbb-desktop (complain)' || die "the refused label is another one"
	offers taken cbb paste-helper tmux
	apparmor_parser -r -K packaging/linux/apparmor/cbb
else
	step "nobody takes the label or its program file"
	for domain in cbb_client_t cbb_desktop_t; do
		if as runcon -t "$domain" python3 "$client" api >"$tmp/log" 2>&1; then die "a program took $domain: $(cat "$tmp/log")"; fi
	done
	for who in as env; do
		for type in cbb_exec_t cbb_desktop_exec_t; do
			cp "$bin" "$tmp/home/mine"
			chown "$user" "$tmp/home/mine"
			if $who chcon -t "$type" "$tmp/home/mine" 2>/dev/null; then die "a program put $type on a file of its own"; fi
		done
	done
	debugged=refused
	offers taken cbb paste-helper tmux
	offers taken "$window" "$client" offer
	debugged=
	restorecon -RF /usr/local/bin
	case $(stat -c %C /usr/local/bin/cbb) in *:cbb_exec_t:*) ;; *) die "restorecon took the label off cbb" ;; esac
	case $(stat -c %C "$window") in *:cbb_desktop_exec_t:*) ;; *) die "restorecon took the label off the window" ;; esac
	step "a permissive SELinux keeps nobody out, so the service refuses nobody"
	setenforce 0
	asks answered api
	setenforce 1
	asks refused api
fi
step "an update keeps the choice"
update() { CBB_FIREWALL=no sh packaging/linux/install.sh --auto-update off --no-pair "$bin" >"$tmp/out" 2>&1 || die "$(cat "$tmp/out")"; }
lives update
if grep -E '^(labels.sh|install): ' "$tmp/out"; then die "the update says more than it should"; fi
until_ok cbb status >/dev/null 2>&1
[ "$(sh "$labels" status)" = "$system: enforce" ] || die "status: $(sh "$labels" status)"
asks refused api

step "a change that the system does not take leaves the labels as they were"
cp -r /usr/local/share/cbb "$tmp/broken"
for f in "$tmp"/broken/apparmor/cbb "$tmp"/broken/selinux/cbb.cil; do echo '(nonsense' >>"$f"; done
broken() { # MODE
	if sh "$tmp/broken/labels.sh" "$1" >"$tmp/out" 2>&1; then die "labels.sh took broken profiles: $(cat "$tmp/out")"; fi
	grep -q '^labels.sh: ' "$tmp/out" || die "labels.sh does not say what is wrong: $(cat "$tmp/out")"
	until_ok cbb status >/dev/null 2>&1
}
broken observe
grep -qx 'labels.sh: the labels stay as they were: enforce' "$tmp/out" || die "labels.sh does not say what is left: $(cat "$tmp/out")"
[ "$(sh "$labels" status)" = "$system: enforce" ] || die "status: $(sh "$labels" status)"
asks refused api
offers taken cbb paste-helper tmux
if [ "$system" = SELinux ]; then
	# An update brings a new file, which the module of before lets run.
	cp "$bin" /usr/local/bin/cbb.new
	chmod 755 /usr/local/bin/cbb.new
	mv -f /usr/local/bin/cbb.new /usr/local/bin/cbb
	sh "$tmp/broken/labels.sh" setup >/dev/null 2>&1 || die "a broken module stopped the setup"
	case $(stat -c %C /usr/local/bin/cbb) in *:cbb_exec_t:*) ;; *) die "the new cbb has no label" ;; esac
fi
# What was chosen comes with the next setup that works.
sh "$labels" setup
[ "$(sh "$labels" status)" = "$system: observe" ] || die "status: $(sh "$labels" status)"
if [ "$system" = AppArmor ]; then
	# The modes of the profiles as the system loads them at its start.
	loaded() { grep '^cbb' /sys/kernel/security/apparmor/profiles | sort; }
	for wanted in observe enforce; do
		mode "$wanted"
		before=$(loaded)
		apparmor_parser -R /etc/apparmor.d/cbb
		systemctl reload apparmor
		if [ -z "$before" ] || [ "$(loaded)" != "$before" ]; then die "$wanted came back as: $(loaded), not $before"; fi
	done
	# The reload took the labels off what ran.
	mode enforce
else
	step "labels.sh waits for another program that changes the policy"
	held() {
		code=0
		flock -n -E 9 "$1" true || code=$?
		[ "$code" = 9 ]
	}
	lock=/var/lib/selinux/targeted/semanage.trans.LOCK
	flock "$lock" sleep 12 &
	until_ok held "$lock"
	mode enforce
	if held "$lock"; then die "it did not wait for the other program"; fi
	wait $!
fi
[ "$(sh "$labels" status)" = "$system: enforce" ] || die "status: $(sh "$labels" status)"
asks refused api
kept=$(denials)

step "off: the group decides alone"
lives mode off
case $(runs_as) in *"$service_label"*) die "the service kept its label" ;; esac
sh "$labels" setup
if [ -e /etc/apparmor.d/cbb ]; then die "setup put the profiles back after off"; fi
mark
asks answered api
offers taken python3 "$client" offer
if says label; then die "the service speaks of labels without any"; fi

step "without labels, what the system does not take leaves none"
broken enforce
[ "$(sh "$labels" status)" = "$system: off" ] || die "status: $(sh "$labels" status)"
[ ! -e /etc/apparmor.d/cbb ] || die "broken profiles stayed"
asks answered api

[ -z "$kept" ] || die "the system kept CBB from:
$kept"
step "uninstall.sh takes the profiles away"
mode observe
lives sh /usr/local/share/cbb/uninstall.sh --purge >/dev/null
if [ "$system" = AppArmor ]; then
	if grep -q '^cbb' /sys/kernel/security/apparmor/profiles; then die "profiles stayed loaded"; fi
elif semodule -l | grep -q '^cbb'; then
	die "the module stayed"
fi
echo "labels.sh: $system labels CBB's programs, and the service goes by it"
