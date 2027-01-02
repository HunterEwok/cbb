// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.ClipFilesResult
import cbb.api.v1.Done
import cbb.api.v1.EngineConfig
import cbb.api.v1.EngineHello
import cbb.api.v1.EngineHelloResult
import cbb.api.v1.Error
import cbb.api.v1.Event
import cbb.api.v1.CreateScreen
import cbb.api.v1.LeaveScreen
import cbb.api.v1.MoveScreen
import cbb.api.v1.ProcessAnswer
import cbb.api.v1.Request
import cbb.api.v1.Response
import cbb.api.v1.ScreenOpen
import cbb.api.v1.ScreenOutput
import cbb.api.v1.ScreenPress
import cbb.api.v1.StateGet
import kotlin.coroutines.Continuation
import kotlin.coroutines.EmptyCoroutineContext
import kotlin.coroutines.startCoroutine
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

/** The shared logic of the screens with the fake engine, from the first press to the end. */
class ScreenLogicTest {
    private object Quiet : Engine.Host {
        override fun event(event: Event) {}

        override fun log(line: String) {}
    }

    private val logged = mutableListOf<String>()

    private fun engine(scenario: String) = Engine.open(EngineConfig(name = "Pixel", os = "android", version = "0.7.0", fake = EngineConfig.Fake(scenario = scenario)), Quiet)

    /** Runs work that never waits, since the engine of the tests answers at once. */
    private fun run(work: suspend () -> Unit) {
        var ended: Result<Unit>? = null
        work.startCoroutine(Continuation(EmptyCoroutineContext) { ended = it })
        assertNotNull(ended, "the work waits for something").getOrThrow()
    }

    private fun logic(e: Engine): ScreenLogic = ScreenLogic({ logged.add(it) }, ::run) { e.call(it) }.also { tell(it, e) }

    private fun tell(l: ScreenLogic, e: Engine) = l.event(Event(state_changed = e.call(Request(state_get = StateGet())).state))

    private fun hello(e: Engine) = e.call(Request(engine_hello = EngineHello())).engine_hello!!

    private val move get() = ScreenOpen(screen = Screens.MV.name)
    private val key get() = ScreenPress(sheet = ProcessAnswer.Sheet(text = "ABCD EFGH IJKL MNOP"))

    private fun ScreenLogic.move(): MoveScreen = assertNotNull(screens[Screens.MV.name]?.move, "the screen is not there")

    @Test
    fun aMemberMovesTheGroupHere() = engine("member").use { e ->
        val l = logic(e)
        run {
            l.open(move)
            assertEquals(MoveScreen.Step.KEY, l.move().step)
            assertFalse(l.move().restores)
            l.press(Screens.MV.keySheet, Screens.MV.name, key)
            assertEquals(MoveScreen.Step.DEVICES, l.move().step)
            assertTrue(l.move().devices.all { it.stays }, "a device leaves that nobody chose")
            val main = l.move().devices.first { it.main }.device!!
            l.press(Screens.MV.device, Screens.MV.name, ScreenPress(device = ScreenPress.DeviceChoice(device = main.id)))
            assertEquals(listOf(main), l.move().devices.filter { !it.stays }.map { it.device })
            l.press(Screens.MV.devicesNext, Screens.MV.name)
            assertEquals(MoveScreen.Step.NEW_KEY, l.move().step)
            assertEquals(4, l.move().key?.text?.size)
            l.press(Screens.MV.newKeySaved, Screens.MV.name)
            assertEquals(MoveScreen.Step.DONE, l.move().step)
            assertEquals(EngineHelloResult.Role.ROOT, hello(e).role)
            l.close(Screens.MV.name)
        }
        assertTrue(l.screens.isEmpty())
        assertEquals(emptyList(), logged)
    }

    @Test
    fun aDeviceInNoGroupRestoresIt() = engine("no_group").use { e ->
        val l = logic(e)
        run {
            l.open(move)
            assertTrue(l.move().restores)
            l.press(Screens.MV.keySheet, Screens.MV.name, key)
            l.press(Screens.MV.devicesNext, Screens.MV.name)
            l.press(Screens.MV.newKeySkip, Screens.MV.name)
        }
        assertEquals(MoveScreen.Step.DONE, l.move().step)
        assertTrue(hello(e).in_group)
    }

    /** A group is made, closed for its devices, and left at last. */
    @Test
    fun aGroupIsMadeAndLeft() = engine("no_group").use { e ->
        val l = logic(e)
        fun create() = l.screens[Screens.CR.name]
        run {
            l.open(ScreenOpen(screen = Screens.CR.name))
            assertEquals(Screens.CR.create, create()?.now, "the app asks for the confirmation at once")
            l.press(Screens.CR.create, Screens.CR.name)
            assertEquals(CreateScreen.Step.KEY, create()?.create?.step)
            assertEquals(4, create()?.create?.key?.text?.size)
            l.press(Screens.CR.keySaved, Screens.CR.name)
            assertEquals(CreateScreen.Step.DONE, create()?.create?.step)
            assertTrue(hello(e).in_group)
            l.close(Screens.CR.name)
            tell(l, e)
            l.open(ScreenOpen(screen = Screens.LV.name))
            l.press(Screens.LV.leave, Screens.LV.name)
        }
        assertEquals(LeaveScreen.Step.LEFT, l.screens[Screens.LV.name]?.leave?.step)
        assertFalse(hello(e).in_group)
        assertEquals(emptyList(), logged)
    }

    /** The main device whose key for closing is gone: each refusal of the engine leads to the next question. */
    @Test
    fun theQuestionsOfLeavingFollowTheEngine() = engine("root_key_lost").use { e ->
        val l = logic(e)
        fun leave() = l.screens[Screens.LV.name]?.leave
        run {
            l.open(ScreenOpen(screen = Screens.LV.name))
            assertEquals(LeaveScreen.Step.CLOSE, leave()?.step)
            assertFalse(leave()!!.others.isEmpty())
            l.press(Screens.LV.close, Screens.LV.name)
            assertEquals(LeaveScreen.Step.BEHIND, leave()?.step)
            l.press(Screens.LV.leaveOpen, Screens.LV.name)
        }
        assertEquals(LeaveScreen.Step.LEFT, leave()?.step)
    }

    /** The way to the engine breaks: the screen says so, the log has the cause, and the person goes on once it is back. */
    @Test
    fun theEngineIsOutOfReach() = engine("member").use { e ->
        var broken = false
        val l = ScreenLogic({ logged.add(it) }, ::run) { if (broken) throw IllegalStateException("the way broke") else e.call(it) }
        run {
            l.open(move)
            broken = true
            l.press(Screens.MV.keySheet, Screens.MV.name, key)
            assertEquals("host/unreachable", l.screens[Screens.MV.name]?.problem?.code)
            assertEquals(1, logged.size)
            assertTrue("the way broke" in logged[0], logged[0])
            broken = false
            l.press(Screens.MV.retry, Screens.MV.name)
        }
        assertEquals(MoveScreen.Step.KEY, l.move().step)
        assertNull(l.screens[Screens.MV.name]?.problem)
    }

    /** Why files did not go stands beside them, and each time in the log. */
    @Test
    fun whyFilesDidNotGoIsInTheLog() {
        val l = ScreenLogic({ logged.add(it) }, ::run) { Response(error = cbb.api.v1.Error(code = "clip/disk", message = "full", details = "no room")) }
        l.event(Event(state_changed = cbb.api.v1.AppState(group = cbb.api.v1.GroupSnapshotResult(role = EngineHelloResult.Role.MEMBER))))
        run { l.open(ScreenOpen(screen = Screens.FL.name)) }
        logged.clear()
        val files = cbb.api.v1.ScreenFiles(device = okio.ByteString.of(7), parts = listOf(cbb.api.v1.MediaPart(path = "a.txt", file_ = "/a.txt", size = 1)))
        run { l.press(Screens.FL.send, Screens.FL.name, ScreenPress(files = files)) }
        val going = l.screens[Screens.FL.name]!!.files!!.going.single()
        assertEquals("clip/disk", going.problem?.code)
        assertTrue("clip/disk" in logged.single() && "no room" in logged.single(), logged.single())
        run { l.press(Screens.FL.sendAgain, Screens.FL.name, ScreenPress(going = going.number)) }
        assertEquals(2, logged.size)
    }

    /** Files that come, and how far those on their way are, reach the open screen without a question of the app. */
    @Test
    fun theEventsOfFilesReachTheirScreen() {
        val l = ScreenLogic({ logged.add(it) }, ::run) { if (it.clip_files != null) Response(clip_files = ClipFilesResult()) else Response(done = Done()) }
        l.event(Event(state_changed = cbb.api.v1.AppState(group = cbb.api.v1.GroupSnapshotResult(role = EngineHelloResult.Role.MEMBER))))
        run { l.open(ScreenOpen(screen = Screens.FL.name)) }
        assertEquals(0, l.screens[Screens.FL.name]?.files?.came?.size)
        val id = okio.ByteString.of(7)
        val from = cbb.api.v1.DeviceRef(name = "Mac")
        l.event(Event(clip_files_arrived = cbb.api.v1.Files(id = id, origin = from, parts = listOf(cbb.api.v1.MediaPart(path = "a.txt", size = 5)))))
        l.event(Event(clip_files_moving = cbb.api.v1.ClipFilesMoving(moving = listOf(cbb.api.v1.FilesMoving(device = from, incoming = true, done = 1, total = 9)))))
        val files = l.screens[Screens.FL.name]!!.files!!
        assertEquals(id, files.came.first().id)
        assertEquals(9, files.coming.first().total)
    }

    /** A defect of the logic closes the screens: the app hears of it, the log has the cause, and the screen opens again. */
    @Test
    fun aDefectClosesTheScreens() = engine("member").use { e ->
        val library = ScreenLogic.library()
        var defect: Error? = null
        val l = ScreenLogic({ logged.add(it) }, ::run, { input -> defect?.let { ScreenOutput(bug = it) } ?: library(input) }) { e.call(it) }
        tell(l, e)
        val changes = mutableListOf<String>()
        val broke = mutableListOf<String>()
        run {
            l.open(move)
            l.changed = { changes.add(it) }
            l.broke = { broke.add(it.code) }
            defect = Error(code = "screens/panic", message = "closed", details = "the line of the defect")
            l.press(Screens.MV.keySheet, Screens.MV.name, key)
        }
        assertTrue(l.screens.isEmpty())
        assertEquals(listOf(Screens.MV.name), changes)
        assertEquals(listOf("screens/panic"), broke)
        assertEquals(1, logged.size)
        assertTrue("screens/panic" in logged[0] && "the line of the defect" in logged[0], logged[0])
        defect = null
        run { l.open(move) }
        assertEquals(MoveScreen.Step.KEY, l.move().step)
    }

    /** Bytes that do not read are a defect too. */
    @Test
    fun theBytesOfTheLibraryRead() {
        val out = ScreenLogic.library()(cbb.api.v1.ScreenInput(open_ = move))
        assertNull(out.bug)
        assertEquals(Screens.MV.name, out.screens.single().name)
    }
}
