// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The Wear OS app: the group as the phone sees it, through the Wearable Data
// Layer (docs/apps.md, Wear OS). It has the phone app's application id and
// release key, which the Data Layer requires of the two. F-Droid's build has no watch, so
// F-Droid builds only the app (docs/apps.md, "F-Droid").
import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
    id("io.github.takahirom.roborazzi")
}

val release = Properties().apply { rootDir.resolve("version.properties").reader().use { load(it) } }

// Kotlin's warnings are errors (docs/testing.md, "Warnings"); -Pcbb.warnings=report keeps
// them warnings, for the weekly look-ahead run.
val warningsAreErrors = providers.gradleProperty("cbb.warnings").map { it != "report" }.orElse(true)
kotlin { compilerOptions { allWarningsAsErrors.set(warningsAreErrors) } }

android {
    namespace = "tools.cbb.wear"
    // Android 17's first minor release (37.1), which Compose 1.13 builds against.
    compileSdk {
        version = release(37) { minorApiLevel = 1 }
    }

    defaultConfig {
        applicationId = "tools.cbb"
        // Wear OS 3.
        minSdk = 30
        targetSdk = 37
        versionCode = (findProperty("versionCode") as String? ?: release.getProperty("versionCode")).toInt()
        versionName = findProperty("versionName") as String? ?: release.getProperty("versionName")
    }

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
        // R8, shrinking only (proguard-rules.pro), as the phone app's.
        release {
            isMinifyEnabled = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.findByName("release")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
    }

    // The store pictures (StoreScreenshotsTest) run on Robolectric with the app's resources.
    testOptions {
        unitTests.isIncludeAndroidResources = true
    }
}

dependencies {
    implementation(project(":shared"))
    implementation("com.google.android.gms:play-services-wearable:20.0.1")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-play-services:1.11.0")

    implementation(platform("androidx.compose:compose-bom:2026.11.01"))
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.wear.compose:compose-foundation:1.5.0")
    implementation("androidx.wear.compose:compose-material3:1.5.0")
    implementation("androidx.activity:activity-compose:1.13.0")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.11.0")

    // The store pictures (StoreScreenshotsTest), drawn by Robolectric's native graphics.
    testImplementation("junit:junit:4.13.2")
    testImplementation(platform("androidx.compose:compose-bom:2026.11.01"))
    testImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
    testImplementation("org.robolectric:robolectric:4.18.1")
    testImplementation("androidx.test:core:1.7.0")
    testImplementation("io.github.takahirom.roborazzi:roborazzi:1.79.0")
    testImplementation("io.github.takahirom.roborazzi:roborazzi-compose:1.79.0")
}
