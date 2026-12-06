// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.test.core.app.ApplicationProvider
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.RoborazziOptions
import com.github.takahirom.roborazzi.RoborazziTaskType
import com.github.takahirom.roborazzi.captureRoboImage
import java.awt.image.BufferedImage
import java.io.File
import java.util.Locale
import javax.imageio.ImageIO
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.ParameterizedRobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode
import org.robolectric.annotation.GraphicsMode
import tools.cbb.kit.Member

/**
 * The pictures of the Android stores (docs/maintainers/store-pictures.md,
 * "Store pictures"), written into fastlane/metadata/android/<locale>/images,
 * where F-Droid reads them and from where Google Play and RuStore take them
 * by hand: four phone screenshots in 9:16 (Home light and dark, a device's
 * details, Settings), in English and Russian. Drawn by Robolectric's native graphics with the made-up group of
 * the App Store's screenshots (apps/ios/CBB/App/Showcase.swift), as a phone
 * with the root; every picture is written opaque, as the stores ask.
 * Skipped unless CBB_STORE_SCREENSHOTS is set:
 *
 *     CBB_STORE_SCREENSHOTS=1 ./gradlew :app:testFullDebugUnitTest --tests tools.cbb.StoreScreenshotsTest
 */
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
// 411 by 731 dp at three pixels a dp: 1233 by 2193 pixels, 9:16.
@Config(sdk = [35], qualifiers = "w411dp-h731dp-xxhdpi")
@ConscryptMode(ConscryptMode.Mode.OFF)
class StoreScreenshotsTest(private val locale: String) {
    companion object {
        @JvmStatic
        @ParameterizedRobolectricTestRunner.Parameters(name = "{0}")
        fun locales() = listOf(arrayOf("en-US"), arrayOf("ru-RU"))

        /** The App Store's made-up group, this phone first. */
        val group = listOf(
            LiveGroup.Device(
                "me", "ewok-pixel", online = true, role = "phone", os = "android", isSelf = true, admin = true, isRoot = true,
                device = Member.DeviceInfo(form = "phone", osVersion = "17"),
            ),
            LiveGroup.Device(
                "mac", "studio-mac", online = true, caps = listOf("admin", "dials", "hub"), os = "macos", admin = true,
                device = Member.DeviceInfo(form = "laptop", osVersion = "26.1", version = "0.6.0"), mode = "all", mayHub = true,
            ),
            LiveGroup.Device(
                "thinkpad", "thinkpad", online = true, os = "linux",
                device = Member.DeviceInfo(form = "laptop", osVersion = "Ubuntu 26.04", version = "0.6.0"), mode = "all",
            ),
            LiveGroup.Device("win", "win-desk", online = false, os = "windows", device = Member.DeviceInfo(form = "desktop", osVersion = "11")),
            LiveGroup.Device("family", "iphone", online = true, role = "phone", os = "ios", admin = true),
            LiveGroup.Device(
                "deck", "steamdeck", online = false, os = "linux", admin = true, frozen = true,
                device = Member.DeviceInfo(form = "console", osVersion = "SteamOS 3.8"),
            ),
            LiveGroup.Device(
                "pi", "pi4", online = true, os = "linux",
                device = Member.DeviceInfo(form = "board", osVersion = "Raspberry Pi OS 13", version = "0.6.0"), mode = "all",
            ),
        )
    }

    @get:Rule val compose = createComposeRule()

    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val lang get() = locale.substringBefore('-')
    private val images get() = File("fastlane/metadata/android/$locale/images")

    @Before
    fun setUp() {
        assumeTrue("CBB_STORE_SCREENSHOTS is not set", !System.getenv("CBB_STORE_SCREENSHOTS").isNullOrEmpty())
        Locale.setDefault(Locale.forLanguageTag(locale))
        val settings = context.getSharedPreferences("settings", Context.MODE_PRIVATE)
        settings.edit().clear().commit()
        // The key store's first key is Robolectric's to lack: the screens as on a phone that has one.
        settings.edit().putBoolean("prepared", true).commit()
        // Home's card that asks about Clipboard sync, answered "Not now": Home shows the devices.
        context.getSharedPreferences("tips", Context.MODE_PRIVATE).edit().clear().putBoolean("autoSendCard", true).commit()
    }

    /** Home, a device's details and Settings, light or dark as the system has it. */
    private fun screens(night: Boolean, shots: List<Pair<Int, () -> Unit>>) {
        RuntimeEnvironment.setQualifiers("+$lang-${if (night) "night" else "notnight"}")
        val model = AppModel(context)
        model.showcase(group)
        compose.setContent { Root(model) }
        compose.waitForIdle()
        for ((n, before) in shots) {
            before()
            compose.waitForIdle()
            shoot(File(images, "phoneScreenshots/$n.png")) { compose.onRoot().captureRoboImage(it.path, roborazziOptions = record) }
        }
    }

    @Test
    fun light() = screens(night = false, listOf(1 to {}, 3 to { compose.onNodeWithText("studio-mac").performClick() }))

    @Test
    fun dark() = screens(
        night = true,
        listOf(
            2 to {},
            4 to {
                // Settings is in Home's menu.
                compose.onNodeWithContentDescription(context.getString(R.string.more)).performClick()
                compose.waitForIdle()
                compose.onNodeWithText(context.getString(R.string.settings)).performClick()
            },
        ),
    )

    // Recorded whatever the task: an experimental option of Roborazzi's.
    @OptIn(ExperimentalRoborazziApi::class)
    private val record = RoborazziOptions(taskType = RoborazziTaskType.Record)

    /** Draws a picture into out, then writes it again without its alpha channel: the stores take opaque pictures. */
    private fun shoot(out: File, capture: (File) -> Unit) {
        out.parentFile!!.mkdirs()
        capture(out)
        val drawn = ImageIO.read(out)
        val opaque = BufferedImage(drawn.width, drawn.height, BufferedImage.TYPE_INT_RGB)
        opaque.createGraphics().apply {
            drawImage(drawn, 0, 0, java.awt.Color.WHITE, null)
            dispose()
        }
        ImageIO.write(opaque, "png", out)
    }
}
