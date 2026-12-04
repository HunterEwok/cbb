# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# R8 for the watch app, shrinking only (docs/apps.md, "Shrinking"): unused code of the
# libraries leaves the APK; names stay real, so a stack trace in a bug report
# or in Google Play's reports reads as it is, with no mapping file to keep, and no code is
# rewritten.
-dontobfuscate
-dontoptimize

# The app's own code stays whole, as the phone app's.
-keep class tools.cbb.** { *; }
