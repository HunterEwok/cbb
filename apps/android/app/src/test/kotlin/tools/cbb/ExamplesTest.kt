// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.content.pm.PackageManager
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.core.content.edit
import androidx.test.core.app.ApplicationProvider
import cbb.api.v1.JoiningScreen
import cbb.api.v1.Screen
import com.github.takahirom.roborazzi.ExperimentalRoborazziApi
import com.github.takahirom.roborazzi.RoborazziOptions
import com.github.takahirom.roborazzi.RoborazziTaskType
import com.github.takahirom.roborazzi.captureScreenRoboImage
import java.io.File
import java.time.Instant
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
import tools.cbb.kit.Screens.AD
import tools.cbb.kit.Screens.CR
import tools.cbb.kit.Screens.DC
import tools.cbb.kit.Screens.FL
import tools.cbb.kit.Screens.GC
import tools.cbb.kit.Screens.HM
import tools.cbb.kit.Screens.JI
import tools.cbb.kit.Screens.JN
import tools.cbb.kit.Screens.MV
import tools.cbb.kit.Screens.NT
import tools.cbb.kit.Screens.PS
import tools.cbb.kit.Screens.SF
import tools.cbb.kit.Screens.SV
import tools.cbb.kit.Screens.WH
import tools.cbb.kit.can
import tools.cbb.kit.has

/**
 * Draws every example of the shared screens (screens/examples, docs/screens.md)
 * with the app's own views, in English and Russian: exactly the buttons that
 * the logic names are there, and those can be pressed that it says can. With
 * CBB_SCREEN_PICTURES it leaves a picture of each there, for a person to look at.
 */
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w411dp-h891dp-xxhdpi")
@ConscryptMode(ConscryptMode.Mode.OFF)
class ExamplesTest(private val file: String, private val lang: String) {
    companion object {
        private val files = mapOf(
            "mv" to 20, "ad" to 20, "jn" to 5, "ji" to 5, "in" to 5, "cr" to 8, "lv" to 8, "fl" to 5, "sf" to 5,
            "dc" to 9, "ps" to 9, "gc" to 9, "nt" to 12, "hm" to 12, "wh" to 12, "sv" to 12,
        )

        @JvmStatic
        @ParameterizedRobolectricTestRunner.Parameters(name = "{0}-{1}")
        fun cases() = files.keys.flatMap { listOf(arrayOf(it, "en"), arrayOf(it, "ru")) }

        /** When the codes of the examples end (expiresMs). */
        private const val CODES_END = 1_798_790_400_000

        /** Buttons that stand elsewhere: in the bar of the page, in a menu, on the tiles and the cards of the devices. */
        private val ELSEWHERE = setOf(MV.cancel, CR.cancel, FL.close, FL.send, DC.actionsOff, HM.mute)

        /** A notice, a device that keeps a copy and a quick action have a button each. */
        private val MANY = setOf(GC.keep, GC.drop, NT.notMe, NT.close, NT.answer, NT.erase, NT.gone, NT.move, NT.device, DC.action, WH.trust)

        /** Buttons that go on with what a person types, and nothing is typed here. */
        private val TYPED = setOf(MV.keySheet, MV.earlierSheet, AD.code, JN.code, JI.code, SV.link)
    }

    @get:Rule val compose = createComposeRule()

    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val out = System.getenv("CBB_SCREEN_PICTURES")?.takeIf { it.isNotEmpty() }?.let(::File)

    @Before
    fun setUp() {
        RuntimeEnvironment.setQualifiers("+$lang-night")
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit().clear().commit()
        // A phone has a camera, and the person has not allowed it yet.
        shadowOf(context.packageManager).setSystemFeature(PackageManager.FEATURE_CAMERA_ANY, true)
    }

    @Test
    fun everyExample() {
        val examples = Examples.read(file)
        assertTrue("$file has ${examples.size} screens", examples.size >= files.getValue(file))
        val names = examples.flatMap { e -> e.screen.buttons.map { it.name } }.toSet()
        var at by mutableIntStateOf(0)
        compose.setContent {
            AppTheme("terminal", Appearance.DARK) {
                // The codes of the examples are good for nine minutes more.
                CompositionLocalProvider(LocalClock provides { CODES_END - 9 * 60_000 }) {
                    AppBackground { key(at) { Shown(examples[at]) } }
                }
            }
        }
        val wrong = mutableListOf<String>()
        for ((i, example) in examples.withIndex()) {
            at = i
            compose.waitForIdle()
            val which = "$file-$lang-%02d".format(i + 1)
            if (out != null && !nothing(example.screen)) picture(which)
            wrong += looked(example, names).map { "$which: $it" }
        }
        assertTrue(wrong.joinToString("\n"), wrong.isEmpty())
    }

    /** No files came, none go: the app shows the devices alone, as the iPhone's does, so there is nothing to look at. */
    private fun nothing(screen: Screen): Boolean =
        screen.problem == null && screen.files?.let { it.came.isEmpty() && it.coming.isEmpty() && it.going.isEmpty() && it.opened == null } == true

    // RoborazziTaskType.Record writes the picture whatever the task: an
    // experimental option of Roborazzi's.
    @OptIn(ExperimentalRoborazziApi::class)
    private fun picture(which: String) =
        captureScreenRoboImage(File(out, "$which.png").path, RoborazziOptions(taskType = RoborazziTaskType.Record))

    /** What does not agree with the logic. */
    private fun looked(example: Example, names: Set<String>): List<String> {
        val screen = example.screen
        val wrong = mutableListOf<String>()

        /** A control is there, as many times as [count] says, and one of them can be pressed just when [can] says. */
        fun check(tag: String, count: Int, can: Boolean) {
            val shown = nodes(tag)
            if (shown.size != count) wrong += "$tag is there ${shown.size} times, not $count"
            if (shown.any(::enabled) != (can && count > 0)) wrong += "$tag can be pressed: ${!can}"
        }

        /** The same for a button of the logic, which is there when it says so. */
        fun button(name: String, can: Boolean = screen.can(name)) = check(name, if (screen.has(name)) 1 else 0, can)
        // A paste on its way says what it waits for in its place.
        val problem = screen.problem != null && !(screen.name == PS.name && screen.wait != null)
        if (nodes("${screen.name}.problem").isNotEmpty() != problem) wrong += "the problem is there: ${!problem}"
        // The new key's view has its own buttons for its answers.
        if (example.key != null) {
            for (part in listOf("yubikey", "done")) check("${screen.name}.$part", 1, screen.wait == null)
            return wrong
        }
        // What leaving covers the whole screen with has no buttons, nor has the dialog that says why it failed.
        if (screen.leave != null && (LeaveQuestion.covering(screen) != null || problem)) return wrong
        val devices = screen.move?.devices.orEmpty()
        for (row in devices) check("${MV.device}.${row.device!!.id.hex()}", 1, screen.can(MV.device) && !row.me)
        val files = screen.files
        for (name in names - ELSEWHERE) {
            when (name) {
                MV.device, MV.keyCard, MV.earlierSheet, MV.earlierCard -> Unit
                // Trying again is offered only where it can be done.
                MV.retry -> check(name, if (screen.can(name)) 1 else 0, true)
                // Before a code is sent only a link may bring another.
                AD.code, JN.code, JI.code -> check(name, if (screen.has(name) && screen.joining?.step != JoiningScreen.Step.SEND) 1 else 0, false)
                // A card stands for each of the files, also while none can be pressed.
                FL.open -> check(name, if (files?.opened == null) files?.came.orEmpty().size else 0, screen.can(name))
                FL.sendAgain, FL.drop -> check(name, if (files?.opened == null) files?.going.orEmpty().count { it.problem != null } else 0, screen.can(name))
                SF.device -> check(name, screen.send?.devices.orEmpty().size, screen.can(name))
                in TYPED -> button(name, can = false)
                in MANY -> if (nodes(name).isNotEmpty() != screen.has(name) || nodes(name).any(::enabled) != screen.can(name)) wrong += "$name is there ${nodes(name).size} times"
                else -> button(name)
            }
        }
        if (screen.move != null) wrong += ways(screen)
        return wrong
    }

    /** The ways to give a recovery key, and the one to add an earlier key, each behind a button of its own. */
    private fun ways(screen: Screen): List<String> {
        val wrong = mutableListOf<String>()
        fun both(sheet: String, card: String) {
            val can = screen.can(card)
            if (nodes("MV.other").map(::enabled) != listOf(can)) wrong += "the other way can be chosen: ${!can}"
            if (!can) return
            compose.onNodeWithTag("MV.other").performScrollTo().performClick()
            compose.waitForIdle()
            if (nodes(card).map(::enabled) != listOf(false)) wrong += "$card is not there, or goes on with nothing typed"
            if (nodes(sheet).isNotEmpty()) wrong += "$sheet is there beside the other way"
        }
        if (screen.has(MV.keyCard)) both(MV.keySheet, MV.keyCard)
        val earlier = nodes("MV.earlier").map(::enabled)
        if (earlier != if (screen.has(MV.earlierSheet)) listOf(screen.can(MV.earlierSheet)) else emptyList()) wrong += "an earlier key can be added: $earlier"
        if (earlier == listOf(true)) {
            compose.onNodeWithTag("MV.earlier").performScrollTo().performClick()
            compose.waitForIdle()
            if (nodes(MV.earlierSheet).map(::enabled) != listOf(false)) wrong += "${MV.earlierSheet} is not there, or goes on with nothing typed"
            both(MV.earlierSheet, MV.earlierCard)
        }
        return wrong
    }

    private fun nodes(tag: String): List<SemanticsNode> = compose.onAllNodes(hasTestTag(tag), useUnmergedTree = true).fetchSemanticsNodes()

    private fun enabled(node: SemanticsNode) = SemanticsProperties.Disabled !in node.config

    /** The screen as the app draws it, without the page around it. */
    @Composable
    private fun Shown(example: Example) {
        val screen = example.screen
        val problem = screen.problem?.let { AppModel.Note(AppModel.words(context, screen, it), error = true) }
        val press: Pressed = { _, _ -> }
        if (example.key != null) {
            RecoveryKeyView(
                example.key, Instant.parse("2027-01-01T09:00:00Z"), screen.name, moves = screen.move != null, problem, screen.waits,
                onSheet = false, show = {}, seal = { false }, cancel = {}, done = {},
            )
            return
        }
        Column(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(Tokens.spacingLarge),
            verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium),
        ) {
            when {
                screen.move != null -> MoveView(null, screen, problem, press)
                screen.joining != null -> JoiningView(null, screen, problem, { throw it }, press)
                screen.create != null -> CreateView(screen, problem, press)
                screen.files?.opened != null -> OpenedFilesView(screen, problem, busy = false) {}
                screen.files != null -> FilesCards(screen, problem, { e, _ -> AppModel.Note(AppModel.summary(e), error = true) }, {}, press)
                screen.send != null -> SendFilesView(screen, press)
                screen.paste != null -> PasteForm(screen, screen.about, problem, busy = false, {}, { _, _ -> })
                screen.device != null -> DeviceCard(screen, problem, {}, {}, press)
                screen.copies != null -> CopiesForm(screen, problem, press)
                screen.notices != null -> NoticesCard(screen, problem, emptyMap(), {}, press)
                screen.why != null -> WhyForm(screen, problem, details = false, {}, updates = true, press)
                screen.server != null -> ServerForm(null, screen, problem, press)
                screen.home != null -> {
                    ConnectionMark(screen.home!!.mark)
                    SyncSwitches(screen) {}
                    Problem(HM.name, problem)
                    InternetQuestion(screen) {}
                }
                screen.leave != null -> {
                    val covering = LeaveQuestion.covering(screen)
                    if (covering != null) CoverScreen(covering) else LeaveDialog(screen, if (problem != null) AppModel.Leaves.FAILED else AppModel.Leaves.ASKS, problem, {}) {}
                }
            }
        }
    }
}
