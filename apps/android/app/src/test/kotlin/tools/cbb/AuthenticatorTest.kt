// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.hardware.biometrics.BiometricPrompt
import android.os.CancellationSignal
import android.os.Looper
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.Implementation
import org.robolectric.annotation.Implements
import org.robolectric.util.ReflectionHelpers
import org.robolectric.util.ReflectionHelpers.ClassParameter
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ExecutionException
import java.util.concurrent.Executor
import java.util.concurrent.TimeUnit
import javax.crypto.Cipher

/** The question to the person (Authenticator), with the system's prompt of the test's own. */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35], shadows = [Prompt::class])
class AuthenticatorTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()

    /** Asks off the main thread, and gives the answer once the prompt is on the screen and [then] ran. */
    private fun ask(operation: BiometricPrompt.CryptoObject?, then: (BiometricPrompt.AuthenticationCallback) -> Unit): BiometricPrompt.CryptoObject? {
        Prompt.shown = CompletableFuture()
        val answer = CompletableFuture<BiometricPrompt.CryptoObject?>()
        Thread {
            try {
                answer.complete(Authenticator().authorize(context, "why", operation))
            } catch (e: Exception) {
                answer.completeExceptionally(e)
            }
        }.start()
        val main = shadowOf(Looper.getMainLooper())
        while (!Prompt.shown.isDone) main.runToEndOfTasks()
        then(Prompt.shown.get())
        try {
            return answer.get(20, TimeUnit.SECONDS)
        } catch (e: ExecutionException) {
            throw e.cause!!
        }
    }

    private fun confirmed(operation: BiometricPrompt.CryptoObject?): BiometricPrompt.AuthenticationResult = ReflectionHelpers.callConstructor(
        BiometricPrompt.AuthenticationResult::class.java,
        ClassParameter.from(BiometricPrompt.CryptoObject::class.java, operation),
        ClassParameter.from(Int::class.javaPrimitiveType, BiometricPrompt.AUTHENTICATION_RESULT_TYPE_BIOMETRIC),
    )

    @Test
    fun givesTheOperationThatTheSystemConfirmed() {
        val begun = BiometricPrompt.CryptoObject(Cipher.getInstance("AES/GCM/NoPadding"))
        val let = BiometricPrompt.CryptoObject(Cipher.getInstance("AES/GCM/NoPadding"))
        assertSame(let, ask(begun) { it.onAuthenticationSucceeded(confirmed(let)) })
        assertSame("the system is asked about this operation", begun, Prompt.operation)
        // One that the system does not name is none.
        assertNull(ask(begun) { it.onAuthenticationSucceeded(confirmed(null)) })
        assertNull(ask(null) { it.onAuthenticationSucceeded(confirmed(null)) })
        assertNull(Prompt.operation)
    }

    @Test
    fun sayingNoIsNoAnswer() {
        val e = assertThrows(Authenticator.Cancelled::class.java) {
            ask(BiometricPrompt.CryptoObject(Cipher.getInstance("AES/GCM/NoPadding"))) {
                // A finger that the phone did not know: the prompt stays.
                it.onAuthenticationFailed()
                it.onAuthenticationError(BiometricPrompt.BIOMETRIC_ERROR_USER_CANCELED, "cancelled")
            }
        }
        assertEquals("cancelled", e.message)
        assertTrue(Prompt.shown.isDone)
    }
}

/** The system's prompt, which tells the test who waits for its answer. */
@Implements(BiometricPrompt::class)
class Prompt {
    @Implementation
    fun authenticate(cancel: CancellationSignal, executor: Executor, callback: BiometricPrompt.AuthenticationCallback) = show(null, callback)

    @Implementation
    fun authenticate(crypto: BiometricPrompt.CryptoObject, cancel: CancellationSignal, executor: Executor, callback: BiometricPrompt.AuthenticationCallback) =
        show(crypto, callback)

    private fun show(crypto: BiometricPrompt.CryptoObject?, callback: BiometricPrompt.AuthenticationCallback) {
        operation = crypto
        shown.complete(callback)
    }

    companion object {
        @Volatile var shown = CompletableFuture<BiometricPrompt.AuthenticationCallback>()

        @Volatile var operation: BiometricPrompt.CryptoObject? = null
    }
}
