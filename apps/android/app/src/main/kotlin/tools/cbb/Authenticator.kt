// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.hardware.biometrics.BiometricManager
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import android.os.Looper
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ExecutionException

/**
 * Asks for the fingerprint, the face or the screen lock before a key of the
 * group owner serves ([OwnerKey], [ChipOwnerKey]). Only the system's own
 * authentication lets the key serve: from Android 11 on for the one operation
 * that the question is about, on Android 10 for Keys.KEEP_SECONDS.
 */
class Authenticator {
    /** The user cancelled, or authentication failed for good. */
    class Cancelled(message: String) : Exception(message)

    /**
     * Shows the prompt and returns once the person confirmed: the operation of
     * a key that the Keystore lets through now, which is the one of [operation].
     * Without one, on Android 10, it returns null. It waits for the person, so
     * it runs off the main thread, as the engine calls its host.
     */
    fun authorize(context: Context, title: String, operation: BiometricPrompt.CryptoObject?): BiometricPrompt.CryptoObject? {
        check(Looper.myLooper() != Looper.getMainLooper()) { "the person is asked off the main thread" }
        val cancel = CancellationSignal()
        val done = CompletableFuture<BiometricPrompt.CryptoObject?>()
        context.mainExecutor.execute {
            try {
                prompt(context, title, operation, cancel, done)
            } catch (e: Exception) {
                done.completeExceptionally(e)
            }
        }
        return try {
            done.get()
        } catch (e: ExecutionException) {
            throw e.cause ?: e
        } catch (e: InterruptedException) {
            cancel.cancel()
            Thread.currentThread().interrupt()
            throw Cancelled("interrupted")
        }
    }

    @Suppress("DEPRECATION")
    private fun prompt(
        context: Context,
        title: String,
        operation: BiometricPrompt.CryptoObject?,
        cancel: CancellationSignal,
        done: CompletableFuture<BiometricPrompt.CryptoObject?>,
    ) {
        val b = BiometricPrompt.Builder(context).setTitle(title)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            b.setAllowedAuthenticators(BiometricManager.Authenticators.BIOMETRIC_STRONG or BiometricManager.Authenticators.DEVICE_CREDENTIAL)
        } else {
            // Android 10: the key takes the screen lock too.
            b.setDeviceCredentialAllowed(true)
        }
        val callback = object : BiometricPrompt.AuthenticationCallback() {
            override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
                done.complete(result.cryptoObject)
            }

            override fun onAuthenticationError(errorCode: Int, errString: CharSequence) {
                done.completeExceptionally(Cancelled(errString.toString()))
            }
        }
        val question = b.build()
        if (operation == null) {
            question.authenticate(cancel, context.mainExecutor, callback)
        } else {
            question.authenticate(operation, cancel, context.mainExecutor, callback)
        }
    }
}
