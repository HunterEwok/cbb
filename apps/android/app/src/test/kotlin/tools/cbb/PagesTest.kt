// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.KeyguardManager
import android.app.UiModeManager
import android.content.Context
import android.content.pm.PackageManager
import android.content.res.Configuration
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.core.content.edit
import androidx.test.core.app.ApplicationProvider
import cbb.api.v1.HomeScreen
import cbb.api.v1.JoiningScreen
import cbb.api.v1.MoveScreen
import cbb.api.v1.Screen
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.RoborazziOptions
import com.github.takahirom.roborazzi.RoborazziTaskType
import com.github.takahirom.roborazzi.captureScreenRoboImage
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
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
import tools.cbb.kit.Screens.HM
import tools.cbb.kit.Screens.SV

/**
 * The pages of the app as a person meets them, each with its bar and its
 * buttons around what ExamplesTest draws: Start, Home with the group of the
 * stores' pictures, the card of a device, Settings and what opens over them, on
 * a phone, a tablet and a TV. Each page opens with its title. With
 * CBB_SCREEN_PICTURES it leaves a picture of each there, for a person to look at.
 */
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35])
@ConscryptMode(ConscryptMode.Mode.OFF)
class PagesTest(private val form: String, private val lang: String, private val night: Boolean) {
    companion object {
        private const val PHONE = "w411dp-h891dp-port"
        private const val TABLET = "w1280dp-h800dp-land"
        private const val TV = "w960dp-h540dp-land-television"

        @JvmStatic
        @ParameterizedRobolectricTestRunner.Parameters(name = "{0}-{1}-{2}")
        fun cases() = listOf(
            arrayOf<Any>("phone", "ru", true), arrayOf<Any>("phone", "ru", false), arrayOf<Any>("phone", "en", true),
            arrayOf<Any>("tablet", "ru", true), arrayOf<Any>("tablet", "ru", false), arrayOf<Any>("tv", "ru", true),
        )
    }

    @get:Rule val compose = createComposeRule()

    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val out = System.getenv("CBB_SCREEN_PICTURES")?.takeIf { it.isNotEmpty() }?.let(::File)
    private var shots = 0
    private lateinit var model: AppModel

    @Before
    fun setUp() {
        val size = if (form == "phone") PHONE else if (form == "tablet") TABLET else TV
        RuntimeEnvironment.setQualifiers("$lang-$size-${if (night) "night" else "notnight"}-${if (form == "phone") "xxhdpi" else "xhdpi"}")
        if (form == "tv") shadowOf(context.getSystemService(UiModeManager::class.java)).setCurrentModeType(Configuration.UI_MODE_TYPE_TELEVISION)
        shadowOf(context.packageManager).setSystemFeature(PackageManager.FEATURE_CAMERA_ANY, form != "tv")
        // The key store's first key is Robolectric's to lack: the screens as on a phone that has one.
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit().clear().putBoolean("prepared", true).commit()
        context.getSharedPreferences("tips", Context.MODE_PRIVATE).edit().clear().putBoolean("autoSendCard", true).commit()
        model = AppModel(context)
    }

    private fun str(id: Int, vararg of: Any) = context.getString(id, *of)

    // RoborazziTaskType.Record writes the picture whatever the task: an
    // experimental option of Roborazzi's.
    @OptIn(ExperimentalRoborazziApi::class)
    private fun look(name: String) {
        compose.waitForIdle()
        shots++
        if (out == null) return
        val which = "page-$form-$lang-${if (night) "dark" else "light"}-%02d-$name".format(shots)
        captureScreenRoboImage(File(out, "$which.png").path, RoborazziOptions(taskType = RoborazziTaskType.Record))
    }

    /** The first example of a file that fits. */
    private fun example(file: String, fits: (Screen) -> Boolean): Screen = Examples.read(file).first { it.screen.problem == null && it.screen.wait == null && fits(it.screen) }.screen

    private fun joining(file: String, step: JoiningScreen.Step) = example(file) { it.joining?.step == step && (it.joining?.code?.expires_ms ?: 0) >= 0 }

    private val group = when (form) {
        "phone" -> StoreScreenshotsTest.group
        "tablet" -> TabletStoreScreenshotsTest.group
        else -> TvStoreScreenshotsTest.group
    }

    private fun home(vararg also: Screen) = model.showcase(group, root = form != "tv", also = also.toList())

    /** Home as it stands when all is well. */
    private val mark = Screen(name = HM.name, buttons = listOf(HM.off, HM.internetOff, HM.mute).map { Screen.Button(name = it, can = true) }, home = HomeScreen(on = true, internet = true, mark = HomeScreen.Mark.GOOD))

    /** Opens [screen] with [by], sees its title, and closes it again. */
    private fun page(name: String, title: String, screen: Screen, by: () -> Unit, close: () -> Unit) {
        model.screens.showcase(listOf(mark, screen))
        by()
        compose.waitForIdle()
        assertTrue("$title is not there", compose.onAllNodes(hasText(title)).fetchSemanticsNodes().isNotEmpty())
        look(name)
        close()
        compose.waitForIdle()
    }

    private fun joins(name: String, screen: Screen, title: Int) = page(name, str(title), screen, { model.join(AppModel.Joins(screen.name)) }, { model.leaveJoining() })

    @Test
    fun pages() {
        compose.setContent { CompositionLocalProvider(LocalClock provides Examples.clock) { Root(model) } }
        look("start")
        joins("join", joining("jn", JoiningScreen.Step.SHOW), R.string.join_group)
        if (form != "tv") {
            joins("join-invitation", joining("ji", JoiningScreen.Step.TAKE), R.string.invitation_join)
            joins("invited", joining("ji", JoiningScreen.Step.INVITATION), R.string.invitation_join)
            page("restore", str(R.string.restore_group), example("mv") { it.move?.step == MoveScreen.Step.KEY && it.move?.restores == true }, { model.openMove() }, { model.leaveMove() })
        }
        home(mark)
        look("home")
        if (form == "tv") return
        home(mark, example("nt") { it.notices!!.notices.size > 1 }, example("fl") { it.files!!.came.isNotEmpty() && it.files!!.coming.isNotEmpty() })
        look("home-notices")
        joins("add", joining("ad", JoiningScreen.Step.TAKE), R.string.add_device)
        joins("add-asks", joining("ad", JoiningScreen.Step.ASKS), R.string.add_device)
        joins("invite", joining("in", JoiningScreen.Step.SHOW), R.string.invite_send)
        page("move", str(R.string.change_root), example("mv") { it.move?.step == MoveScreen.Step.DEVICES && it.move?.restores != true }, { model.openMove() }, { model.leaveMove() })
        page("server", str(R.string.kind_server), example("sv") { it.server?.main == true }, { model.server = AppModel.ServerOpens() }, { model.server = null })
        home(mark, StoreScreenshotsTest.card)
        compose.onNodeWithText("studio-mac").performClick()
        look("device")
    }

    /** No screen shows, and nothing opens, before the person entered (docs/apps.md, "Entering the app"). A TV asks nobody. */
    @Test
    fun entry() {
        home(mark)
        shadowOf(context.getSystemService(KeyguardManager::class.java)).setIsDeviceSecure(true)
        model.entry.comes(0)
        compose.setContent { CompositionLocalProvider(LocalClock provides Examples.clock) { Root(model) } }
        val link = "cbb://server?a=example.org"
        model.link = link
        compose.waitForIdle()
        compose.onAllNodesWithTag("unlock").assertCountEquals(if (form == "tv") 0 else 1)
        if (form == "tv") return
        look("entry")
        assertEquals(link, model.link)
        assertEquals(null, model.server)
    }

    @Test
    fun settings() {
        home(mark)
        compose.setContent { CompositionLocalProvider(LocalClock provides Examples.clock) { Root(model) } }
        compose.waitForIdle()
        if (form == "phone") {
            compose.onNodeWithContentDescription(str(R.string.more)).performClick()
            compose.onNodeWithText(str(R.string.settings)).performClick()
            look("settings")
            compose.onNodeWithTag(SV.name).assertExists()
            compose.onNodeWithTag("leave").performScrollTo()
            look("settings-end")
        } else {
            if (form == "tv") compose.onNodeWithContentDescription(str(R.string.menu)).performClick()
            compose.onNodeWithText(str(R.string.appearance)).performClick()
            look("settings")
        }
    }
}
