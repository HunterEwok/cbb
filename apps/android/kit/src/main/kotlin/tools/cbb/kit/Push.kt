// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.HostPushKey
import cbb.api.v1.HostPushLimits
import cbb.api.v1.HostPushOpen
import cbb.api.v1.HostPushOpenResult
import cbb.api.v1.HostPushRegistration
import cbb.api.v1.Request
import okio.ByteString
import okio.ByteString.Companion.toByteString

/**
 * Push to the phone whose app is closed (docs/core-api.md, "Push"): the
 * engine's host.push operations (docs/api.md), the Android twin of the Swift
 * kit's `Push`. The app draws the keys and makes each group's registration;
 * its background code opens what arrives, through an engine of no group
 * ([Engine.tools]) when the app's own is not open. No number of the format
 * lives here but the platforms' env values the app names: the core checks
 * them.
 */
object Push {
    /** The platforms as the env registry numbers them. */
    object Env {
        const val FCM = 3L
        const val UNIFIED_PUSH = 4L
    }

    /** The kinds a phone asks for, as bits. */
    object Kinds {
        const val COPIES = 1L
        const val EVENTS = 2L
    }

    /** A new push key and slot (one per group) and send key (one per token, for every group). */
    class Keys(val key: ByteArray, val sendKey: ByteArray, val slot: ByteArray)

    fun newKeys(engine: Engine): Keys {
        val k = engine.call(Request(host_push_key = HostPushKey())).host_push_key ?: throw Engine.Mismatch("host.push.key")
        return Keys(k.key.toByteArray(), k.send_key.toByteArray(), k.slot.toByteArray())
    }

    /** What the core knows of a platform. */
    class Limits(val known: Boolean, val body: Long, val token: Long, val kinds: Long)

    fun limits(engine: Engine, env: Long): Limits {
        val l = engine.call(Request(host_push_limits = HostPushLimits(env = env.toInt()))).host_push_limits ?: throw Engine.Mismatch("host.push.limits")
        return Limits(l.known, l.body.toLong(), l.token.toLong(), l.kinds.toLong())
    }

    /** A UnifiedPush endpoint as the distributor gave it, with the app's RFC 8291 keys. */
    class UnifiedPush(val url: String, val p256dh: ByteArray, val auth: ByteArray) {
        override fun equals(other: Any?): Boolean =
            other is UnifiedPush && other.url == url && other.p256dh.contentEquals(p256dh) && other.auth.contentEquals(auth)

        override fun hashCode(): Int = url.hashCode()
    }

    /**
     * A registration made: the frame of message `push` for the group's
     * members, the number it carries and the highest number given so far,
     * which the app saves first, and with push on the send key's hint, which
     * the push service puts beside each challenge.
     */
    class Registration(val frame: ByteArray, val seq: Long, val highest: Long, val keyHint: ByteArray?)

    /**
     * Makes the registration for one group: its slot, the group's face for the
     * push service (the `group` of its hubs' credential), and the last
     * challenge the push service sent to the token, if any. [restart] is set
     * once after a member's `push-renew` said the number was ahead. With
     * [kinds] 0 push is off and the rest is not read. Give either [token] or
     * [unifiedPush].
     */
    fun registration(
        engine: Engine,
        highestSeq: Long?,
        nowMs: Long,
        restart: Boolean = false,
        kinds: Long,
        env: Long? = null,
        token: ByteArray? = null,
        unifiedPush: UnifiedPush? = null,
        key: ByteArray? = null,
        sendKey: ByteArray? = null,
        slot: ByteArray? = null,
        face: ByteArray? = null,
        challenge: ByteArray? = null,
    ): Registration {
        val on = kinds != 0L
        fun b(x: ByteArray?): ByteString = x?.takeIf { on }?.toByteString() ?: ByteString.EMPTY
        val r = HostPushRegistration(
            now_ms = maxOf(0, nowMs),
            highest_seq = highestSeq ?: 0,
            restart = restart,
            kinds = kinds.toInt(),
            env = env?.takeIf { on }?.toInt() ?: 0,
            key = b(key),
            send_key = b(sendKey),
            slot = b(slot),
            face = b(face),
            challenge = b(challenge),
            token = token?.takeIf { on && unifiedPush == null }?.toByteString(),
            unifiedpush = unifiedPush?.takeIf { on }?.let {
                HostPushRegistration.UnifiedPush(url = it.url, p256dh = it.p256dh.toByteString(), auth = it.auth.toByteString())
            },
        )
        val a = engine.call(Request(host_push_registration = r)).host_push_registration ?: throw Engine.Mismatch("host.push.registration")
        if (a.frame.size == 0) throw Engine.Mismatch("host.push.registration: no frame")
        return Registration(a.frame.toByteArray(), a.seq, a.highest, a.key_hint.takeIf { it.size > 0 }?.toByteArray())
    }

    /** A push key with the registration number it was sent with. */
    class KeyAndSeq(val key: ByteArray, val seq: Long)

    /** A device the app last saved, as host.push.open checks an origin. */
    class Origin(val key: ByteArray, val rights: Long, val frozen: Boolean = false)

    /** One of the phone's sealing secrets, of an epoch in the group's window. */
    class Sealing(val epoch: Long, val secret: ByteArray)

    /** What a body said. Only `copy` states a fact; the rest is shown as "open the app". */
    class Opened(
        val kind: String,
        val keyIndex: Int,
        val id: ByteArray?,
        val origin: ByteArray?,
        val type: String?,
        val secret: Boolean?,
        val ttlMs: Long?,
        val text: String?,
        val event: Long?,
        val device: ByteArray?,
        val timeMs: Long?,
    )

    /** The group as the background code sees it when a body arrives. */
    class Context(
        val keys: List<KeyAndSeq>,
        val me: ByteArray,
        val origins: List<Origin> = emptyList(),
        val sealing: List<Sealing> = emptyList(),
        val tooOld: Boolean = false,
        val halted: Boolean = false,
        val hintsOnly: Boolean = false,
        val windowMs: Long? = null,
    )

    /** Opens a body with the group's keys; throws [Engine.Failure] (`core/refused`) when none opens it. */
    fun open(engine: Engine, body: ByteArray, c: Context, nowMs: Long): Opened {
        val o = HostPushOpen(
            keys = c.keys.map { HostPushOpen.Key(key = it.key.toByteString(), seq = it.seq) },
            body = body.toByteString(),
            me = c.me.toByteString(),
            origins = c.origins.map { HostPushOpen.Origin(key = it.key.toByteString(), rights = it.rights, frozen = it.frozen) },
            sealing = c.sealing.map { HostPushOpen.Sealing(epoch = it.epoch, secret = it.secret.toByteString()) },
            too_old = c.tooOld,
            halted = c.halted,
            hints_only = c.hintsOnly,
            now_ms = maxOf(0, nowMs),
            window_ms = c.windowMs ?: 0,
        )
        val a = engine.call(Request(host_push_open = o)).host_push_open ?: throw Engine.Mismatch("host.push.open")
        return opened(a)
    }

    private fun ByteString.orNull(): ByteArray? = takeIf { it.size > 0 }?.toByteArray()

    private fun opened(a: HostPushOpenResult): Opened {
        val i = a.key_index
        a.copy?.let { c ->
            return Opened("copy", i, c.id.orNull(), c.origin.orNull(), c.type, c.secret, c.ttl_ms, c.text, null, null, null)
        }
        a.waits?.let { w -> return Opened("waits", i, w.id.orNull(), w.origin.orNull(), null, null, null, null, null, null, null) }
        a.event?.let { e -> return Opened("event", i, e.id.orNull(), null, null, null, null, null, e.event, e.device.orNull(), e.time_ms) }
        return Opened("hint", i, null, null, null, null, null, null, null, null, null)
    }

    /** What one push carries: the sealed body, the push service's challenge (24 bytes), or both. */
    class Delivery(val body: ByteArray?, val challenge: ByteArray?)

    /** The kinds of a UnifiedPush message's parts (docs/core-api.md, "Push"). */
    const val PART_BODY = 1
    const val PART_CHALLENGE = 2

    /**
     * A decrypted UnifiedPush message: parts, each a kind (1 byte), a length
     * (2 bytes, big endian) and its bytes. Parts are told apart by the kind
     * byte only, never by their length; a kind not known here is skipped. Null
     * when the parts do not add up to the message.
     */
    fun parts(message: ByteArray): Delivery? {
        var body: ByteArray? = null
        var challenge: ByteArray? = null
        var i = 0
        while (i < message.size) {
            if (i + 3 > message.size) return null
            val kind = message[i].toInt() and 0xff
            val len = ((message[i + 1].toInt() and 0xff) shl 8) or (message[i + 2].toInt() and 0xff)
            i += 3
            if (i + len > message.size) return null
            val part = message.copyOfRange(i, i + len)
            i += len
            when (kind) {
                PART_BODY -> body = part
                PART_CHALLENGE -> challenge = part
            }
        }
        return Delivery(body, challenge)
    }

    /** A data message of FCM or Push Kit: the body under "c", the challenge under "k", both base64. */
    fun data(data: Map<String, String>): Delivery {
        fun b64(s: String?) = s?.let { runCatching { java.util.Base64.getDecoder().decode(it) }.getOrNull() }
        return Delivery(b64(data["c"]), b64(data["k"]))
    }

}
