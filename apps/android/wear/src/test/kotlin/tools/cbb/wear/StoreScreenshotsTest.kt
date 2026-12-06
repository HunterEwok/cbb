// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.wear

import android.content.Context
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollToIndex
import androidx.test.core.app.ApplicationProvider
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.RoborazziOptions
import com.github.takahirom.roborazzi.RoborazziTaskType
import com.github.takahirom.roborazzi.captureRoboImage
import java.awt.image.BufferedImage
import java.io.File
import java.util.Locale
import javax.imageio.ImageIO
import kotlinx.coroutines.MainScope
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.ParameterizedRobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import tools.cbb.WatchState

/**
 * The Wear OS app's pictures for Google Play (docs/maintainers/store-pictures.md,
 * "Store pictures"), written into the phone app's
 * fastlane/metadata/android/<locale>/images/wearScreenshots: three square
 * screenshots (the switches, the devices, the latest events), in English and
 * Russian, with the made-up group of the phone's StoreScreenshotsTest. Google
 * Play asks for square pictures of at least 384 pixels without the watch's
 * frame or its round mask; they are written opaque. The events are the phone's
 * own texts, read from its string files, as the phone sends them. Skipped
 * unless CBB_STORE_SCREENSHOTS is set:
 *
 *     CBB_STORE_SCREENSHOTS=1 ./gradlew :wear:testDebugUnitTest --tests tools.cbb.wear.StoreScreenshotsTest
 */
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
// 227 by 227 dp at two pixels a dp: 454 by 454 pixels, a Pixel Watch's size.
@Config(sdk = [35], qualifiers = "w227dp-h227dp-round-watch-xhdpi")
class StoreScreenshotsTest(private val locale: String) {
    companion object {
        @JvmStatic
        @ParameterizedRobolectricTestRunner.Parameters(name = "{0}")
        fun locales() = listOf(arrayOf("en-US"), arrayOf("ru-RU"))

        /** The phone's made-up group (the phone's StoreScreenshotsTest), the watch's phone first. */
        val devices = listOf(
            WatchState.Device("me", "ewok-pixel", "phone", online = true, phone = true),
            WatchState.Device("mac", "studio-mac", "laptop", online = true),
            WatchState.Device("thinkpad", "thinkpad", "laptop", online = true),
            WatchState.Device("win", "win-desk", "desktop", online = false),
            WatchState.Device("family", "iphone", "phone", online = true),
            WatchState.Device("deck", "steamdeck", "console", online = false),
            WatchState.Device("pi", "pi4", "board", online = true),
        )

        /** Where each picture's item sits in the list (WearHome): the switches, the devices, the events. */
        val shots = listOf(1 to 2, 2 to 7, 3 to 13)
    }

    @get:Rule val compose = createComposeRule()

    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val lang get() = locale.substringBefore('-')
    private val images get() = File("../app/fastlane/metadata/android/$locale/images/wearScreenshots")

    @Before
    fun setUp() {
        assumeTrue("CBB_STORE_SCREENSHOTS is not set", !System.getenv("CBB_STORE_SCREENSHOTS").isNullOrEmpty())
        Locale.setDefault(Locale.forLanguageTag(locale))
        RuntimeEnvironment.setQualifiers("+$lang")
    }

    /** One of the phone's strings in this language, with its %1$s filled in. */
    private fun phoneString(name: String, arg: String): String {
        val dir = if (lang == "en") "values" else "values-$lang"
        val xml = File("../app/src/main/res/$dir/strings.xml").readText()
        val raw = Regex("<string name=\"$name\">(.*?)</string>").find(xml)?.groupValues?.get(1) ?: error("no $name in $dir")
        return raw.replace("\\'", "'").replace("%1\$s", arg)
    }

    @Test
    fun pictures() {
        val model = WearModel(context, MainScope())
        model.showcase(
            WatchState(
                hasGroup = true,
                devices = devices,
                away = WatchState.Away.AT_HOME,
                sync = true,
                events = listOf(phoneString("event_added", "pi4"), phoneString("event_made_admin", "iphone")),
            ),
        )
        compose.setContent { WearHome(model) }
        compose.waitForIdle()
        for ((n, item) in shots) {
            compose.onNode(hasScrollToIndexAction()).performScrollToIndex(item)
            compose.waitForIdle()
            shoot(File(images, "$n.png")) { compose.onRoot().captureRoboImage(it.path, roborazziOptions = record) }
        }
    }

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
            drawImage(drawn, 0, 0, java.awt.Color.BLACK, null)
            dispose()
        }
        ImageIO.write(opaque, "png", out)
    }
}
