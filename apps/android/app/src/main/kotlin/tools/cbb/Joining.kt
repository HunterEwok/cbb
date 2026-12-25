// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import cbb.api.v1.KeyLevel
import cbb.api.v1.ProcessAnswer
import cbb.api.v1.ProcessClose
import cbb.api.v1.ProcessNext
import cbb.api.v1.ProcessOpen
import cbb.api.v1.ProcessState
import cbb.api.v1.Request
import cbb.api.v1.Response
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import tools.cbb.kit.Engine

/**
 * How far a device that joins is, as the screens that add a device and join a
 * group show it (docs/scenario.md, AD and JN): [qr] is the text of the QR code
 * and [digits] a new device's eight digits, [ends] when they are over, in Unix
 * milliseconds, and [why] says why the digits are of no use, or what failed.
 */
internal data class Joining(val step: Step = Step.Begins, val qr: String = "", val digits: String = "", val ends: Long = 0, val why: Exception? = null) {
    sealed interface Step {
        /** The process opens. */
        data object Begins : Step

        /** This phone shows its code, and a new one its digits too. */
        data object Shows : Step

        /** It looks for the other device. */
        data object Looks : Step

        /** The person decides about the device of this name, which says of itself where its [key] is and what [kind] of device it is. */
        data class Asks(
            val name: String,
            val key: KeyLevel = KeyLevel.KEY_LEVEL_UNSPECIFIED,
            val kind: cbb.api.v1.DeviceKind = cbb.api.v1.DeviceKind.DEVICE_KIND_UNSPECIFIED,
        ) : Step

        /** The device of this name gets all it needs. */
        data class Adds(val name: String) : Step

        /** The person at the main device decides. */
        data object Waits : Step

        /** The code was no good: the person gives another one. */
        data object Failed : Step

        /** It ended without a device; the person may try again. */
        data object Over : Step

        /** The device of this name is in the group. */
        data class Done(val name: String) : Step
    }

    companion object {
        /** Where s is; null for one that is nothing new, or not of a joining. */
        fun of(s: ProcessState): Joining? {
            s.starting?.let { return Joining(Step.Looks) }
            s.connecting?.let { return Joining(if (it.name.isEmpty()) Step.Looks else Step.Adds(it.name)) }
            s.show_code?.let { return Joining(Step.Shows, it.qr, it.digits, it.expires_ms, it.digits_error?.let(Engine::Failure)) }
            s.confirm?.let { return Joining(Step.Asks(it.name, it.key, it.kind)) }
            s.sent_to_root?.let { return Joining(Step.Waits) }
            s.failed?.let { return Joining(if (it.retry) Step.Failed else Step.Over, why = Engine.Failure(it.error ?: cbb.api.v1.Error())) }
            s.done?.let { return Joining(Step.Done(it.device?.name.orEmpty())) }
            s.closed?.let { return Joining(Step.Over, why = failure("process/closed", "another program took its place")) }
            return null
        }

        fun failure(code: String, message: String) =
            Engine.Failure(cbb.api.v1.Error(code = code, kind = cbb.api.v1.Error.Kind.FAILED, message = message))

        /** The digits in two groups of four, as they show. */
        fun shown(digits: String): String = if (digits.length == 8) digits.chunked(4).joinToString(" ") else digits

        /**
         * What the scanned text begins on the main device (adds) or on a new
         * one; the error of the engine for a code that is of no use there.
         */
        fun scanned(text: String, adds: Boolean): ProcessOpen {
            val t = text.trim()
            val joiner = t.startsWith("cbb://joiner?", ignoreCase = true)
            val main = t.startsWith("cbb://pair?", ignoreCase = true)
            return when {
                joiner && adds -> add(t)
                main && !adds -> join(t)
                joiner -> throw failure("join/own_code", "this is the code of a new device")
                main -> throw failure("join/group_code", "this is the code of a group")
                else -> throw failure("join/not_code", "this is not a code of CBB")
            }
        }

        /** What joins by the code text, or by this phone's own when it is empty. */
        fun join(text: String = ""): ProcessOpen {
            val t = text.trim()
            return ProcessOpen(join = if (t.isEmpty()) ProcessOpen.Join(own_code = ProcessOpen.Join.OwnCode()) else ProcessOpen.Join(qr = t))
        }

        /** What adds the device of the code or the digits text, or shows a code of this phone when it is empty. */
        fun add(text: String = ""): ProcessOpen {
            val t = text.trim()
            return ProcessOpen(add_device = if ("://" in t) ProcessOpen.AddDevice(joiner = t) else ProcessOpen.AddDevice(digits = t))
        }
    }
}

/**
 * Follows a process that joins a device from its beginning to its end, and
 * carries the person's part to it. The screen runs it, and leaves it by
 * cancelling its coroutine: a device that waits for the person's yes hears no.
 */
internal class JoiningRun(private val ask: suspend (Request) -> Response, private val changed: (Joining) -> Unit) {
    @Volatile var at = Joining()
        private set(j) {
            field = j
            changed(j)
        }

    /** The process now, and the version of the state that [at] shows. */
    private var process = ""
    @Volatile private var version = 0L

    /** What the person did since the last answer. */
    @Volatile private var act: Act? = null

    private sealed interface Act {
        data class Answers(val yes: Boolean, val version: Long) : Act
        data object Digits : Act
        data class Goes(val kind: ProcessOpen) : Act
    }

    /** The person decided about the device that [at] names. */
    fun answer(yes: Boolean) {
        act = Act.Answers(yes, version)
    }

    /** The person wants other digits. */
    fun newDigits() {
        act = Act.Digits
    }

    /** The person gave another code, or tries again: kind takes the place of the process there is. */
    fun go(kind: ProcessOpen) {
        act = Act.Goes(kind)
    }

    /** Opens kind and follows it until the device is in the group; its name. */
    suspend fun run(kind: ProcessOpen): String {
        try {
            tries { open(kind) }
            while (true) {
                currentCoroutineContext().ensureActive()
                (at.step as? Joining.Step.Done)?.let { return it.name }
                val a = act
                act = null
                when {
                    a != null -> tries { does(a) }
                    // It has no news; the person may try again.
                    at.step == Joining.Step.Over -> delay(100)
                    else -> tries { next() }
                }
            }
        } finally {
            withContext(NonCancellable) { leave() }
        }
    }

    private suspend fun leave() {
        if (process.isEmpty()) return
        try {
            if (at.step is Joining.Step.Asks) says(ProcessAnswer(confirm = false))
            ask(Request(process_close = ProcessClose(process = process)))
        } catch (_: Exception) {
            // One that ended is gone already.
        }
    }

    private suspend fun tries(work: suspend () -> Unit) {
        try {
            work()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            at = Joining(Joining.Step.Over, why = e)
        }
    }

    private suspend fun does(a: Act) {
        when (a) {
            is Act.Goes -> open(a.kind)
            Act.Digits -> says(ProcessAnswer(digits = true))
            is Act.Answers -> {
                // It is to the question the person saw.
                val asked = at.step as? Joining.Step.Asks
                if (a.version != version || asked == null) return
                if (a.yes) at = Joining(Joining.Step.Adds(asked.name))
                try {
                    says(ProcessAnswer(confirm = a.yes))
                } catch (e: CancellationException) {
                    at = Joining(asked)
                    throw e
                } catch (e: Exception) {
                    // The person did not confirm it to the system: the
                    // question stays, and they may answer again.
                    if (!a.yes) throw e
                    at = Joining(asked, why = e)
                }
            }
        }
    }

    private suspend fun says(a: ProcessAnswer) {
        ask(Request(process_answer = a.copy(process = process, version = version)))
    }

    private suspend fun open(kind: ProcessOpen) {
        val r = try {
            ask(Request(process_open = kind.copy(replaces = process)))
        } catch (e: Engine.Failure) {
            if (e.code != "process/unknown" || process.isEmpty()) throw e
            // The one before is gone already.
            process = ""
            ask(Request(process_open = kind))
        }.process_open
        process = r?.process.orEmpty()
        version = 0
        shows(r?.state)
    }

    private suspend fun next() {
        shows(ask(Request(process_next = ProcessNext(process = process, version = version, timeout_ms = 500))).process_state)
    }

    private fun shows(s: ProcessState?) {
        s ?: throw Joining.failure("engine/bug", "the engine's answer does not match the request")
        if (s.version <= version) return
        val j = Joining.of(s) ?: return
        version = s.version
        at = j
    }
}
