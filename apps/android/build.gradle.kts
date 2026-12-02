// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The build tools bring libraries with published advisories: the Android Gradle plugin
// (Kotlin's Gradle plugin 2.2.10 for its built-in Kotlin, jose4j, jdom2, Bouncy Castle) and
// Android Lint, whose own classpath is androidLintTool (Guava, Commons Lang, HttpClient,
// Bouncy Castle). None of it ships in the apps; both take the fixed versions below instead, so
// that the lock files and verification-metadata.xml name no affected version. The two lists
// are the same.
buildscript {
    dependencies {
        constraints {
            classpath("com.google.guava:guava:33.7.2-jre")
            classpath("org.apache.commons:commons-lang3:3.18.0")
            classpath("org.apache.httpcomponents:httpclient:4.5.14")
            classpath("org.bitbucket.b_c:jose4j:0.9.6")
            classpath("org.bouncycastle:bcpkix-jdk18on:1.86")
            classpath("org.bouncycastle:bcprov-jdk18on:1.86")
            classpath("org.bouncycastle:bcutil-jdk18on:1.86")
            classpath("org.jdom:jdom2:2.0.6.1")
            classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.4.21")
        }
    }
}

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
    configurations.matching { it.name == "androidLintTool" }.configureEach {
        for (fixed in listOf(
            "com.google.guava:guava:33.7.2-jre",
            "org.apache.commons:commons-lang3:3.18.0",
            "org.apache.httpcomponents:httpclient:4.5.14",
            "org.bitbucket.b_c:jose4j:0.9.6",
            "org.bouncycastle:bcpkix-jdk18on:1.86",
            "org.bouncycastle:bcprov-jdk18on:1.86",
            "org.bouncycastle:bcutil-jdk18on:1.86",
            "org.jdom:jdom2:2.0.6.1",
        )) {
            dependencyConstraints.add(project.dependencies.constraints.create(fixed))
        }
    }
}
