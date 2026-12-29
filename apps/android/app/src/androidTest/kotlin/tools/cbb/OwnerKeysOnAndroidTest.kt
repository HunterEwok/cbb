// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.os.ParcelFileDescriptor
import android.security.keystore.KeyInfo
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.security.KeyStore
import javax.crypto.SecretKey
import javax.crypto.SecretKeyFactory

/** What the Keystore of a real Android does with the keys of the main device (OwnerKeys). */
@RunWith(AndroidJUnit4::class)
class OwnerKeysOnAndroidTest {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val context = instrumentation.targetContext
    private val keys = OwnerKeys(context, File(context.cacheDir, "owner-keys-test"))
    private val secret = ByteArray(32) { it.toByte() }

    @After
    fun forget() = keys.forget()

    private fun shell(command: String): String =
        ParcelFileDescriptor.AutoCloseInputStream(instrumentation.uiAutomation.executeShellCommand(command)).use { it.readBytes().decodeToString() }

    /** Without a screen lock a debug build has a key that asks nobody. */
    @Test
    fun theKeystoreOpensWhatTheAppSealed() {
        val sealed = keys.seal(secret) { throw AssertionError("asked") }
        repeat(2) { assertArrayEquals(secret, keys.open(sealed) { throw AssertionError("asked") }) }
    }

    @Test
    fun theKeystoreItselfAsksForEachOpening() {
        val said = shell("locksettings set-pin 2580")
        try {
            assertTrue(said, !Keys.asksNobody(context))
            val sealed = keys.seal(secret) { throw AssertionError("asked") }
            val key = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }.getKey(Keys.ROOT, null) as SecretKey
            val info = SecretKeyFactory.getInstance(key.algorithm, "AndroidKeyStore").getKeySpec(key, KeyInfo::class.java) as KeyInfo
            assertTrue(info.isUserAuthenticationRequired)
            assertTrue("${info.userAuthenticationValidityDurationSeconds}", info.userAuthenticationValidityDurationSeconds <= 0)
            // An app that lets the operation go on without the person's yes.
            var asked = 0
            val opened = runCatching {
                keys.open(sealed) {
                    asked++
                    it
                }
            }
            assertEquals("${opened.exceptionOrNull()}", 1, asked)
            assertTrue("the Keystore opened it for nobody", opened.isFailure)
        } finally {
            shell("locksettings clear --old 2580")
        }
    }
}
