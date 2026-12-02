#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Signs the HarmonyOS app's packages for AppGallery with the developer's
# certificate, on the maintainer's own computer, as the Aurora OS RPMs are:
# the key never goes to CI or into build-profile.json5
# (docs/maintainers/maintaining.md, "Signing for HarmonyOS"):
#   sign.sh DIR IN.hap OUT.hap
# DIR holds the files AppGallery Connect gives for the app: key.p12 (the
# key store made with its certificate request), release.cer (the release
# certificate) and release.p7b (the release profile of tools.cbb.ark); the
# key's alias comes from CBB_HARMONY_KEY_ALIAS (cbb by default). The
# passwords come from CBB_HARMONY_KEYSTORE_PASSWORD and
# CBB_HARMONY_KEY_PASSWORD (the key store's when unset), never from a file
# here. HAP_SIGN_TOOL names hap-sign-tool.jar, from the toolchains of
# OpenHarmony's SDK (ffi/ohos-sdk.sh DIR ets) or of the HarmonyOS command
# line tools; java runs it. The phone's HAP (entry) and the watch's
# (wearable) are signed one by one with the same files.
set -eu
[ $# -eq 3 ] || {
	echo "usage: sign.sh DIR IN.hap OUT.hap" >&2
	exit 2
}
dir=$1 in=$2 out=$3
jar=${HAP_SIGN_TOOL:?HAP_SIGN_TOOL names hap-sign-tool.jar}
store=${CBB_HARMONY_KEYSTORE_PASSWORD:?CBB_HARMONY_KEYSTORE_PASSWORD is not set}
key=${CBB_HARMONY_KEY_PASSWORD:-$store}
alias=${CBB_HARMONY_KEY_ALIAS:-cbb}
for f in key.p12 release.cer release.p7b; do
	[ -f "$dir/$f" ] || {
		echo "sign.sh: no $dir/$f" >&2
		exit 1
	}
done
[ -f "$in" ] || {
	echo "sign.sh: no $in" >&2
	exit 1
}
# hap-sign-tool takes the passwords only on its command line; they stay on
# this computer, where nobody else runs anything.
java -jar "$jar" sign-app -mode localSign -signAlg SHA256withECDSA \
	-keyAlias "$alias" -keyPwd "$key" \
	-keystoreFile "$dir/key.p12" -keystorePwd "$store" \
	-appCertFile "$dir/release.cer" -profileFile "$dir/release.p7b" \
	-inFile "$in" -outFile "$out"
java -jar "$jar" verify-app -inFile "$out" -outCertChain "$out.cer" -outProfile "$out.p7b" >/dev/null
rm -f "$out.cer" "$out.p7b"
echo "signed: $out"
