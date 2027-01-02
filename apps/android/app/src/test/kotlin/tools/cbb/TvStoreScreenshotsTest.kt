// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.UiModeManager
import android.content.Context
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Canvas
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.core.content.ContextCompat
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
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.ParameterizedRobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode
import org.robolectric.annotation.GraphicsMode
import tools.cbb.kit.Member

/**
 * The Android TV pictures of Google Play, beside the phone's
 * (StoreScreenshotsTest): four TV screenshots in 16:9, 1920 by 1080 (Home
 * light and dark, a device's details, Appearance in Settings), and the TV
 * banner, 1280 by 720, drawn from the TV launcher's banner. The TV is an
 * ordinary member of the App Store's made-up group, as a TV joins
 * (docs/apps.md, "Android TV"). Skipped unless CBB_STORE_SCREENSHOTS is set:
 *
 *     CBB_STORE_SCREENSHOTS=1 ./gradlew :app:testFullDebugUnitTest --tests tools.cbb.TvStoreScreenshotsTest
 */
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
// 960 by 540 dp at two pixels a dp: 1920 by 1080 pixels, a TV's 16:9.
@Config(sdk = [35], qualifiers = "w960dp-h540dp-land-television-xhdpi")
@ConscryptMode(ConscryptMode.Mode.OFF)
class TvStoreScreenshotsTest(private val locale: String) {
    companion object {
        @JvmStatic
        @ParameterizedRobolectricTestRunner.Parameters(name = "{0}")
        fun locales() = listOf(arrayOf("en-US"), arrayOf("ru-RU"))

        /** The phone's made-up group with this TV in it, an ordinary member. */
        val group = listOf(
            LiveGroup.Device(
                "08", "living-room-tv", online = true, os = "android", isSelf = true,
                device = Member.DeviceInfo(form = "tv", osVersion = "14"), mode = "receive",
            ),
        ) + StoreScreenshotsTest.group.map { it.copy(isSelf = false) }
    }

    @get:Rule val compose = createComposeRule()

    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val lang get() = locale.substringBefore('-')
    private val images get() = File("fastlane/metadata/android/$locale/images")

    @Before
    fun setUp() {
        assumeTrue("CBB_STORE_SCREENSHOTS is not set", !System.getenv("CBB_STORE_SCREENSHOTS").isNullOrEmpty())
        Locale.setDefault(Locale.forLanguageTag(locale))
        shadowOf(context.getSystemService(UiModeManager::class.java)).setCurrentModeType(Configuration.UI_MODE_TYPE_TELEVISION)
        val settings = context.getSharedPreferences("settings", Context.MODE_PRIVATE)
        settings.edit().clear().commit()
        settings.edit().putBoolean("prepared", true).commit()
        context.getSharedPreferences("tips", Context.MODE_PRIVATE).edit().clear().putBoolean("autoSendCard", true).commit()
    }

    private fun screens(night: Boolean, shots: List<Pair<Int, () -> Unit>>) {
        RuntimeEnvironment.setQualifiers("+$lang-${if (night) "night" else "notnight"}")
        val model = AppModel(context)
        assertTrue("the model does not see a TV", model.isTv)
        // A TV joins as an ordinary member.
        model.showcase(group, root = false, also = listOf(StoreScreenshotsTest.membersCard))
        compose.setContent { Root(model) }
        compose.waitForIdle()
        for ((n, before) in shots) {
            before()
            compose.waitForIdle()
            shoot(File(images, "tvScreenshots/$n.png")) { compose.onRoot().captureRoboImage(it.path, roborazziOptions = record) }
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
                // A TV's wide screen keeps Settings in the sidebar, behind its menu button.
                compose.onNodeWithContentDescription(context.getString(R.string.menu)).performClick()
                compose.waitForIdle()
                compose.onNodeWithText(context.getString(R.string.appearance)).performClick()
            },
        ),
    )

    /** The TV banner of Google Play, 1280 by 720: the launcher's banner (160 by 90 dp) drawn four times as large. */
    @Test
    fun banner() {
        if (locale != "en-US") return
        val drawable = ContextCompat.getDrawable(context, R.drawable.banner)!!
        val density = context.resources.displayMetrics.density
        val w = (160 * density).toInt()
        val h = (90 * density).toInt()
        val scale = 1280f / w
        val bitmap = Bitmap.createBitmap(1280, 720, Bitmap.Config.ARGB_8888)
        Canvas(bitmap).apply {
            scale(scale, scale)
            drawable.setBounds(0, 0, w, h)
            drawable.draw(this)
        }
        val out = File(images, "tvBanner.png")
        shoot(out) { f -> f.outputStream().use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) } }
    }

    @OptIn(ExperimentalRoborazziApi::class)
    private val record = RoborazziOptions(taskType = RoborazziTaskType.Record)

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
