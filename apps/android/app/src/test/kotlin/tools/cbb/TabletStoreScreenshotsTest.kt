// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.core.content.edit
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
 * The tablet pictures of the Android stores, beside the phone's
 * (StoreScreenshotsTest): four screenshots of a tablet lying down in 16:9,
 * 1920 by 1080, the size RuStore recommends (Home light and dark with the
 * sidebar, a device's details beside the devices, Appearance in Settings), in
 * English and Russian. The tablet is the root of the App Store's made-up
 * group in the phone's place. Skipped unless CBB_STORE_SCREENSHOTS is set:
 *
 *     CBB_STORE_SCREENSHOTS=1 ./gradlew :app:testFullDebugUnitTest --tests tools.cbb.TabletStoreScreenshotsTest
 */
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
// 1280 by 720 dp at one and a half pixels a dp: 1920 by 1080 pixels, 16:9.
@Config(sdk = [35], qualifiers = "w1280dp-h720dp-land-hdpi")
@ConscryptMode(ConscryptMode.Mode.OFF)
class TabletStoreScreenshotsTest(private val locale: String) {
    companion object {
        @JvmStatic
        @ParameterizedRobolectricTestRunner.Parameters(name = "{0}")
        fun locales() = listOf(arrayOf("en-US"), arrayOf("ru-RU"))

        /** The phone's made-up group with this tablet in the phone's place. */
        val group = listOf(
            LiveGroup.Device(
                "01", "ewok-tab", online = true, role = "phone", os = "android", isSelf = true, admin = true, isRoot = true,
                device = Member.DeviceInfo(form = "tablet", osVersion = "17"),
            ),
        ) + StoreScreenshotsTest.group.drop(1)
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
        settings.edit().putBoolean("prepared", true).commit()
        context.getSharedPreferences("tips", Context.MODE_PRIVATE).edit().clear().putBoolean("autoSendCard", true).commit()
    }

    private fun screens(night: Boolean, shots: List<Pair<Int, () -> Unit>>) {
        RuntimeEnvironment.setQualifiers("+$lang-${if (night) "night" else "notnight"}")
        val model = AppModel(context)
        model.showcase(group, also = listOf(StoreScreenshotsTest.card))
        compose.setContent { Root(model) }
        compose.waitForIdle()
        for ((n, before) in shots) {
            before()
            compose.waitForIdle()
            shoot(File(images, "tenInchScreenshots/$n.png")) { compose.onRoot().captureRoboImage(it.path, roborazziOptions = record) }
        }
    }

    @Test
    fun light() = screens(night = false, listOf(1 to {}, 3 to { compose.onNodeWithText("studio-mac").performClick() }))

    @Test
    fun dark() = screens(
        night = true,
        listOf(
            2 to {},
            // A tablet keeps Settings in the sidebar.
            4 to { compose.onNodeWithText(context.getString(R.string.appearance)).performClick() },
        ),
    )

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
