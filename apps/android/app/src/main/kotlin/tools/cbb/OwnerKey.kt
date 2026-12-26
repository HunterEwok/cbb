// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.os.SystemClock
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.UserNotAuthenticatedException
import tools.cbb.kit.Engine
import java.security.UnrecoverableKeyException
import javax.crypto.Cipher
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * The key of this phone that the keys of the group owner are sealed to
 * (docs/bus-owner.md, "On a phone"): an AES key of the Keystore ([Keys.owner]),
 * which seals and opens for Keys.KEEP_SECONDS after the fingerprint, the face
 * or the screen lock, which [authorize] asks for. Without authorize the key
 * asks nobody: a debug build on a phone without a screen lock.
 */
class OwnerKey(private val key: SecretKey, private val authorize: (() -> Unit)?) {
    fun seal(bytes: ByteArray): ByteArray = used {
        val c = ready { it.init(Cipher.ENCRYPT_MODE, key) }
        c.iv + c.doFinal(bytes)
    }

    fun open(sealed: ByteArray): ByteArray = used {
        require(sealed.size > IV) { "${sealed.size} bytes are nothing this key sealed" }
        ready { it.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(TAG_BITS, sealed, 0, IV)) }.doFinal(sealed, IV, sealed.size - IV)
    }

    private fun ready(init: (Cipher) -> Unit): Cipher = Cipher.getInstance(CIPHER).also { c ->
        if (authorize == null) init(c) else timed(authorize) { init(c) }
    }

    companion object {
        private const val CIPHER = "AES/GCM/NoPadding"
        private const val IV = 12
        private const val TAG_BITS = 128

        /**
         * The app's own KEEP_SECONDS after its prompt, for the owner key in the
         * chip too ([ChipOwnerKey]): one confirmation serves both.
         */
        val window = KeepWindow(Keys.KEEP_SECONDS * 1000L)

        /**
         * Runs init, which readies the key, after the user confirmed. The
         * Keystore opens it after any authentication of the user, the screen
         * unlock too; the app asks itself once its window is over, so that a
         * phone handed over unlocked does nothing without its owner.
         */
        private fun timed(authorize: () -> Unit, init: () -> Unit) {
            fun ask() {
                authorize()
                window.opened(SystemClock.elapsedRealtime())
            }
            if (!window.isOpen(SystemClock.elapsedRealtime())) ask()
            try {
                init()
            } catch (e: UserNotAuthenticatedException) {
                ask()
                init()
            }
        }

        /** Runs block; tells the engine a person who did not confirm from a key that is gone. */
        internal fun <T> used(block: () -> T): T = try {
            block()
        } catch (e: Authenticator.Cancelled) {
            throw Engine.OwnerKeyDeclined(e)
        } catch (e: KeyPermanentlyInvalidatedException) {
            // The screen lock was removed.
            throw Engine.OwnerKeyLost(e)
        } catch (e: UnrecoverableKeyException) {
            // The same, as Android 10 and 11 say it of a key they load; any
            // other reason has a cause.
            throw if (e.cause == null) Engine.OwnerKeyLost(e) else e
        }
    }
}
