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
 * Asks for the fingerprint, the face or the screen lock before the key of the
 * group owner opens (OwnerKey), once for Keys.KEEP_SECONDS. Only the
 * system's own authentication lets the key open.
 */
class Authenticator {
    /** The user cancelled, or authentication failed for good. */
    class Cancelled(message: String) : Exception(message)

    /**
     * Shows the prompt and returns once the person confirmed. It waits for
     * them, so it runs off the main thread, as the engine calls its host.
     */
    fun authorize(context: Context, title: String) {
        check(Looper.myLooper() != Looper.getMainLooper()) { "the person is asked off the main thread" }
        val cancel = CancellationSignal()
        val done = CompletableFuture<Unit>()
        context.mainExecutor.execute {
            try {
                prompt(context, title, cancel, done)
            } catch (e: Exception) {
                done.completeExceptionally(e)
            }
        }
        try {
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
        cancel: CancellationSignal,
        done: CompletableFuture<Unit>,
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
                done.complete(Unit)
            }

            override fun onAuthenticationError(errorCode: Int, errString: CharSequence) {
                done.completeExceptionally(Cancelled(errString.toString()))
            }
        }
        b.build().authenticate(cancel, context.mainExecutor, callback)
    }
}
