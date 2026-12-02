// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

plugins {
    id("com.android.application") version "9.5.3" apply false
    id("com.android.library") version "9.5.3" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.21" apply false
    // The app's screenshot regressions on Robolectric (app/src/test/screenshots).
    id("io.github.takahirom.roborazzi") version "1.79.0" apply false
    // Firebase's values for push in the full and play builds (app/google-services.json).
    id("com.google.gms.google-services") version "4.6.0" apply false
}

// Every configuration resolves to the versions in the projects' gradle.lockfile
// (CONTRIBUTING, "Development"). The plugins are not locked: --write-locks leaves junit,
// which the Roborazzi plugin brings, out of buildscript-gradle.lockfile, and the next build
// refuses it. The plugins' versions are the ones above, and verification-metadata.xml holds
// the SHA-256 of every file they bring.
allprojects {
    dependencyLocking { lockAllConfigurations() }
}
