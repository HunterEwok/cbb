#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Answers the maintainer's /status in the alerts' Telegram chat with the
# state of cbb.tools at this moment (site/README.md, "The server";
# docs/maintainers/maintaining.md, "Watching cbb.tools"). Run by
# cbb-alert-bot.service as /usr/local/lib/cbb/cbb-alert-bot.sh, without
# root: it asks Telegram for new messages with a long poll, so the server
# opens no port, answers only CBB_ALERT_CHAT, and only reads. /help lists
# the commands; every other message is left unanswered.
#
# The token, the chat and the language come from the alerts' settings
# (site/deploy/cbb-alert.sh), handed over as the credential alert.env; the
# texts from CBB_ALERT_L10N. A failed call to Telegram goes to the journal,
# with Telegram's answer when CBB_ALERT_DEBUG=1.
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

text() {
	t=$(awk -F '\t' -v k="$1" '$1 == k { print $2; exit }' "$L10N/$lang.tsv")
	[ -n "$t" ] || t=$(awk -F '\t' -v k="$1" '$1 == k { print $2; exit }' "$L10N/en.tsv")
	printf '%s' "${t:-$1}"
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

# days SECONDS prints whole days from now until SECONDS.
days() {
	echo $((($1 - now) / 86400))
}

status() {
	read -r l1 l5 _ </proc/loadavg
	printf '%s, %s\n' "$(text status.title)" "$(date '+%d.%m %H:%M %Z')"
	printf '%s: %s %s / %s %s\n' "$(text status.load)" "$l1" "($l5)" "$(nproc)" "$(text status.cores)"
	free -b | awk -v m="$(text status.memory)" -v s="$(text status.swap)" '
		/^Mem:/ { printf "%s: %d%%", m, ($2 - $7) * 100 / $2 }
		/^Swap:/ { if ($2 > 0) printf ", %s %d%%", s, $3 * 100 / $2 }
		END { print "" }'
	df -P -B1 / | awk -v d="$(text status.disk)" -v f="$(text status.free)" '
		NR == 2 { printf "%s: %s, %s %.0f GB\n", d, $5, f, $4 / 1e9 }'
	if t=$(jq -r '"\(.day_bytes / 1e9 * 10 | round / 10) GB, \(.day_bytes / 1e10 | round)%"' "$WWW/status/traffic.json" 2>/dev/null); then
		printf '%s: %s %s\n' "$(text status.traffic)" "$t" "$(text status.budget)"
	fi

	bad=$(systemctl list-units --state=failed --plain --no-legend 'cbb-*' nginx.service | awk '{ print $1 }')
	for u in nginx.service $(systemctl list-unit-files --state=enabled --plain --no-legend 'cbb-*.service' | awk '$1 !~ /@/ { print $1 }'); do
		systemctl is-active --quiet "$u" || bad="$bad $u"
	done
	bad=$(echo "$bad" | tr ' ' '\n' | sed '/^$/d' | sort -u | paste -sd ' ' -)
	printf '%s: %s\n' "$(text status.services)" "${bad:-$(text status.all-running)}"

	line=
	for tm in $(systemctl list-timers --all --plain --no-legend 'cbb-*' | awk '{ for (i = 1; i <= NF; i++) if ($i ~ /\.timer$/) print $i }'); do
		svc=$(systemctl show -P Triggers "$tm")
		last=$(systemctl show -P LastTriggerUSec "$tm")
		r=$(systemctl show -P Result "$svc")
		ago='?'
		if at=$(date -d "$last" +%s 2>/dev/null) && [ -n "$last" ]; then
			ago=$(((now - at) / 3600))
		fi
		[ "$r" = success ] && mark=ok || mark="$r"
		line="$line ${tm%.timer} $mark ${ago}$(text status.hours-ago);"
	done
	printf '%s:%s\n' "$(text status.timers)" "${line%;}"

	line=
	for h in cbb.tools dl.cbb.tools; do
		end=$(echo | openssl s_client -connect "$h:443" -servername "$h" 2>/dev/null | openssl x509 -noout -enddate 2>/dev/null | cut -d= -f2)
		if [ -n "$end" ]; then
			line="$line $h $(days "$(date -d "$end" +%s)")$(text status.days),"
		else
			line="$line $h ?,"
		fi
	done
	printf '%s:%s\n' "$(text status.certificates)" "${line%,}"

	line=
	for f in channel/keys.json channel/stable.json attest/attest-status.json; do
		if ms=$(jq -r .body "$WWW/$f" 2>/dev/null | base64 -d 2>/dev/null | jq -e .expires_ms 2>/dev/null); then
			line="$line ${f#*/} $(days $((ms / 1000)))$(text status.days),"
		else
			line="$line ${f#*/} ?,"
		fi
	done
	printf '%s:%s\n' "$(text status.files)" "${line%,}"
}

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
			/status) reply=$(status 2>&1) ;;
			/help | /start) reply=$(text bot.help) ;;
			*) continue ;;
			esac
			call sendMessage -o /dev/null --data-urlencode "chat_id=$CBB_ALERT_CHAT" \
				--data-urlencode "text=$reply" || say "Telegram did not take the answer to $cmd"
		done
	offset=$(cat "$STATE" 2>/dev/null || echo "$offset")
done
