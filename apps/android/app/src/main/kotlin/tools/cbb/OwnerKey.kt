// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.SystemClock
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.UserNotAuthenticatedException
import tools.cbb.kit.Engine
import java.security.UnrecoverableKeyException
import javax.crypto.Cipher
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Asks the person before a key serves: for the one operation it is given, and
 * returns that operation, which the Keystore lets through then. Null, on
 * Android 10, stands for what the key does in the next Keys.KEEP_SECONDS.
 */
typealias Confirm = (BiometricPrompt.CryptoObject?) -> BiometricPrompt.CryptoObject?

/**
 * The key of this phone that the keys of the group owner are sealed to
 * (docs/bus-owner.md, "On a phone"): an AES key of the Keystore ([OwnerKeys]),
 * which opens them once for each fingerprint, face or screen lock, which
 * [confirm] asks for. On Android 10, whose Keystore takes the screen lock for no
 * single operation, it serves for Keys.KEEP_SECONDS. A key made there is
 * [outdated] on a newer Android. Without confirm the key asks nobody: a debug
 * build on a phone without a screen lock.
 */
class OwnerKey(private val key: SecretKey, val outdated: Boolean, private val confirm: Confirm?) {
    /** Seals bytes with the key itself, on Android 10. */
    fun seal(bytes: ByteArray): ByteArray = sealed(ready { it.init(Cipher.ENCRYPT_MODE, key) }, bytes)

    fun open(sealed: ByteArray): ByteArray {
        require(sealed.size > IV) { "${sealed.size} bytes are nothing this key sealed" }
        return ready { it.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(TAG_BITS, sealed, 0, IV)) }.doFinal(sealed, IV, sealed.size - IV)
    }

    private fun ready(init: (Cipher) -> Unit): Cipher {
        val c = Cipher.getInstance(CIPHER)
        if (confirm != null && Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
            timed(confirm) { init(c) }
            return c
        }
        if (confirm != null && outdated) {
            // It takes no confirmation of one operation, and here each one is asked for.
            confirm(null)
            return c.also(init)
        }
        // A key that is gone is told here, before the person is asked for it.
        init(c)
        if (confirm == null) return c
        return checkNotNull(confirm(BiometricPrompt.CryptoObject(c))?.cipher) { "the system confirmed no operation of the key" }
    }

    companion object {
        private const val CIPHER = "AES/GCM/NoPadding"
        private const val IV = 12
        private const val TAG_BITS = 128

        /** The app's own KEEP_SECONDS after its prompt, on Android 10. */
        val window = KeepWindow(Keys.KEEP_SECONDS * 1000L)

        /** Seals bytes to key, which is no key of the Keystore yet: [open] reads them once it is. */
        internal fun seal(key: SecretKey, bytes: ByteArray): ByteArray =
            sealed(Cipher.getInstance(CIPHER).apply { init(Cipher.ENCRYPT_MODE, key) }, bytes)

        private fun sealed(c: Cipher, bytes: ByteArray): ByteArray = c.iv + c.doFinal(bytes)

        /**
         * Runs init, which readies the key, after the user confirmed. The
         * Keystore opens it after any authentication of the user, the screen
         * unlock too; the app asks itself once its window is over, so that a
         * phone handed over unlocked does nothing without its owner.
         */
        private fun timed(confirm: Confirm, init: () -> Unit) {
            fun ask() {
                confirm(null)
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
        } catch (e: Keys.OldKey) {
            // The engine offers what it does for a key that is gone.
            throw Engine.OwnerKeyLost(e)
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
