// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The phone's protocol core in Kotlin, the Android twin of
// apps/ios/CBBKit: pairing, certificates, records and the
// member protocol. It has no Android dependencies; its tests run against
// the Go implementation's vectors in testdata/interop.
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    kotlin("jvm") version "2.4.21"
    // The app API's Kotlin types, generated from api/proto (docs/api.md).
    id("com.squareup.wire") version "7.2.2"
    // Test coverage for CI's summary (docs/testing.md, "Coverage").
    jacoco
}

// The versions in gradle.lockfile, as in the app's build.
dependencyLocking { lockAllConfigurations() }

group = "tools.cbb"
version = "0"

java {
    sourceCompatibility = JavaVersion.VERSION_17
    targetCompatibility = JavaVersion.VERSION_17
}

// Kotlin's warnings are errors (docs/testing.md, "Warnings"); -Pcbb.warnings=report keeps
// them warnings, for the weekly look-ahead run.
val warningsAreErrors = providers.gradleProperty("cbb.warnings").map { it != "report" }.orElse(true)
kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
        allWarningsAsErrors.set(warningsAreErrors)
        // Wire 7.2.2 writes a needless !! for a packed repeated field
        // (src/generated, MembersCommands): it stays a warning, not an error.
        freeCompilerArgs.add("-Xwarning-level=UNNECESSARY_NOT_NULL_ASSERTION:warning")
    }
}

dependencies {
    implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.13.0")
    // TLS 1.3 with the exporter and ALPN: the app bundles conscrypt-android,
    // the tests use the JVM build, which has the same API.
    compileOnly("org.conscrypt:conscrypt-openjdk-uber:2.10.0")
    testImplementation("org.conscrypt:conscrypt-openjdk-uber:2.10.0")
    // The Rust core's C functions (Core.kt): the app bundles JNA's AAR with
    // its native parts, the tests use the JVM's jar.
    compileOnly("net.java.dev.jna:jna:5.19.1")
    testImplementation("net.java.dev.jna:jna:5.19.1")
    testImplementation(kotlin("test"))
}

// The app API's messages (api/proto), generated into src/generated, which is
// committed: CI builds the kit and fails when the generated code changed.
wire {
    sourcePath { srcDir(rootDir.resolve("../../../api/proto")) }
    kotlin {
        out = "$projectDir/src/generated/kotlin"
        javaInterop = false
    }
}

// The Rust core for the tests: the host's libcbb_ffi, built
// in the Rust workspace at the top (needs cargo), which decides itself whether
// it is up to date.
val rust = rootDir.resolve("../../..").canonicalFile
val coreDir = rust.resolve("target/release").path
val buildCore = tasks.register<Exec>("buildCore") {
    workingDir = rust
    commandLine("cargo", "build", "--locked", "--release", "-p", "cbb-ffi", "--features", "member,tunnel")
    // As ffi/bind.sh: the library unwinds a panic, which its C functions answer.
    environment("CARGO_PROFILE_RELEASE_PANIC", "unwind")
}

tasks.test {
    useJUnitPlatform()
    dependsOn(buildCore)
    systemProperty("jna.library.path", coreDir)
    // The interop vectors live at the repository's root.
    systemProperty("interop.dir", rootDir.resolve("../../../testdata/interop").canonicalPath)
    testLogging { events("failed"); exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL }
}

// build/reports/jacoco/test/jacocoTestReport.xml, which tools/coverage reads.
// The app API's generated messages (src/generated, package cbb.api.v1) are
// Wire's code, not the kit's, and stay out of the count.
tasks.jacocoTestReport {
    dependsOn(tasks.test)
    reports { xml.required.set(true); html.required.set(false) }
    classDirectories.setFrom(files(classDirectories.files.map { fileTree(it) { exclude("cbb/api/v1/**") } }))
}
