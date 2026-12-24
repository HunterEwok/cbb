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
        /** Signs the SHA-256 [digest] with the key whose public point is [key]: the DER signature. */
        fun sign(key: ByteArray, digest: ByteArray): ByteArray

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
    }

    fun interface SignFn : Callback {
        fun invoke(ctx: Pointer?, key: Pointer, keyLen: SizeT, digest: Pointer, sig: Pointer, sigLen: Pointer): Int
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

    /** cbb_host, as ffi/include/cbb_core.h declares it. */
    @Structure.FieldOrder("ctx", "sign", "event", "log", "transmit", "owner")
    class HostStruct : Structure() {
        @JvmField var ctx: Pointer? = null

        @JvmField var sign: SignFn? = null

        @JvmField var event: BytesFn? = null

        @JvmField var log: BytesFn? = null

        @JvmField var transmit: TransmitFn? = null

        @JvmField var owner: OwnerKeyFn? = null
    }

    companion object {
        /** The API version the app speaks (api/src/lib.rs). */
        const val API = 1

        private val lib: Lib by lazy { Native.load("cbb_ffi", Lib::class.java) }

        // The callbacks stay reachable for the process: the engine may call
        // them briefly after close (cbb_core.h).
        private val hosts = java.util.Collections.synchronizedSet(HashSet<Any>())

        /**
         * An engine of no group, opened on a folder of its own ([dir]), for
         * the operations that need none (docs/api.md, "The engine without a
         * key"): push keys, registrations and bodies, bug reports, release
         * files. Code that runs without the app's group, such as the push
         * receiver, opens it; it signs nothing.
         */
        fun tools(dir: String, log: (String) -> Unit = {}): Engine =
            open(
                EngineConfig(dir = dir),
                object : Host {
                    override fun sign(key: ByteArray, digest: ByteArray): ByteArray = throw IllegalStateException("an engine of no group signs nothing")

                    override fun event(event: Event) {}

                    override fun log(line: String) = log(line)
                },
            )

        /** Starts the engine [config] asks for; a refusal throws [Failure]. */
        fun open(config: EngineConfig, host: Host): Engine {
            val s = HostStruct()
            s.sign = SignFn { _, key, keyLen, digest, sig, sigLen ->
                try {
                    val der = host.sign(key.getByteArray(0, keyLen.toInt()), digest.getByteArray(0, 32))
                    if (der.size > 72) return@SignFn -1
                    sig.write(0, der, 0, der.size)
                    putSize(sigLen, der.size.toLong())
                    0
                } catch (e: Exception) {
                    host.log("engine: signing failed: $e")
                    -1
                }
            }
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
