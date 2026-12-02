#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Checks an Android APK's or bundle's signature and prints the SHA-256 of the
# certificate that signs it, lower case hex without colons, as F-Droid's
# AllowedAPKSigningKeys and apksigner's own digest give it:
#   sh cert.sh FILE
# An APK goes through apksigner verify, which checks every signature scheme it
# carries; a bundle (.aab), which carries a JAR signature only, through
# jarsigner -verify. The certificate is read as the PEM these tools print and
# hashed from its DER form, never from their text for people, whose wording
# changes between versions. APKSIGNER names apksigner when it is not on PATH.
set -eu

[ $# -eq 1 ] || {
	echo "usage: cert.sh FILE" >&2
	exit 2
}
f=$1
# The first certificate of the first signer: the signing one, before any chain.
first_pem() { awk '/-----BEGIN CERTIFICATE-----/ { p = 1 } p { print } /-----END CERTIFICATE-----/ { if (p) exit }'; }
case $f in
*.aab)
	# jarsigner exits 0 for a bundle that carries no signature at all; only
	# "jar verified." says the signature holds.
	out=$(jarsigner -verify "$f") || {
		printf '%s\n' "$out" >&2
		echo "cert.sh: $f: the signature does not verify" >&2
		exit 1
	}
	printf '%s\n' "$out" | grep -qx 'jar verified\.' || {
		printf '%s\n' "$out" >&2
		echo "cert.sh: $f is not signed" >&2
		exit 1
	}
	pem=$(keytool -printcert -rfc -jarfile "$f" | first_pem)
	;;
*.apk)
	pem=$("${APKSIGNER:-apksigner}" verify --print-certs-pem "$f" | first_pem)
	;;
*)
	echo "cert.sh: $f is neither an APK nor a bundle (.aab)" >&2
	exit 2
	;;
esac
[ -n "$pem" ] || {
	echo "cert.sh: $f: no certificate" >&2
	exit 1
}
printf '%s\n' "$pem" | openssl x509 -outform DER | sha256sum | cut -d' ' -f1
