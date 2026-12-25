// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import cbb.api.v1.DeviceKind
import cbb.api.v1.DeviceRef
import cbb.api.v1.Error
import cbb.api.v1.KeyLevel
import cbb.api.v1.ProcessOpenResult
import cbb.api.v1.ProcessState
import cbb.api.v1.Request
import cbb.api.v1.Response
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test
import tools.cbb.kit.Engine

/** The process of a device that joins, as the app follows it. */
class JoiningTest {
    /** An engine of one process, which [says] moves on; it refuses with the codes in [refuses]. */
    private class Stand {
        var state = ProcessState()
        var number = 0
        val asked = mutableListOf<String>()
        val refuses = mutableListOf<String>()

        fun says(s: ProcessState) {
            state = s.copy(version = state.version + 1)
        }

        suspend fun answer(r: Request): Response {
            r.process_open?.let { o ->
                val what = o.add_device?.let { "add ${it.joiner}${it.digits}" } ?: "join ${o.join?.qr.orEmpty()}"
                asked += "$what for ${o.replaces}"
                refuses.removeFirstOrNull()?.let { throw Joining.failure(it, "no") }
                number++
                state = ProcessState()
                says(ProcessState(show_code = ProcessState.ShowCode(qr = "cbb://joiner?$number", digits = "12345678")))
                return Response(process_open = ProcessOpenResult(process = "p$number", state = state))
            }
            r.process_next?.let {
                if (it.version == state.version) delay(1)
                return Response(process_state = state)
            }
            r.process_answer?.let {
                asked += "${it.process} ${if (it.digits == true) "digits" else if (it.confirm == true) "yes" else "no"} ${it.version}"
                refuses.removeFirstOrNull()?.let { code -> throw Joining.failure(code, "no") }
            }
            r.process_close?.let { asked += "close ${it.process}" }
            return Response()
        }
    }

    private suspend fun until(what: String, f: () -> Boolean) = withTimeout(5_000) {
        while (!f()) delay(1)
        what
    }

    private fun asks(name: String) = ProcessState(confirm = ProcessState.Confirm(name = name, key = KeyLevel.KEY_FILES, kind = DeviceKind.PHONE))

    /** The question about the device, with what it says of itself. */
    private fun question(name: String) = Joining.Step.Asks(name, KeyLevel.KEY_FILES, DeviceKind.PHONE)

    private fun code(e: Exception?) = (e as? Engine.Failure)?.code

    private fun follows(test: suspend CoroutineScope.(Stand, JoiningRun) -> Unit) = runBlocking {
        val engine = Stand()
        test(engine, JoiningRun(engine::answer) {})
    }

    @Test
    fun aDeviceIsAdded() = follows { engine, run ->
        val ends = async { run.run(Joining.add()) }
        until("the code") { run.at.step == Joining.Step.Shows }
        run.go(Joining.add(" 8765 4321 "))
        until("the next process") { run.at.qr == "cbb://joiner?2" }

        engine.says(asks("Pixel"))
        until("the question") { run.at.step == question("Pixel") }
        // The person does not confirm it to the system, then does.
        engine.refuses += "owner/declined"
        run.answer(true)
        until("why") { code(run.at.why) == "owner/declined" }
        assertEquals(question("Pixel"), run.at.step)
        run.answer(true)
        until("the yes") { engine.asked.size == 4 }
        assertEquals(Joining.Step.Adds("Pixel"), run.at.step)
        assertNull(run.at.why)
        engine.says(ProcessState(done = ProcessState.Done(device = DeviceRef(name = "Pixel"))))
        assertEquals("Pixel", ends.await())
        assertEquals(listOf("add  for ", "add 8765 4321 for p1", "p2 yes 2", "p2 yes 2", "close p2"), engine.asked)
    }

    /** A yes to a question that is over goes to nobody. */
    @Test
    fun aLateYes() = follows { engine, run ->
        val ends = async { run.run(Joining.add()) }
        until("the code") { run.at.step == Joining.Step.Shows }
        engine.says(asks("Pixel"))
        until("the question") { run.at.step == question("Pixel") }
        engine.says(asks("Tablet"))
        until("the next question") { run.at.step == question("Tablet") }
        ends.cancel()
        ends.join()
        assertEquals(listOf("add  for ", "p1 no 3", "close p1"), engine.asked)
    }

    /**
     * The digits of a new device are of no use until the person wants others;
     * what failed is told, and another try begins again.
     */
    @Test
    fun digitsAndAnotherTry() = follows { engine, run ->
        val ends = async { run.run(Joining.join()) }
        until("the digits") { Joining.shown(run.at.digits) == "1234 5678" }
        engine.says(ProcessState(show_code = ProcessState.ShowCode(digits_error = Error(code = "join/digits_wrong"))))
        until("why") { code(run.at.why) == "join/digits_wrong" }
        run.newDigits()
        until("other digits") { engine.asked.last() == "p1 digits 2" }

        engine.says(ProcessState(failed = ProcessState.Failed(error = Error(code = "join/lost"))))
        until("the end") { run.at.step == Joining.Step.Over }
        engine.refuses += listOf("process/unknown", "join/no_network")
        run.go(Joining.join())
        until("the refusal") { code(run.at.why) == "join/no_network" }
        run.go(Joining.join("cbb://pair?x"))
        until("another process") { run.at.step == Joining.Step.Shows }
        ends.cancel()
        ends.join()
        assertEquals(listOf("join  for ", "p1 digits 2", "join  for p1", "join  for ", "join cbb://pair?x for ", "close p2"), engine.asked)
    }

    /** A code that is of no use to the camera is told by the engine's error. */
    @Test
    fun whatIsScanned() {
        assertEquals(Joining.add("cbb://joiner?a"), Joining.scanned(" cbb://joiner?a\n", adds = true))
        assertEquals(Joining.join("CBB://pair?a"), Joining.scanned("CBB://pair?a", adds = false))
        for ((text, adds, code) in listOf(
            Triple("cbb://pair?a", true, "join/group_code"), Triple("cbb://joiner?a", false, "join/own_code"),
            Triple("https://cbb.tools", true, "join/not_code"), Triple("12345678", false, "join/not_code"),
        )) {
            assertEquals(text, code, assertThrows(Engine.Failure::class.java) { Joining.scanned(text, adds) }.code)
        }
    }
}
