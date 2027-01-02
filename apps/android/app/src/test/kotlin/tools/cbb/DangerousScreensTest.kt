// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import cbb.api.v1.Device
import cbb.api.v1.DeviceScreen
import cbb.api.v1.JoiningScreen
import cbb.api.v1.LeaveScreen
import cbb.api.v1.ProcessState
import cbb.api.v1.Screen
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.RoborazziOptions
import com.github.takahirom.roborazzi.RoborazziTaskType
import com.github.takahirom.roborazzi.captureScreenRoboImage
import java.io.File
import java.time.Instant
import java.util.Locale
import okio.ByteString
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
import tools.cbb.kit.Screens.DC
import tools.cbb.kit.Screens.IN
import tools.cbb.kit.Screens.LV

/**
 * The phone's part of the sheet of the dangerous screens (docs/testing.md,
 * "The dangerous screens"): each screen where a person decides something the
 * group's safety depends on, in the project's eight languages, drawn by
 * Robolectric's native graphics into $CBB_DANGEROUS_SHEET/android, a picture
 * and its words for each; the tray's test (apps/desktop/dangerous_test.go)
 * puts them on the sheet. Skipped when CBB_DANGEROUS_SHEET is not set. The
 * screens are drawn with made-up devices: a group needs the Keystore, which
 * Robolectric lacks.
 */
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w411dp-h891dp-xxhdpi")
@ConscryptMode(ConscryptMode.Mode.OFF)
class DangerousScreensTest(private val lang: String) {
    companion object {
        @JvmStatic
        @ParameterizedRobolectricTestRunner.Parameters(name = "{0}")
        fun languages() = Readers.languages.map { arrayOf(it) }
    }

    @get:Rule val compose = createComposeRule()

    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val out = System.getenv("CBB_DANGEROUS_SHEET")?.takeIf { it.isNotEmpty() }?.let { File(it, "android") }

    /** The language as the sheet names it: Hebrew is he, not Android's iw. */
    private val sheetLang get() = if (lang == "iw") "he" else lang

    @Before
    fun setUp() {
        assumeTrue("CBB_DANGEROUS_SHEET names no directory for the sheet", out != null)
        RuntimeEnvironment.setQualifiers("+$lang-night")
        Locale.setDefault(Locale.forLanguageTag(sheetLang))
    }

    private fun show(content: @Composable () -> Unit) {
        compose.setContent {
            AppTheme("terminal", Appearance.DARK) {
                AppBackground { Box(Modifier.fillMaxSize().padding(16.dp)) { content() } }
            }
        }
        compose.waitForIdle()
    }

    /** The picture of every window, and the words on it. */
    // RoborazziTaskType.Record writes the picture whatever the task: an
    // experimental option of Roborazzi's.
    @OptIn(ExperimentalRoborazziApi::class)
    private fun shoot(screen: String) {
        val dir = out!!.also { it.mkdirs() }
        // Written on every run: these pictures are for reading, not compared.
        captureScreenRoboImage(File(dir, "$screen-$sheetLang.png").path, RoborazziOptions(taskType = RoborazziTaskType.Record))
        val words = compose.onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.Text), useUnmergedTree = true)
            .fetchSemanticsNodes().flatMap { n -> n.config[SemanticsProperties.Text].map { it.text } }
        File(dir, "$screen-$sheetLang.txt").writeText(words.joinToString("\n"))
    }

    /** The question before the button [name] of the card of Anna's laptop. */
    private fun card(name: String, as_: String) {
        val screen = Screen(
            name = DC.name, buttons = listOf(Screen.Button(name = name, can = true)),
            device = DeviceScreen(device = Device(id = ByteString.of(2), name = "Anna's laptop"), manages = true),
        )
        show { DeviceCard(screen, null, {}, {}) { _, _ -> } }
        compose.onNodeWithTag(name).performClick()
        compose.waitForIdle()
        shoot(as_)
    }

    @Test
    fun remove() = card(DC.remove, "remove")

    /** A question of LV, with the devices that stay. */
    private fun leaving(step: LeaveScreen.Step, button: String, closed: Boolean = false) {
        val screen = Screen(
            name = LV.name, buttons = listOf(Screen.Button(name = button, can = true)),
            leave = LeaveScreen(step = step, others = if (closed) emptyList() else listOf("MacBook", "Anna's laptop"), recovery = true, closed = closed),
        )
        show { LeaveDialog(screen, AppModel.Leaves.ASKS, null, {}) {} }
    }

    @Test
    fun closeGroup() {
        leaving(LeaveScreen.Step.CLOSE, LV.close)
        shoot("close-group")
    }

    @Test
    fun leaveWithoutClosing() {
        leaving(LeaveScreen.Step.BEHIND, LV.leaveOpen)
        shoot("leave-behind")
    }

    @Test
    fun leaveClosedGroup() {
        leaving(LeaveScreen.Step.LEAVE, LV.leave, closed = true)
        shoot("leave-closed")
    }

    /** The question about a device that used an invitation, with the fingerprint that it must show too. */
    @Test
    fun invitation() {
        val screen = Screen(
            name = IN.name, buttons = listOf(IN.accept, IN.decline).map { Screen.Button(name = it, can = true) },
            joining = JoiningScreen(
                step = JoiningScreen.Step.ASKS,
                asks = ProcessState.Confirm(name = "Anna's laptop", kind = cbb.api.v1.DeviceKind.COMPUTER, fingerprint = "95033 69295 39689 82151 53342 19187"),
            ),
        )
        show { JoiningView(null, screen, null, { throw it }) { _, _ -> } }
        shoot("invite-fingerprint")
    }

    @Test
    fun recoverySheet() {
        // Not a key: the sheet's words in its layout, as the phone shows them once.
        val sheet = RecoverySheet("CBB-RECOVERY-EXAMPLE-NOT-A-KEY", "ABCD-EFGH-IJKL-MNOP-QRST-UVWX-YZ23-4567")
        show { RecoverySheetDialog(sheet, Instant.parse("2026-11-12T09:00:00Z"), done = {}) }
        // First the choice of where to save it; the sheet shows once chosen.
        shoot("recovery-choice")
        compose.onNodeWithText(context.getString(R.string.recovery_write_sheet)).performClick()
        compose.waitForIdle()
        shoot("recovery-sheet")
        // The button is under the sheet, below the fold in most languages.
        compose.onNodeWithText(context.getString(R.string.back)).performScrollTo().performClick()
        compose.waitForIdle()
        compose.onNodeWithText(context.getString(R.string.recovery_done)).performClick()
        compose.waitForIdle()
        shoot("recovery-kept")
    }
}
