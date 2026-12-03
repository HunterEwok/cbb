#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Sends an Android bundle to RuStore through its publishing API
# (https://www.rustore.ru/help/work-with-rustore-api/api-upload-publication-app):
#
#   sh packaging/rustore/upload.sh BUNDLE WHATSNEW   # a new version, sent to moderation
#   sh packaging/rustore/upload.sh check             # only gets a token: the key works
#
# It gets a token with the API key, creates a draft of a new version whose "What's
# new" is the file WHATSNEW (everything else RuStore copies from the version on
# sale), uploads the bundle into it and sends the draft to RuStore's moderation;
# the version goes on sale as soon as it passes. Creating a draft replaces one
# left by an earlier try. The key comes from the environment:
#   RUSTORE_KEY_ID  the key's id, as RuStore Console shows it
#   RUSTORE_KEY     the private key, as RuStore Console gives it (base64 of PKCS#8)
# RUSTORE_API names another server (tests); RUSTORE_PACKAGE another package.
# Each refusal prints RuStore's whole answer, which never holds the key or the token.
set -eu

api=${RUSTORE_API:-https://public-api-m.rustore.ru}
package=${RUSTORE_PACKAGE:-tools.cbb}
case $# in
1) [ "$1" = check ] || set -- ;;
2) ;;
*) set -- ;;
esac
[ $# -ge 1 ] || {
	echo "usage: sh packaging/rustore/upload.sh BUNDLE WHATSNEW | check" >&2
	exit 2
}
[ -n "${RUSTORE_KEY_ID:-}" ] && [ -n "${RUSTORE_KEY:-}" ] || {
	echo "upload.sh: RUSTORE_KEY_ID and RUSTORE_KEY must be set" >&2
	exit 2
}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
(umask 077 && printf '%s' "$RUSTORE_KEY" | base64 -d >"$work/key.der") || {
	echo "upload.sh: RUSTORE_KEY is not base64" >&2
	exit 1
}

# call WHAT METHOD PATH [curl arguments]: one request; its answer lands in
# $work/answer, and anything but HTTP 2xx with "code": "OK" stops the script.
call() {
	what=$1 method=$2 path=$3
	shift 3
	status=$(curl -sS -o "$work/answer" -w '%{http_code}' -X "$method" "$@" "$api$path") || {
		echo "upload.sh: $what: no answer from $api" >&2
		exit 1
	}
	case $status in
	2??) jq -e '.code == "OK"' "$work/answer" >/dev/null 2>&1 && return 0 ;;
	esac
	echo "upload.sh: $what: RuStore refused (HTTP $status):" >&2
	cat "$work/answer" >&2
	echo >&2
	exit 1
}

# The token: SHA512withRSA over the key's id and the time, good for 60 seconds.
timestamp=$(date -u +%Y-%m-%dT%H:%M:%S.%3N+00:00)
signature=$(printf '%s%s' "$RUSTORE_KEY_ID" "$timestamp" | openssl dgst -sha512 -keyform DER -sign "$work/key.der" | base64 | tr -d '\n')
jq -n --arg id "$RUSTORE_KEY_ID" --arg t "$timestamp" --arg s "$signature" '{keyId: $id, timestamp: $t, signature: $s}' >"$work/auth.json"
call "the token" POST /public/auth -H 'Content-Type: application/json' --data-binary @"$work/auth.json"
token=$(jq -r '.body.jwe // empty' "$work/answer")
[ -n "$token" ] || {
	echo "upload.sh: the token: no jwe in RuStore's answer" >&2
	exit 1
}
if [ "$1" = check ]; then
	echo "RuStore takes the key: a token for $(jq -r .body.ttl "$work/answer") seconds."
	exit 0
fi

bundle=$1 whatsnew=$2
[ -f "$bundle" ] || {
	echo "upload.sh: no bundle $bundle" >&2
	exit 1
}
[ -s "$whatsnew" ] || {
	echo "upload.sh: no \"What's new\" in $whatsnew" >&2
	exit 1
}
(umask 077 && printf 'Public-Token: %s\n' "$token" >"$work/header")

jq -n --rawfile w "$whatsnew" '{whatsNew: ($w | rtrimstr("\n")), publishType: "INSTANTLY"}' >"$work/draft.json"
call "the draft" POST "/public/v1/application/$package/version" -H @"$work/header" -H 'Content-Type: application/json' --data-binary @"$work/draft.json"
# The version's id, which the API's pages give both bare and as body.versionId.
version=$(jq -r '.body | if type == "object" then .versionId else . end // empty' "$work/answer")
case $version in
'' | *[!0-9]*)
	echo "upload.sh: the draft: no version id in RuStore's answer:" >&2
	cat "$work/answer" >&2
	exit 1
	;;
esac
echo "RuStore's draft: version $version"

call "the bundle" POST "/public/v1/application/$package/version/$version/aab" -H @"$work/header" -F "file=@$bundle"
call "moderation" POST "/public/v1/application/$package/version/$version/commit" -H @"$work/header"
echo "RuStore has version $version for moderation; it goes on sale when it passes."
