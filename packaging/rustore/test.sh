#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Tests upload.sh against fake.py, a stand-in for RuStore's publishing API, with
# a throwaway key: the key check, a whole upload (token, draft with "What's new",
# bundle, moderation), and refusals of a wrong key and of a missing "What's new".
#   sh packaging/rustore/test.sh
set -eu

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
pid=
trap '[ -z "$pid" ] || kill "$pid" 2>/dev/null; rm -rf "$work"' EXIT
fail() {
	echo "test.sh: $*" >&2
	[ ! -f "$work/log" ] || sed 's/^/  fake: /' "$work/log" >&2
	exit 1
}

openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out "$work/key.pem" 2>/dev/null
openssl pkey -in "$work/key.pem" -pubout -out "$work/public.pem"
# As RuStore Console gives it: base64 of the PKCS#8 key.
key=$(openssl pkcs8 -topk8 -nocrypt -in "$work/key.pem" -outform DER | base64 | tr -d '\n')
openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out "$work/other.pem" 2>/dev/null
other=$(openssl pkcs8 -topk8 -nocrypt -in "$work/other.pem" -outform DER | base64 | tr -d '\n')

port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
python3 "$here/fake.py" "$port" "$work/public.pem" "$work/log" &
pid=$!
for _ in $(seq 50); do
	curl -s -o /dev/null "http://127.0.0.1:$port/" && break
	sleep 0.1
done
export RUSTORE_API="http://127.0.0.1:$port" RUSTORE_KEY_ID=1275328 RUSTORE_KEY="$key"

sh "$here/upload.sh" check >"$work/out" || fail "check: refused"
grep -q '^RuStore takes the key: a token for 900 seconds\.$' "$work/out" || fail "check: $(cat "$work/out")"

head -c 3000 /dev/urandom >"$work/cbb.aab"
printf '0.6.4: «new» ü.\n' >"$work/whatsnew"
: >"$work/log"
sh "$here/upload.sh" "$work/cbb.aab" "$work/whatsnew" >"$work/out" || fail "upload: refused"
printf '%s\n' "auth 1275328" 'draft tools.cbb INSTANTLY "0.6.4: «new» ü."' "aab tools.cbb 4242 cbb.aab 3000" "commit tools.cbb 4242" >"$work/want"
cmp -s "$work/want" "$work/log" || fail "upload: the calls differ from $(cat "$work/want")"

if RUSTORE_KEY=$other sh "$here/upload.sh" check 2>"$work/err"; then
	fail "a wrong key passed"
fi
grep -q 'Signature encode error' "$work/err" || fail "a wrong key: $(cat "$work/err")"

: >"$work/empty"
if sh "$here/upload.sh" "$work/cbb.aab" "$work/empty" 2>"$work/err"; then
	fail "an empty \"What's new\" passed"
fi
echo "upload.sh: the key check, an upload and two refusals behave"
