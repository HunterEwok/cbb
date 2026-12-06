#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# Makes every Android store picture of fastlane's images in one command
# (docs/maintainers/store-pictures.md, "Store pictures"):
#
#   sh apps/android/screenshots.sh
#
# The tests draw the made-up group (AppModel.showcase, which reads no live
# group) under Robolectric's native graphics, so no phone or emulator is
# needed: the phone's, the tablet's and the TV's screens and the Wear OS
# app's, in English and Russian. Then `go run ./tools/stores check` checks
# them against every store's sizes.
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root/apps/android"
CBB_STORE_SCREENSHOTS=1 ./gradlew :app:testFullDebugUnitTest \
	--tests tools.cbb.StoreScreenshotsTest \
	--tests tools.cbb.TabletStoreScreenshotsTest \
	--tests tools.cbb.TvStoreScreenshotsTest
CBB_STORE_SCREENSHOTS=1 ./gradlew :wear:testDebugUnitTest --tests tools.cbb.wear.StoreScreenshotsTest
cd "$root"
go run ./tools/stores check
