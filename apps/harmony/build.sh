#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
#
# Builds what the HarmonyOS app links before DevEco Studio or hvigor builds
# the app: the Rust core's static library in core/ffi (ffi/bind.sh
# harmony), with OpenHarmony's native SDK from OHOS_NDK_HOME, or else
# downloaded by ffi/ohos-sdk.sh into core/ohos-sdk. Not in build/, which
# hvigor's clean deletes.
#   build.sh          the core's library
#   build.sh hap      also the app's package, with hvigorw from the HarmonyOS
#                     command line tools on PATH (their download needs a
#                     Huawei developer account) and the developer's signing
#                     config in build-profile.json5
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
if [ -z "${OHOS_NDK_HOME:-}" ]; then
	OHOS_NDK_HOME=$(sh "$root/ffi/ohos-sdk.sh" "$here/core/ohos-sdk" | tail -n 1)
	export OHOS_NDK_HOME
fi
(cd "$root" && sh ffi/bind.sh harmony "$here/core/ffi")
if [ "${1:-}" = hap ]; then
	cd "$here"
	# ohpm has no frozen install: the lock files it would write must be the
	# ones committed, which name every package's version and hash.
	locks="oh-package-lock.json5 entry/oh-package-lock.json5"
	# shellcheck disable=SC2086 # $locks is a list on purpose
	before=$(cat $locks | sha256sum)
	ohpm install
	# shellcheck disable=SC2086
	if [ "$(cat $locks | sha256sum)" != "$before" ]; then
		echo "ohpm install changed the lock files; a change of oh-package.json5 commits them written again" >&2
		exit 1
	fi
	hvigorw assembleHap --mode module -p product=default --no-daemon
fi
