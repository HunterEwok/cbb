#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Sends one alert about cbb.tools to the maintainer's Telegram chat
# (site/README.md, "The server", and docs/maintainers/maintaining.md,
# "Watching cbb.tools"). Monit runs it as /usr/local/lib/cbb/cbb-alert.sh
# for every event of site/deploy/monit-cbb.conf and gives the event in
# MONIT_SERVICE, MONIT_EVENT and MONIT_DESCRIPTION; the monitor workflow
# runs it with -title and the failed checks on standard input.
#
# The bot's token and the chat come from CBB_ALERT_TOKEN and CBB_ALERT_CHAT,
# or from /etc/cbb/alert.env (CBB_ALERT_ENV), readable by root only. The
# language is CBB_ALERT_LANG, else the locale's, else English, from the
# catalogs in CBB_ALERT_L10N (/usr/local/share/cbb/alert by default).
# A failed send goes to the system log; CBB_ALERT_DEBUG=1 also prints
# Telegram's whole answer.
set -eu

ENV_FILE=${CBB_ALERT_ENV:-/etc/cbb/alert.env}
if [ -r "$ENV_FILE" ]; then
	# shellcheck disable=SC1090 # the maintainer's own file
	. "$ENV_FILE"
fi
L10N=${CBB_ALERT_L10N:-/usr/local/share/cbb/alert}
lang=${CBB_ALERT_LANG:-${LC_ALL:-${LC_MESSAGES:-${LANG:-en}}}}
lang=${lang%%_*}
lang=${lang%%.*}
[ -f "$L10N/$lang.tsv" ] || lang=en

# text KEY prints KEY's text in the language, or in English when the
# language has none.
text() {
	t=$(awk -F '\t' -v k="$1" '$1 == k { print $2; exit }' "$L10N/$lang.tsv")
	[ -n "$t" ] || t=$(awk -F '\t' -v k="$1" '$1 == k { print $2; exit }' "$L10N/en.tsv")
	printf '%s' "${t:-$1}"
}

say() {
	logger -t cbb-alert -- "$1" 2>/dev/null || true
	echo "cbb-alert: $1" >&2
}

if [ "${1:-}" = "-title" ]; then
	# The workflow: a title key, the details on standard input.
	title=$(text "$2")
	details=$(cat)
else
	service=${MONIT_SERVICE:-?}
	name=$(text "service.$service")
	case ${MONIT_EVENT:-} in
	*succeeded* | Exists) title="$(text up): $name" ;;
	*) title="$(text down): $name" ;;
	esac
	details=${MONIT_DESCRIPTION:-}
fi
message=$(printf '%s\n%s' "$title" "$details")

if [ -z "${CBB_ALERT_TOKEN:-}" ] || [ -z "${CBB_ALERT_CHAT:-}" ]; then
	say "no CBB_ALERT_TOKEN or CBB_ALERT_CHAT, nothing sent: $title"
	exit 0
fi

# The token goes to curl on its standard input, not on the command line,
# where every user of the machine could read it.
answer=$(mktemp)
trap 'rm -f "$answer"' EXIT
code=$(printf 'url = "https://api.telegram.org/bot%s/sendMessage"\n' "$CBB_ALERT_TOKEN" |
	curl -sS -K - --max-time 20 -o "$answer" -w '%{http_code}' \
		--data-urlencode "chat_id=$CBB_ALERT_CHAT" \
		--data-urlencode "text=$message" \
		--data-urlencode "disable_web_page_preview=true") || code=000
if [ "$code" != 200 ]; then
	say "Telegram did not take the alert (HTTP $code): $title"
	if [ "${CBB_ALERT_DEBUG:-0}" = 1 ]; then
		say "Telegram answered: $(head -c 500 "$answer")"
	fi
	exit 1
fi
