# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok

# R8 for the phone app, shrinking only (docs/apps.md, "Shrinking"): unused code of the
# libraries leaves the APKs and bundles; names stay real, so a stack trace in a bug report
# or in Google Play's reports reads as it is, with no mapping file to keep, and no code is
# rewritten.
-dontobfuscate
-dontoptimize

# The app's own code and the API's messages stay whole: the instrumented tests reach into
# them, and what is left is small beside the libraries.
-keep class tools.cbb.** { *; }
-keep class cbb.api.v1.** { *; }

# JNA, through which the kit calls the Rust core: it finds its own classes, the core's
# functions (the kit's Library interface), the callbacks and the structures' fields by
# reflection and from native code.
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { public *; }
-keep interface * extends com.sun.jna.Library { *; }
-keep interface * extends com.sun.jna.Callback { *; }
-keepclassmembers class * extends com.sun.jna.Structure { <fields>; }
# JNA's desktop parts, which Android has no use for.
-dontwarn java.awt.**
