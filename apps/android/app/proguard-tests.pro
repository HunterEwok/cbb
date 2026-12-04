# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# For the shrunk debug build only (-Pcbb.shrink), which the instrumented tests run on
# (docs/apps.md, "Shrinking"). The test APK carries no copy of a library the app has: it
# calls the app's. R8 sees only the app's calls, so without these rules it takes out the
# parts of Kotlin, the coroutines, Compose and AndroidX that only the tests call, and a test
# stops at its start. A release never reads this file.
-keep class kotlin.** { *; }
-keep class kotlinx.** { *; }
-keep class androidx.** { *; }
-keep interface androidx.** { *; }
