#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Answers the maintainer's /status in the alerts' Telegram chat with the
# state of cbb.tools at this moment (site/README.md, "The server"). Run
# by cbb-alert-bot.service as /usr/local/lib/cbb/cbb-alert-bot.sh,
# without root: it asks Telegram for new messages with a long poll, so
# the server opens no port, answers only CBB_ALERT_CHAT, and only reads.
# /help lists the commands; every other message is left unanswered.
#
# The token, the chat and the language come from the alerts' settings
# (site/deploy/cbb-alert.sh), handed over as the credential alert.env; the
# texts from CBB_ALERT_L10N. A failed call to Telegram goes to the journal,
# with Telegram's answer when CBB_ALERT_DEBUG=1. CBB_ALERT_WWW is the
# site's directory whose status/traffic.json and signed files /status reads
# (/srv/cbb.tools by default).
set -eu

set -a
# shellcheck disable=SC1091 # systemd's credential, the maintainer's file
. "${CREDENTIALS_DIRECTORY:?run by cbb-alert-bot.service}/alert.env"
set +a
: "${CBB_ALERT_TOKEN:?no CBB_ALERT_TOKEN in alert.env}" "${CBB_ALERT_CHAT:?no CBB_ALERT_CHAT in alert.env}"
L10N=${CBB_ALERT_L10N:-/usr/local/share/cbb/alert}
WWW=${CBB_ALERT_WWW:-/srv/cbb.tools}
STATE=${STATE_DIRECTORY:-/var/lib/cbb-alert-bot}/offset
lang=${CBB_ALERT_LANG:-${LC_ALL:-${LC_MESSAGES:-${LANG:-en}}}}
lang=${lang%%_*}
lang=${lang%%.*}
[ -f "$L10N/$lang.tsv" ] || lang=en

# text_in LANGUAGE KEY prints KEY's text in LANGUAGE, or in English.
text_in() {
	t=$(awk -F '\t' -v k="$2" '$1 == k { print $2; exit }' "$L10N/$1.tsv" 2>/dev/null)
	[ -n "$t" ] || t=$(awk -F '\t' -v k="$2" '$1 == k { print $2; exit }' "$L10N/en.tsv")
	printf '%s' "${t:-$2}"
}

text() {
	text_in "$lang" "$1"
}

# call METHOD [curl arguments] calls the Bot API and prints its answer;
# the token goes to curl on standard input, not on the command line.
call() {
	m=$1
	shift
	printf 'url = "https://api.telegram.org/bot%s/%s"\n' "$CBB_ALERT_TOKEN" "$m" |
		curl -sS -K - --max-time 70 "$@"
}

say() {
	echo "cbb-alert-bot: $1" >&2
}

now=$(date +%s)

# mark LEVEL prints the mark of a level: 0 fine, 1 close to a limit, 2
# past it.
mark() {
	case $1 in
	0) printf '✅' ;;
	1) printf '🟡' ;;
	*) printf '🔴' ;;
	esac
}

# level VALUE WARN BAD prints 0, 1 or 2 for a value that is worse when it
# grows; levelfew for one that is worse when it shrinks.
level() {
	awk -v v="$1" -v w="$2" -v b="$3" 'BEGIN { print (v >= b) ? 2 : (v >= w) ? 1 : 0 }'
}
levelfew() {
	awk -v v="$1" -v w="$2" -v b="$3" 'BEGIN { print (v < b) ? 2 : (v < w) ? 1 : 0 }'
}

# ago SECONDS prints how long ago a moment was, in minutes, hours or days.
ago() {
	d=$((now - $1))
	if [ "$d" -lt 3600 ]; then
		printf '%s %s' $((d / 60)) "$(text unit.min)"
	elif [ "$d" -lt 172800 ]; then
		printf '%s %s' $((d / 3600)) "$(text unit.h)"
	else
		printf '%s %s' $((d / 86400)) "$(text unit.d)"
	fi
}

# left NAME SECONDS WARN BAD prints a line of how many days NAME has left.
left() {
	n=$((($2 - now) / 86400))
	printf '%s %s: %s %s\n' "$(mark "$(levelfew "$n" "$3" "$4")")" "$1" "$n" "$(text unit.d)"
}

# esc escapes what Telegram's HTML would read as markup.
esc() {
	sed 's/&/\&amp;/g; s/</\&lt;/g; s/>/\&gt;/g'
}

body() {
	cores=$(nproc)
	read -r l1 l5 _ </proc/loadavg
	printf '<b>%s</b>\n' "$(text status.resources)"
	printf '%s %s: %s %s %s %s\n' "$(mark "$(level "$l5" "$cores" $((cores * 2)))")" "$(text status.load)" "$l1" \
		"$(text status.of)" "$cores" "$(text status.cores)"
	mem=$(free | awk '/^Mem:/ { printf "%d", ($2 - $7) * 100 / $2 }')
	swap=$(free | awk '/^Swap:/ { printf "%d", ($2 > 0) ? $3 * 100 / $2 : 0 }')
	printf '%s %s: %s%%' "$(mark "$(level "$mem" 80 90)")" "$(text status.memory)" "$mem"
	[ "$(free | awk '/^Swap:/ { print $2 }')" -gt 0 ] && printf ', %s %s%%' "$(text status.swap)" "$swap"
	echo
	disk=$(df -P / | awk 'NR == 2 { sub("%", "", $5); print $5 }')
	free_gb=$(df -P -B1 / | awk 'NR == 2 { printf "%.0f", $4 / 1e9 }')
	printf '%s %s: %s%%, %s %s %s\n' "$(mark "$(level "$disk" 75 85)")" "$(text status.disk)" "$disk" \
		"$(text status.free)" "$free_gb" "$(text unit.gb)"
	if gb=$(jq -r '.day_bytes / 1e9 * 10 | round / 10' "$WWW/status/traffic.json" 2>/dev/null); then
		pct=$(awk -v g="$gb" 'BEGIN { printf "%d", g / 10 }')
		printf '%s %s: %s %s, %s%% %s\n' "$(mark "$(level "$pct" 50 100)")" "$(text status.traffic)" "$gb" \
			"$(text unit.gb)" "$pct" "$(text status.budget)"
	else
		printf '%s %s: ?\n' "$(mark 2)" "$(text status.traffic)"
	fi

	printf '\n<b>%s</b>\n' "$(text status.services)"
	bad=$(systemctl list-units --state=failed --plain --no-legend 'cbb-*' nginx.service | awk '{ print $1 }')
	for u in nginx.service $(systemctl list-unit-files --state=enabled --plain --no-legend 'cbb-*.service' | awk '$1 !~ /@/ { print $1 }'); do
		systemctl is-active --quiet "$u" || bad="$bad $u"
	done
	bad=$(echo "$bad" | tr ' ' '\n' | sed '/^$/d; s/\.service$//' | sort -u)
	if [ -z "$bad" ]; then
		printf '%s %s\n' "$(mark 0)" "$(text status.all-running)"
	else
		for u in $bad; do
			printf '%s %s: %s\n' "$(mark 2)" "$u" "$(text status.stopped)"
		done
	fi

	printf '\n<b>%s</b>\n' "$(text status.timers)"
	for tm in $(systemctl list-timers --all --plain --no-legend 'cbb-*' | awk '{ for (i = 1; i <= NF; i++) if ($i ~ /\.timer$/) print $i }'); do
		svc=$(systemctl show -P Triggers "$tm")
		r=$(systemctl show -P Result "$svc")
		when='?'
		if at=$(date -d "$(systemctl show -P LastTriggerUSec "$tm")" +%s 2>/dev/null); then
			when="$(ago "$at") $(text status.ago)"
		fi
		if [ "$r" = success ]; then
			printf '%s %s: %s\n' "$(mark 0)" "${tm%.timer}" "$when"
		else
			printf '%s %s: %s, %s\n' "$(mark 2)" "${tm%.timer}" "$when" "$r"
		fi
	done

	printf '\n<b>%s</b>\n' "$(text status.expiry)"
	for h in cbb.tools dl.cbb.tools; do
		end=$(echo | openssl s_client -connect "$h:443" -servername "$h" 2>/dev/null | openssl x509 -noout -enddate 2>/dev/null | cut -d= -f2)
		if at=$(date -d "$end" +%s 2>/dev/null) && [ -n "$end" ]; then
			left "$h" "$at" 21 14
		else
			printf '%s %s: ?\n' "$(mark 2)" "$h"
		fi
	done
	# The limits of tools/monitor, a week earlier for the yellow mark.
	for f in channel/keys.json:28:21 channel/stable.json:7:5 attest/attest-status.json:7:5; do
		path=${f%%:*}
		lim=${f#*:}
		if ms=$(jq -r .body "$WWW/$path" 2>/dev/null | base64 -d 2>/dev/null | jq -e .expires_ms 2>/dev/null); then
			left "${path#*/}" $((ms / 1000)) "${lim%:*}" "${lim#*:}"
		else
			printf '%s %s: ?\n' "$(mark 2)" "${path#*/}"
		fi
	done
}

# status prints the summary, its title marked by the worst of its lines.
status() {
	b=$(body 2>&1)
	w=$(printf '%s\n' "$b" | grep -c '🔴' || true)
	y=$(printf '%s\n' "$b" | grep -c '🟡' || true)
	if [ "$w" -gt 0 ]; then
		t="🔴 $(text status.bad)"
	elif [ "$y" -gt 0 ]; then
		t="🟡 $(text status.warn)"
	else
		t="✅ $(text status.good)"
	fi
	printf '<b>cbb.tools</b> · %s\n%s\n\n%s\n' "$(date '+%d.%m %H:%M %Z')" "$t" "$(printf '%s\n' "$b" | esc_text)"
}

# esc_text escapes the lines but keeps the section titles bold.
esc_text() {
	esc | sed 's|^&lt;b&gt;\(.*\)&lt;/b&gt;$|<b>\1</b>|'
}

# send COMMAND TEXT sends the answer to COMMAND; when Telegram refuses it,
# says why in the journal and sends it again as plain text.
send() {
	a=$(call sendMessage --data-urlencode "chat_id=$CBB_ALERT_CHAT" --data-urlencode parse_mode=HTML \
		--data-urlencode "text=$2") || a=
	[ "$(printf '%s' "$a" | jq -r .ok 2>/dev/null)" = true ] && return 0
	say "Telegram refused the answer to $1: $(printf '%s' "$a" | jq -r '.description // "no answer"' 2>/dev/null)"
	if [ "${CBB_ALERT_DEBUG:-0}" = 1 ]; then
		say "the answer was: $2"
	fi
	plain=$(printf '%s' "$2" | sed 's/<[^>]*>//g; s/&lt;/</g; s/&gt;/>/g; s/&amp;/\&/g')
	call sendMessage -o /dev/null --data-urlencode "chat_id=$CBB_ALERT_CHAT" --data-urlencode "text=$plain" ||
		say "Telegram did not take the plain answer to $1 either"
}

# The commands Telegram offers as the maintainer types "/", in English
# and in the alerts' language.
for l in en "$lang"; do
	cmds=$(jq -cn --arg s "$(text_in "$l" bot.status)" --arg h "$(text_in "$l" bot.help-short)" \
		'[{command: "status", description: $s}, {command: "help", description: $h}]')
	if [ "$l" = en ]; then
		call setMyCommands -o /dev/null --data-urlencode "commands=$cmds" || say "Telegram did not take the commands"
	else
		call setMyCommands -o /dev/null --data-urlencode "commands=$cmds" --data-urlencode "language_code=$l" ||
			say "Telegram did not take the commands in $l"
	fi
done

offset=$(cat "$STATE" 2>/dev/null || echo 0)
while :; do
	if ! answer=$(call getUpdates --data-urlencode "offset=$offset" --data-urlencode timeout=50 \
		--data-urlencode 'allowed_updates=["message"]'); then
		say "Telegram did not answer getUpdates"
		sleep 30
		continue
	fi
	if [ "$(printf '%s' "$answer" | jq -r .ok 2>/dev/null)" != true ]; then
		say "Telegram refused getUpdates"
		if [ "${CBB_ALERT_DEBUG:-0}" = 1 ]; then
			say "Telegram answered: $(printf '%s' "$answer" | head -c 500)"
		fi
		sleep 60
		continue
	fi
	printf '%s' "$answer" | jq -r '.result[] | [.update_id, (.message.chat.id // ""), ((.message.text // "") | (try capture("^(?<c>/[a-z]+)").c catch "") // "")] | @tsv' |
		while IFS="$(printf '\t')" read -r id chat cmd; do
			echo $((id + 1)) >"$STATE"
			[ "$chat" = "$CBB_ALERT_CHAT" ] || continue
			now=$(date +%s)
			case $cmd in
			/status) reply=$(status) || true ;;
			/help | /start) reply=$(printf '%b' "$(text bot.help)" | esc) ;;
			*) continue ;;
			esac
			send "$cmd" "$reply"
		done || say "a message could not be answered"
	offset=$(cat "$STATE" 2>/dev/null || echo "$offset")
done
