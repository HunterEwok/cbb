// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The Android app: Compose screens over the protocol core in ../kit.
import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
    id("io.github.takahirom.roborazzi")
    // The project's Firebase app for push (FCM) from google-services.json beside this file,
    // for the full and play builds only (see below).
    id("com.google.gms.google-services")
}

val release = Properties().apply { rootDir.resolve("version.properties").reader().use { load(it) } }
val ndkPinned = property("cbb.ndk") as String
val rustPinned = property("cbb.rust") as String

// Kotlin's warnings are errors (docs/testing.md, "Warnings"); -Pcbb.warnings=report keeps
// them warnings, for the weekly look-ahead run.
val warningsAreErrors = providers.gradleProperty("cbb.warnings").map { it != "report" }.orElse(true)
kotlin { compilerOptions { allWarningsAsErrors.set(warningsAreErrors) } }

android {
    namespace = "tools.cbb"
    // Android 17's first minor release (37.1), which Compose 1.13 builds against.
    compileSdk {
        version = release(37) { minorApiLevel = 1 }
    }

    defaultConfig {
        applicationId = "tools.cbb"
        minSdk = 29
        targetSdk = 37
        // The version of the last release, from ../version.properties, which F-Droid reads
        // too; a build by hand from a branch may pass its own: -PversionName=1.2.3-dev.
        versionCode = (findProperty("versionCode") as String? ?: release.getProperty("versionCode")).toInt()
        versionName = findProperty("versionName") as String? ?: release.getProperty("versionName")
        // The processors Android 10 runs on, each with the core (ffi/bind.sh android builds
        // the four): a library's folder for another one (JNA's armeabi and MIPS) would only
        // offer the app to a phone that cannot run it. abis.sh checks every build.
        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86", "x86_64")
        }
        // The instrumented tests on an emulator in a group with the bench's fleet
        // (src/androidTest, tools/bench's phone suite).
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    // The three builds of one source (docs/apps.md, "F-Droid"): full for the GitHub releases,
    // with the Wear OS watch (Google Play services) and the app's own update; play for Google
    // Play, the same without the app's own update, which Play forbids; fdroid without Play
    // services or the update, built by F-Droid from the tag. All three have the same
    // application id; full and fdroid, published reproducibly, the same signature, so one
    // updates the other, while Google Play signs play with its own key.
    flavorDimensions += "build"
    productFlavors {
        // STORE is the store that updates the build, or empty when the app updates itself
        // (ApkUpdate).
        create("full") {
            dimension = "build"
            buildConfigField("String", "STORE", "\"\"")
        }
        create("play") {
            dimension = "build"
            buildConfigField("String", "STORE", "\"com.android.vending\"")
        }
        create("fdroid") {
            dimension = "build"
            buildConfigField("String", "STORE", "\"org.fdroid.fdroid\"")
        }
    }
    // play is full without the app's own update: the same code for the watch and push
    // (src/full/kotlin), and its own manifest without the installer's permissions.
    sourceSets.getByName("play").kotlin.directories += "src/full/kotlin"

    // The core's NDK (see bindCore): one version, so that the same tag gives the same APK.
    ndkVersion = ndkPinned

    // A reproducible APK: without Google's encrypted block of the dependencies, which
    // F-Droid refuses, and without the commit's details, which a build from a tarball lacks.
    dependenciesInfo {
        includeInApk = false
    }

    // The release key, when the release workflow has it (CBB_ANDROID_KEYSTORE is the
    // keystore file); without it the release APK is unsigned.
    val keystore = System.getenv("CBB_ANDROID_KEYSTORE")
    signingConfigs {
        if (keystore != null) {
            create("release") {
                storeFile = file(keystore)
                storePassword = System.getenv("CBB_ANDROID_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("CBB_ANDROID_KEY_ALIAS")
                keyPassword = System.getenv("CBB_ANDROID_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        // R8, shrinking only (proguard-rules.pro, docs/apps.md, "Shrinking"). A debug build
        // shrinks too with -Pcbb.shrink, so that the instrumented tests (the emulator's job,
        // tools/bench's phone suite) run on the code a release ships.
        release {
            isMinifyEnabled = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.findByName("release")
            vcsInfo.include = false
        }
        debug {
            isMinifyEnabled = providers.gradleProperty("cbb.shrink").isPresent
            // proguard-tests.pro: what the test APK takes from the app's (it carries no copy
            // of a library the app has), so the shrunk app must keep it for the tests.
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
                "proguard-tests.pro",
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    // The screens' tests (ScreensTest) run on Robolectric with the app's resources.
    testOptions {
        unitTests.isIncludeAndroidResources = true
        // A failing test shows its whole stack in CI's log, as there is no report to open.
        unitTests.all {
            // The kit calls the Rust core through JNA: on the host, the core
            // the kit's tests build and JNA's desktop library (below).
            it.dependsOn(gradle.includedBuild("kit").task(":buildCore"))
            it.systemProperty("jna.library.path", rootDir.resolve("../../target/release").canonicalPath)
            it.testLogging {
                events("failed")
                exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL
            }
        }
    }
}

// The Android NDK of ndkVersion (cbb.ndk in ../gradle.properties), which a different NDK
// would build into different libraries: ANDROID_NDK_HOME when it is that version (F-Droid's
// buildserver sets it), else the SDK's ndk/<version>. Set for the task's command when it runs.
val ndkHome = providers.environmentVariable("ANDROID_NDK_HOME")
fun Exec.withPinnedNdk() {
    val sdk = androidComponents.sdkComponents.sdkDirectory
    val env = ndkHome
    val pinned = ndkPinned
    inputs.property("ndk", pinned)
    doFirst {
        val sdkDir = sdk.get().asFile
        environment("ANDROID_HOME", sdkDir.path)
        fun revision(dir: File) = dir.resolve("source.properties").takeIf { it.isFile }?.let { f ->
            Properties().apply { f.reader().use { load(it) } }.getProperty("Pkg.Revision")
        }
        val home = listOfNotNull(env.orNull?.let(::File), sdkDir.resolve("ndk/$pinned")).firstOrNull { revision(it) == pinned }
            ?: throw GradleException("no Android NDK $pinned: install it with sdkmanager \"ndk;$pinned\" or set ANDROID_NDK_HOME to it")
        // Both names: cargo-ndk warns when they differ (the runner image sets ANDROID_NDK_ROOT).
        environment("ANDROID_NDK_HOME", home.path)
        environment("ANDROID_NDK_ROOT", home.path)
    }
}

// The Rust core's entry point (ffi/, docs/core-api.md), which the kit calls through JNA, as
// libcbb_ffi.so for each ABI. It needs the Rust of cbb.rust in
// ../gradle.properties with the Android targets, cargo-ndk and the pinned NDK (ffi/bind.sh).
val coreLibs = layout.buildDirectory.dir("corelibs")
val bindCore = tasks.register<Exec>("bindCore") {
    val repo = rootDir.resolve("../..")
    inputs.files(repo.resolve("Cargo.lock"), repo.resolve("Cargo.toml"))
    inputs.files(repo.resolve("core/Cargo.toml"), repo.resolve("ffi/Cargo.toml"), repo.resolve("ffi/bind.sh"))
    inputs.dir(repo.resolve("core/src"))
    inputs.dir(repo.resolve("ffi/src"))
    inputs.files(repo.resolve("member/Cargo.toml"))
    inputs.dir(repo.resolve("member/src"))
    outputs.dir(coreLibs)
    workingDir = repo
    commandLine("sh", "ffi/bind.sh", "android", coreLibs.get().asFile.path)
    inputs.property("rust", rustPinned)
    environment("RUSTUP_TOOLCHAIN", rustPinned)
    withPinnedNdk()
}
// The source set takes a folder, not a provider; preBuild builds what goes in it.
android.sourceSets.getByName("main").jniLibs.directories += coreLibs.get().dir("jniLibs").asFile.path
tasks.named("preBuild") { dependsOn(bindCore) }

dependencies {
    implementation("tools.cbb:kit:0")
    // The app API's messages, which the kit generates and the screens read (docs/api.md).
    implementation("com.squareup.wire:wire-runtime:7.2.2")
    // JNA with its native parts, through which the kit calls the Rust core.
    implementation("net.java.dev.jna:jna:5.19.1@aar")
    // The same JNA as a jar for the unit tests on the host: the aar has only Android's libraries.
    testImplementation("net.java.dev.jna:jna:5.19.1")
    implementation(project(":shared"))
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.11.0")
    implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.13.0")
    // The full and play builds (src/full/kotlin): the Wear OS watch (../wear) through the
    // Wearable Data Layer of Google Play services, the only way to a watch (without Play
    // services there is no watch and the rest works as before), and push while the app is
    // closed (PushPlatform) through FCM. F-Droid takes no Play services: its build has
    // UnifiedPush through the user's distributor instead.
    for (build in listOf("full", "play")) {
        "${build}Implementation"("com.google.android.gms:play-services-wearable:20.0.1")
        "${build}Implementation"("org.jetbrains.kotlinx:kotlinx-coroutines-play-services:1.11.0")
        "${build}Implementation"(platform("com.google.firebase:firebase-bom:35.3.0"))
        "${build}Implementation"("com.google.firebase:firebase-messaging")
    }
    "fdroidImplementation"("org.unifiedpush.android:connector:3.3.6")
    // The QR scanner: CameraX for the frames, ZXing to read them, without Google Play services.
    implementation("androidx.camera:camera-camera2:1.7.0")
    implementation("androidx.camera:camera-lifecycle:1.7.0")
    implementation("androidx.camera:camera-view:1.7.0")
    implementation("com.google.zxing:core:3.6.0")
    constraints {
        // Guava comes in through the libraries above at 33.3.1, which GHSA-xxph-c9ww-hj94
        // affects; 33.7.2 fixes it.
        implementation("com.google.guava:guava:33.8.0-android")
    }

    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-tooling-preview")
    debugImplementation("androidx.compose.ui:ui-tooling")
    implementation("androidx.activity:activity-compose:1.13.0")
    implementation("androidx.core:core-ktx:1.20.0")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.11.0")

    testImplementation("junit:junit:4.13.2")
    // The screens driven as a person would, on the JVM (ScreensTest).
    testImplementation(platform("androidx.compose:compose-bom:2026.12.00"))
    testImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
    testImplementation("org.robolectric:robolectric:4.18.1")
    testImplementation("androidx.test:core:1.7.0")
    testImplementation("androidx.test.ext:junit:1.3.0")
    // Reads the examples of the shared screens (ExamplesTest): Protobuf's JSON into the kit's messages.
    testImplementation("com.squareup.wire:wire-moshi-adapter:7.2.2")
    // The screenshots (ScreenshotTest), drawn by Robolectric's native graphics.
    testImplementation("io.github.takahirom.roborazzi:roborazzi:1.82.0")
    testImplementation("io.github.takahirom.roborazzi:roborazzi-compose:1.82.0")

    // The instrumented tests on an emulator (src/androidTest): the screens with Compose's
    // test rule, the system's own screens (notifications, the share sheet) with UI Automator.
    androidTestImplementation(platform("androidx.compose:compose-bom:2026.12.00"))
    androidTestImplementation("androidx.compose.ui:ui-test-junit4")
    // Compose's test rule brings Espresso 3.5, whose touches reach for
    // InputManager.getInstance, which Android 17 no longer has; 3.7 takes
    // the system's InputManager service.
    androidTestImplementation("androidx.test.espresso:espresso-core:3.7.0")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test:rules:1.7.0")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test.uiautomator:uiautomator:2.4.1")
}

// Google's services plugin reads google-services.json for the full and play builds. The fdroid
// build takes nothing from it: its tasks are off, so the F-Droid APK, which F-Droid builds from
// the tag with the plugin removed (packaging/fdroid/tools.cbb.yml), stays the same as ours. A
// checkout without the file (a fork) builds without push.
googleServices {
    missingGoogleServicesStrategy = com.google.gms.googleservices.GoogleServicesPlugin.MissingGoogleServicesStrategy.IGNORE
}
tasks.configureEach {
    if (name.startsWith("process") && name.contains("Fdroid") && name.endsWith("GoogleServices")) enabled = false
}
