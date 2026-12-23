// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.HostPushRegistration
import cbb.api.v1.Request
import okio.ByteString.Companion.toByteString

/**
 * Push to the phone whose app is closed, the Android twin of the Swift kit's
 * `Push`: the platform's token goes to the core, which registers it with the
 * group (docs/bus.md, "Not built": the core answers `engine/not_written`).
 */
object Push {
    /** The platforms as the env registry numbers them; the core checks each. */
    object Env {
        const val FCM = 3
        const val UNIFIED_PUSH = 4
    }

    /** The token the platform gave: FCM's bytes, or a UnifiedPush endpoint. */
    sealed class Token {
        class Bytes(val token: ByteArray) : Token()

        /** An endpoint as the distributor gave it, with the app's RFC 8291 keys. */
        class UnifiedPush(val url: String, val p256dh: ByteArray, val auth: ByteArray) : Token()
    }

    /** Registers this phone's token with the group; throws [Engine.Failure] with the core's code. */
    fun register(engine: Engine, token: Token, env: Int) {
        engine.call(
            Request(
                host_push_registration = when (token) {
                    is Token.Bytes -> HostPushRegistration(env = env, token = token.token.toByteString())
                    is Token.UnifiedPush -> HostPushRegistration(
                        env = env,
                        unifiedpush = HostPushRegistration.UnifiedPush(token.url, token.p256dh.toByteString(), token.auth.toByteString()),
                    )
                },
            ),
        )
    }
}
