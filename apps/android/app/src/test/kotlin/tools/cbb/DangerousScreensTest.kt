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
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.RoborazziOptions
import com.github.takahirom.roborazzi.RoborazziTaskType
import com.github.takahirom.roborazzi.captureScreenRoboImage
import java.io.File
import java.time.Instant
import java.util.Locale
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

    @Test
    fun remove() {
        show { RemoveConfirm("Anna's laptop", dismiss = {}) {} }
        shoot("remove")
    }

    /** The main device's button, and its question before it closes the group or, once that is [closed], leaves it; or, with [keysGone], whether to leave it to the others. */
    private fun leaving(closed: Boolean, keysGone: Boolean = false) {
        val model = AppModel(context)
        model.showcase(
            listOf(
                LiveGroup.Device("me", "Pixel", online = true, role = "phone", os = "android", isSelf = true, admin = true, isRoot = true),
                LiveGroup.Device("mac", "MacBook", online = true, role = "computer", os = "macos"),
                LiveGroup.Device("laptop", "Anna's laptop", online = false, role = "computer", os = "windows"),
            ),
        )
        model.groupClosed = closed
        model.keysGone = keysGone
        show { LeaveButton(model) }
        if (keysGone) return
        compose.onNodeWithText(context.getString(if (closed) R.string.leave_group else R.string.close_group)).performClick()
        compose.waitForIdle()
    }

    @Test
    fun closeGroup() {
        leaving(closed = false)
        shoot("close-group")
    }

    @Test
    fun leaveWithoutClosing() {
        leaving(closed = false, keysGone = true)
        shoot("leave-behind")
    }

    @Test
    fun leaveClosedGroup() {
        leaving(closed = true)
        shoot("leave-closed")
    }

    @Test
    fun invitation() {
        show { InviteAsk(LiveGroup.Asking("Anna's laptop", cbb.api.v1.DeviceKind.COMPUTER, "95033 69295 39689 82151 53342 19187")) {} }
        shoot("invite-fingerprint")
    }

    @Test
    fun recoverySheet() {
        // Not a key: the sheet's words in its layout, as the phone shows them once.
        val sheet = LiveGroup.RecoverySheet("CBB-RECOVERY-EXAMPLE-NOT-A-KEY", "ABCD-EFGH-IJKL-MNOP-QRST-UVWX-YZ23-4567")
        show { RecoverySheetDialog(sheet, Instant.parse("2026-11-12T09:00:00Z")) {} }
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
