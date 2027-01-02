// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.EngineConfig
import cbb.api.v1.Event
import cbb.api.v1.Request
import cbb.api.v1.Response
import com.sun.jna.Callback
import com.sun.jna.IntegerType
import com.sun.jna.Library
import com.sun.jna.Memory
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure
import com.sun.jna.ptr.PointerByReference
import java.io.Closeable
import java.util.concurrent.atomic.AtomicLong

/**
 * The app API's engine inside the app (docs/api.md, "The engine inside the
 * app"): encoded Requests in, encoded Responses out, through
 * cbb_engine_open, cbb_engine_call and cbb_engine_close of ffi/. Every
 * screen talks to the group through it; [call] blocks while the engine
 * waits for the network or a person, so the app calls it off its main thread.
 */
class Engine private constructor(private val handle: Pointer, @Suppress("unused") private val keep: HostStruct) : Closeable {
    /** What the platform does for the engine; each method may be called on any of its threads. */
    interface Host {
        /** Gets each event of the engine. */
        fun event(event: Event)

        /** Gets each line the engine logs. */
        fun log(line: String)

        /**
         * Carries bytes to a YubiKey (`recovery.card`):
         * one APDU and its answer over NFC; on USB-C's CCID interface the
         * bytes to write (answering nothing) or, with none, one read of at
         * most [cap] bytes. Null without a card.
         */
        fun transmit(apdu: ByteArray, cap: Int): ByteArray? = null
    }

    /** A host that can keep the keys of the group owner, so that its device can make a group. */
    interface OwnerHost : Host {
        /**
         * Seals [bytes] with the key of the system's hardware that serves only
         * after the person, or with [open] opens what it sealed. Throws
         * [OwnerKeyDeclined] when the person did not confirm and
         * [OwnerKeyLost] when the system does not have the key any more.
         */
        fun ownerKey(open: Boolean, bytes: ByteArray): ByteArray
    }

    /** What a signature of the owner key is for. */
    enum class ChipPurpose {
        /** A group is made here, or moves here: the person is asked anew. */
        CREATE,
        MOVE,

        /** The group changes: a confirmation of the last 30 seconds may do. */
        CHANGE,
    }

    /** A new owner key in the chip: what the chip knows it by, and its public key. */
    class ChipKey(val reference: ByteArray, val publicKey: ByteArray)

    /** Why the chip gave no key or no signature; the message is the cause, as the system said it. */
    class ChipError(val outcome: Outcome, why: String?, cause: Throwable? = null) : Exception(why, cause) {
        /** [code] as cbb_core.h has it. */
        enum class Outcome(val code: Int) {
            /** The person did not confirm. */
            DECLINED(1),

            /** The chip does not have the key any more. */
            LOST(2),

            /** This device makes no such keys and never will. */
            UNSUPPORTED(3),

            /** It did not work this time. */
            FAILED(-1),
        }
    }

    /**
     * A host whose device may have a chip that makes the owner key of a group
     * and never lets it out (docs/bus-owner.md, "An owner key born in the
     * chip"). A device without one throws [ChipError] with UNSUPPORTED.
     */
    interface ChipHost : OwnerHost {
        /** Makes a key without asking the person. */
        fun chipMake(): ChipKey

        /**
         * Signs [bytes] with the key of [reference] once the person confirmed
         * it. Returns at once and calls [answer] later, once, on any thread.
         */
        fun chipSign(bytes: ByteArray, reference: ByteArray, purpose: ChipPurpose, answer: (Result<ByteArray>) -> Unit)

        /** Takes the question from the screen. */
        fun chipCancel()

        /** Erases every owner key in the chip but these; never while [chipMake] runs. */
        fun chipKeepOnly(references: List<ByteArray>)
    }

    class OwnerKeyDeclined(cause: Throwable? = null) : Exception("the person did not confirm", cause)

    class OwnerKeyLost(cause: Throwable? = null) : Exception("the system has no such key", cause)

    /** An error answer: [error] carries its code, kind, message and details (docs/api.md, "Errors and logs"). */
    class Failure(val error: cbb.api.v1.Error) : Exception(error.message) {
        val code: String get() = error.code

        override fun toString(): String =
            if (error.details.isEmpty()) "engine: ${error.code}: ${error.message}" else "engine: ${error.code}: ${error.message}: ${error.details}"
    }

    /** C's size_t: 64 bits on arm64-v8a, x86_64 and the JVM tests, 32 on armeabi-v7a. */
    class SizeT(value: Long = 0) : IntegerType(Native.SIZE_T_SIZE, value, true) {
        override fun toByte(): Byte = toLong().toByte()

        override fun toShort(): Short = toLong().toShort()
    }

    /** The engine's answer is not the one asked for. */
    class Mismatch(what: String) : Exception("the engine's answer to $what does not match the request")

    private val ids = AtomicLong()

    /** Sends [request] (its operation set) and returns the answer; an error answer throws [Failure]. */
    fun call(request: Request): Response {
        val r = request.copy(api = API, id = ids.incrementAndGet())
        val bytes = Request.ADAPTER.encode(r)
        val len = Memory(Native.SIZE_T_SIZE.toLong())
        val answer = lib.cbb_engine_call(handle, bytes, SizeT(bytes.size.toLong()), len)
        val response = take(answer, len)
        response.error?.let { throw Failure(it) }
        return response
    }

    /** Stops the engine: its threads end and it sends no more events. */
    override fun close() {
        lib.cbb_engine_close(handle)
    }

    @Suppress("FunctionName")
    private interface Lib : Library {
        fun cbb_engine_open(config: ByteArray, len: SizeT, host: HostStruct, answer: PointerByReference, answerLen: Pointer): Pointer?

        fun cbb_engine_call(e: Pointer, request: ByteArray, len: SizeT, answerLen: Pointer): Pointer?

        fun cbb_engine_close(e: Pointer)

        fun cbb_free(answer: Pointer?, len: SizeT)

        fun cbb_chip_signed(request: Long, outcome: Int, bytes: ByteArray, len: SizeT)
    }

    fun interface BytesFn : Callback {
        fun invoke(ctx: Pointer?, bytes: Pointer?, len: SizeT)
    }

    fun interface TransmitFn : Callback {
        fun invoke(ctx: Pointer?, apdu: Pointer, len: SizeT, out: Pointer, cap: SizeT, outLen: Pointer): Int
    }

    fun interface OwnerKeyFn : Callback {
        fun invoke(ctx: Pointer?, open: Int, bytes: Pointer, len: SizeT, out: Pointer, outLen: Pointer): Int
    }

    fun interface ChipMakeFn : Callback {
        fun invoke(ctx: Pointer?, out: Pointer, outLen: Pointer, publicKey: Pointer): Int
    }

    fun interface ChipSignFn : Callback {
        fun invoke(ctx: Pointer?, request: Long, purpose: Int, reference: Pointer, referenceLen: SizeT, bytes: Pointer, len: SizeT)
    }

    fun interface ChipCancelFn : Callback {
        fun invoke(ctx: Pointer?)
    }

    fun interface ChipKeepOnlyFn : Callback {
        fun invoke(ctx: Pointer?, references: Pointer?, lens: Pointer?, count: SizeT)
    }

    /** cbb_host, as ffi/include/cbb_core.h declares it. */
    @Structure.FieldOrder("ctx", "event", "log", "transmit", "owner", "chipMake", "chipSign", "chipCancel", "chipKeepOnly")
    class HostStruct : Structure() {
        @JvmField var ctx: Pointer? = null

        @JvmField var event: BytesFn? = null

        @JvmField var log: BytesFn? = null

        @JvmField var transmit: TransmitFn? = null

        @JvmField var owner: OwnerKeyFn? = null

        @JvmField var chipMake: ChipMakeFn? = null

        @JvmField var chipSign: ChipSignFn? = null

        @JvmField var chipCancel: ChipCancelFn? = null

        @JvmField var chipKeepOnly: ChipKeepOnlyFn? = null
    }

    companion object {
        /** The API version the app speaks (api/src/lib.rs). */
        const val API = 1

        /**
         * What the phone app provides itself (EngineConfig.host). Without
         * media.receive the engine tells the group that this device takes no
         * files, and no device offers to send any.
         */
        val PHONE = listOf("recovery.card", "push", "attest", "media.receive")

        private val lib: Lib by lazy { Native.load("cbb_ffi", Lib::class.java) }

        // The callbacks stay reachable for the process: the engine may call
        // them briefly after close (cbb_core.h).
        private val hosts = java.util.Collections.synchronizedSet(HashSet<Any>())

        /**
         * An engine of no group, opened on a folder of its own ([dir]), for
         * the operations that need none (docs/api.md, "The engine without a
         * key"): bug reports and release
         * files. Code that runs without the app's group, such as the push
         * receiver, opens it.
         */
        fun tools(dir: String, log: (String) -> Unit = {}): Engine =
            open(
                EngineConfig(dir = dir),
                object : Host {
                    override fun event(event: Event) {}

                    override fun log(line: String) = log(line)
                },
            )

        /** Starts the engine [config] asks for; a refusal throws [Failure]. */
        fun open(config: EngineConfig, host: Host): Engine {
            val s = HostStruct()
            s.event = BytesFn { _, bytes, len ->
                val b = bytes?.getByteArray(0, len.toInt()) ?: return@BytesFn
                val e = try {
                    Event.ADAPTER.decode(b)
                } catch (x: Exception) {
                    host.log("engine: an event that does not read: $x")
                    return@BytesFn
                }
                host.event(e)
            }
            s.log = BytesFn { _, bytes, len ->
                bytes?.getByteArray(0, len.toInt())?.let { host.log(String(it, Charsets.UTF_8)) }
            }
            s.transmit = TransmitFn { _, apdu, len, out, cap, outLen ->
                val answer = try {
                    val data = if (len.toLong() > 0) apdu.getByteArray(0, len.toInt()) else ByteArray(0)
                    host.transmit(data, cap.toLong().coerceAtMost(Int.MAX_VALUE.toLong()).toInt())
                } catch (e: Exception) {
                    host.log("engine: the card did not answer: $e")
                    null
                }
                if (answer == null || answer.size > cap.toLong()) return@TransmitFn -1
                if (answer.isNotEmpty()) out.write(0, answer, 0, answer.size)
                putSize(outLen, answer.size.toLong())
                0
            }
            if (host is OwnerHost) s.owner = ownerKeyFn(host)
            if (host is ChipHost) {
                s.chipMake = chipMakeFn(host)
                s.chipSign = chipSignFn(host) { request, outcome, bytes -> lib.cbb_chip_signed(request, outcome, bytes, SizeT(bytes.size.toLong())) }
                s.chipCancel = ChipCancelFn { host.chipCancel() }
                s.chipKeepOnly = chipKeepOnlyFn(host)
            }
            s.write()
            hosts.add(s)
            hosts.add(host)
            val bytes = EngineConfig.ADAPTER.encode(config)
            val answer = PointerByReference()
            val len = Memory(Native.SIZE_T_SIZE.toLong())
            val handle = lib.cbb_engine_open(bytes, SizeT(bytes.size.toLong()), s, answer, len)
            val response = take(answer.value, len)
            response.error?.let {
                hosts.remove(s)
                throw Failure(it)
            }
            if (handle == null) {
                hosts.remove(s)
                throw Failure(cbb.api.v1.Error(code = "engine/unavailable", kind = cbb.api.v1.Error.Kind.BUG, message = "The engine did not start."))
            }
            return Engine(handle, s)
        }

        /** The room the core gives the answer of cbb_host.owner, in bytes. */
        private const val OWNER_ROOM = 512

        private fun ownerKeyFn(host: OwnerHost) = OwnerKeyFn { _, open, bytes, len, out, outLen ->
            try {
                val answer = host.ownerKey(open == 1, bytes.getByteArray(0, len.toInt()))
                if (answer.size > OWNER_ROOM) return@OwnerKeyFn -1
                out.write(0, answer, 0, answer.size)
                putSize(outLen, answer.size.toLong())
                answer.fill(0)
                0
            } catch (e: Exception) {
                host.log("engine: the key of the group owner did not serve: ${e.cause ?: e}")
                when (e) {
                    is OwnerKeyDeclined -> 1
                    is OwnerKeyLost -> 2
                    else -> -1
                }
            }
        }

        /** The room the core gives a chip's reference, or the cause of its failure, in bytes. */
        private const val CHIP_ROOM = 16384

        /** The public key of ML-DSA-87, in bytes. */
        private const val CHIP_PUBLIC = 2592

        /** The outcome of a failure for the core, and its cause as text. */
        private fun chipOutcome(e: Throwable): Pair<Int, ByteArray> {
            val outcome = (e as? ChipError)?.outcome ?: ChipError.Outcome.FAILED
            val why = if (e is ChipError) e.message.orEmpty() else e.toString()
            return outcome.code to why.toByteArray().let { it.copyOf(minOf(it.size, CHIP_ROOM)) }
        }

        internal fun chipMakeFn(host: ChipHost) = ChipMakeFn { _, out, outLen, publicKey ->
            val (outcome, bytes) = try {
                val key = host.chipMake()
                if (key.reference.size > CHIP_ROOM || key.publicKey.size != CHIP_PUBLIC) {
                    val m = "a reference of ${key.reference.size} bytes and a public key of ${key.publicKey.size}"
                    throw ChipError(ChipError.Outcome.UNSUPPORTED, m)
                }
                publicKey.write(0, key.publicKey, 0, CHIP_PUBLIC)
                0 to key.reference
            } catch (e: Exception) {
                chipOutcome(e)
            }
            out.write(0, bytes, 0, bytes.size)
            putSize(outLen, bytes.size.toLong())
            outcome
        }

        internal fun chipSignFn(host: ChipHost, signed: (Long, Int, ByteArray) -> Unit) = ChipSignFn { _, request, purpose, reference, referenceLen, bytes, len ->
            val answer = { result: Result<ByteArray> ->
                val (outcome, said) = result.fold({ 0 to it }, ::chipOutcome)
                signed(request, outcome, said)
            }
            try {
                val content = bytes.getByteArray(0, len.toInt())
                host.chipSign(content, reference.getByteArray(0, referenceLen.toInt()), ChipPurpose.entries[purpose], answer)
            } catch (e: Exception) {
                answer(Result.failure(e))
            }
        }

        internal fun chipKeepOnlyFn(host: ChipHost) = ChipKeepOnlyFn { _, references, lens, count ->
            try {
                val n = count.toInt()
                val all = if (n == 0 || references == null || lens == null) emptyArray() else references.getPointerArray(0, n)
                host.chipKeepOnly(all.mapIndexed { i, p -> p.getByteArray(0, size(lens!!.share(i.toLong() * Native.SIZE_T_SIZE)).toInt()) })
            } catch (e: Exception) {
                host.log("engine: the owner keys that nobody needs stay in the chip: $e")
            }
        }

        private fun putSize(p: Pointer, v: Long) {
            if (Native.SIZE_T_SIZE == 8) p.setLong(0, v) else p.setInt(0, v.toInt())
        }

        private fun size(p: Pointer): Long = if (Native.SIZE_T_SIZE == 8) p.getLong(0) else p.getInt(0).toLong()

        private fun take(answer: Pointer?, len: Pointer): Response {
            val n = size(len)
            if (answer == null || n <= 0) {
                return Response(error = cbb.api.v1.Error(code = "engine/bug", kind = cbb.api.v1.Error.Kind.BUG, message = "The engine gave no answer."))
            }
            try {
                return Response.ADAPTER.decode(answer.getByteArray(0, n.toInt()))
            } finally {
                lib.cbb_free(answer, SizeT(n))
            }
        }
    }
}
