// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Sends what CI's Gradle builds fetch from Maven Central to Google's mirror of it
// (https://storage-download.googleapis.com/maven-central/index.html), which does not refuse
// a runner that asks often. action.yml puts this script into Gradle's init.d.
//
// The mirror takes Maven Central's place in the settings' lists, at the same position. A
// mirror listed beside it is not enough: Gradle still asks Maven Central for each file that
// the repositories before it lack, and one refusal (status 429) fails the build. Google's own
// repository and the plugin portal stay as they are.

import org.gradle.api.artifacts.ArtifactRepositoryContainer.MAVEN_CENTRAL_URL

val mirror = "https://maven-central.storage-download.googleapis.com/maven2/"

fun RepositoryHandler.useMirror() = withType<MavenArtifactRepository>().configureEach {
    if (url.toString().trimEnd('/') == MAVEN_CENTRAL_URL.trimEnd('/')) setUrl(mirror)
}

// An included build (the kit) has settings of its own, and runs this script too.
beforeSettings {
    pluginManagement.repositories.useMirror()
    dependencyResolutionManagement.repositories.useMirror()
}

// Robolectric fetches Android's jars itself while the tests run, and checks them against the
// SHA-512 files beside them.
allprojects {
    tasks.withType<Test>().configureEach {
        systemProperty("robolectric.dependency.repo.url", mirror.trimEnd('/'))
    }
}
