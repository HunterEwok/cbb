// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.Error
import cbb.api.v1.Event
import cbb.api.v1.Request
import cbb.api.v1.Response
import cbb.api.v1.Screen
import cbb.api.v1.ScreenClose
import cbb.api.v1.ScreenInput
import cbb.api.v1.ScreenOpen
import cbb.api.v1.ScreenOutput
import cbb.api.v1.ScreenPress
import com.sun.jna.Library
import com.sun.jna.Memory
import com.sun.jna.Native
import com.sun.jna.Pointer

/**
 * The shared logic of the screens (docs/screens.md) for an Android app: it
 * gets what the person presses and what the engine says, sends the engine what
 * follows, and has the screens as they stand. Every function is called on one
 * thread, the app's main one. [log] gets every problem that a screen shows, and
 * every defect, with its cause. [launch] starts work that nobody waits for.
 * [send] is the way to the engine: it takes a request with its operation set.
 * [take] is another function than the library's only in the tests.
 */
class ScreenLogic(
    private val log: (String) -> Unit,
    private val launch: (suspend () -> Unit) -> Unit,
    private val take: (ScreenInput) -> ScreenOutput = library(),
    private val send: suspend (Request) -> Response,
) {
    /** The open screens, by their names. */
    var screens: Map<String, Screen> = emptyMap()
        private set

    /** Runs after a screen changed, with its name. */
    var changed: (String) -> Unit = {}

    /**
     * Runs after a defect of the logic, which closed every screen: the app
     * says so (docs/screens.md, "A defect of the logic").
     */
    var broke: (Engine.Failure) -> Unit = {}

    suspend fun open(open: ScreenOpen) {
        screens = screens - open.screen
        gives(ScreenInput(open_ = open))
    }

    /**
     * Hands the press of a button on, and returns once the engine answered all
     * that followed from it: what a confirmation opened is needed until then.
     * [with] has what the person gave with it; the rest of it is set here.
     */
    suspend fun press(button: String, on: String, with: ScreenPress = ScreenPress()) {
        val shown = screens[on] ?: return
        gives(ScreenInput(press = with.copy(screen = on, version = shown.version, button = button)))
    }

    /** The person left the screen. */
    suspend fun close(screen: String) {
        screens = screens - screen
        gives(ScreenInput(close = ScreenClose(screen = screen)))
    }

    /** An event of the engine, in the order they came. */
    fun event(event: Event) {
        if (event.process == null && event.state_changed == null && event.clip_files_arrived == null && event.clip_files_moving == null) return
        later(ScreenInput(event = event))
    }

    /** The engine stopped, and runs again. What the app knows of its state goes in before the second. */
    fun engineGone() = later(ScreenInput(engine_gone = ScreenInput.EngineGone()))

    fun engineBack() = later(ScreenInput(engine_back = ScreenInput.EngineBack()))

    /** Takes the input at once, and sends what follows in its own time. */
    private fun later(input: ScreenInput) {
        val requests = given(input)
        if (requests.isNotEmpty()) launch { ask(requests) }
    }

    private suspend fun gives(input: ScreenInput) = ask(given(input))

    private suspend fun ask(requests: List<Request>) {
        for (request in requests) {
            val answer = try {
                send(request)
            } catch (e: Engine.Failure) {
                Response(error = e.error)
            } catch (e: kotlin.coroutines.cancellation.CancellationException) {
                throw e
            } catch (e: Exception) {
                // The way to the engine, not the engine.
                Response(error = Error(code = "host/unreachable", kind = Error.Kind.FAILED, message = "CBB did not answer. Try again.", details = e.toString()))
            }
            gives(ScreenInput(answer = answer.copy(id = request.id)))
        }
    }

    private fun given(input: ScreenInput): List<Request> {
        val output = take(input)
        output.bug?.let { bug ->
            val why = Engine.Failure(bug)
            log("the screens: $why")
            val open = screens.keys
            screens = emptyMap()
            open.forEach { changed(it) }
            broke(why)
        }
        for (screen in output.screens) {
            (problems(screen) - problems(screens[screen.name]).toSet()).forEach { log("${screen.name}: ${Engine.Failure(it.second)}") }
            screens = screens + (screen.name to screen)
            changed(screen.name)
        }
        return output.requests
    }

    /** What the screen shows as not done: of its last step, and of each lot of files that did not go. */
    private fun problems(screen: Screen?): List<Pair<Number, Error>> =
        listOfNotNull(screen?.problem?.let { 0 to it }) + screen?.files?.going.orEmpty().mapNotNull { g -> g.problem?.let { g.number to it } }

    /** screens/include/cbb_screens.h, which the core's library has. */
    private interface Lib : Library {
        fun cbb_screens_new(): Pointer

        fun cbb_screens_take(screens: Pointer, input: ByteArray, len: Engine.SizeT, outputLen: Pointer): Pointer?

        fun cbb_screens_done(output: Pointer?, len: Engine.SizeT)
    }

    companion object {
        private val lib: Lib by lazy { Native.load("cbb_ffi", Lib::class.java) }

        /**
         * The library's function, with no screen open. The app has one for as
         * long as it runs; the library loads with its first use.
         */
        fun library(): (ScreenInput) -> ScreenOutput {
            val handle by lazy { lib.cbb_screens_new() }
            return { taken(handle, it) }
        }

        /** The bytes may have a key, so none stay. */
        private fun taken(handle: Pointer, input: ScreenInput): ScreenOutput {
            val bytes = ScreenInput.ADAPTER.encode(input)
            val len = Memory(Native.SIZE_T_SIZE.toLong())
            val output = lib.cbb_screens_take(handle, bytes, Engine.SizeT(bytes.size.toLong()), len)
            bytes.fill(0)
            val n = if (Native.SIZE_T_SIZE == 8) len.getLong(0) else len.getInt(0).toLong()
            return try {
                val out = output?.getByteArray(0, n.toInt()) ?: ByteArray(0)
                ScreenOutput.ADAPTER.decode(out).also { out.fill(0) }
            } catch (e: Exception) {
                ScreenOutput(bug = Error(code = "screens/bytes", kind = Error.Kind.BUG, message = "The screens' bytes do not read.", details = e.toString()))
            } finally {
                lib.cbb_screens_done(output, Engine.SizeT(n))
            }
        }
    }
}

/** The button, where the screen has it. */
fun Screen.button(name: String): Screen.Button? = buttons.firstOrNull { it.name == name }

fun Screen.has(name: String): Boolean = button(name) != null

fun Screen.can(name: String): Boolean = button(name)?.can == true
