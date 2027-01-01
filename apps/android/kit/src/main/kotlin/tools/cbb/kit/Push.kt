// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.HostPush
import cbb.api.v1.Request
import okio.ByteString.Companion.toByteString

/**
 * How the system of the phone wakes the app while it is closed
 * (docs/bus-exchange.md, "Waking a device"), the Android twin of the Swift
 * kit's `Push`: the engine gets an address for it from the push service and
 * tells that to the group.
 */
object Push {
    /** What the phone's push platform gave the app. */
    sealed class Token {
        /** Firebase Cloud Messaging's token. */
        class Google(val token: String) : Token()

        /** An endpoint as the distributor gave it, with the app's RFC 8291 keys. */
        class UnifiedPush(val url: String, val p256dh: ByteArray, val auth: ByteArray) : Token()
    }

    /**
     * Tells the engine the token, or with null that nobody may wake this phone.
     * Waits for the push service; throws [Engine.Failure] when nobody can wake
     * the phone, and the engine then tries again by itself.
     */
    fun tell(engine: Engine, token: Token?) {
        engine.call(request(token))
    }

    fun request(token: Token?): Request = Request(
        host_push = when (token) {
            null -> HostPush()
            is Token.Google -> HostPush(google = token.token)
            is Token.UnifiedPush -> HostPush(
                unifiedpush = HostPush.UnifiedPush(url = token.url, p256dh = token.p256dh.toByteString(), auth = token.auth.toByteString()),
            )
        },
    )

    /** What a push says: whether the person sees a notification (docs/wake.md, "A device wakes a phone"). */
    fun isLoud(data: Map<String, String>): Boolean = data["loud"] == "1"

    /** The same of UnifiedPush's message, which is one byte. */
    fun isLoud(message: ByteArray): Boolean = message.contentEquals(byteArrayOf(1))
}
