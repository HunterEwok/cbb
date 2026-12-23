// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.security.KeyStore
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** A secret in a file under a key of the phone's own Keystore. */
@RunWith(AndroidJUnit4::class)
class SealedFileTest {
    private val file = File(InstrumentationRegistry.getInstrumentation().targetContext.cacheDir, "sealed-file-test")
    private val sealed = SealedFile(file, ALIAS)

    @After
    fun forget() = sealed.delete()

    @Test
    fun theSecretStays() {
        val secret = sealed.secret()
        assertEquals(32, secret.size)
        assertArrayEquals(secret, SealedFile(file, ALIAS).secret())
    }

    /** As in the files of another phone, or once the phone's keys were erased. */
    @Test
    fun aLostKeyMakesANewSecret() {
        val secret = sealed.secret()
        KeyStore.getInstance("AndroidKeyStore").apply { load(null) }.deleteEntry(ALIAS)
        assertThrows(SealedFile.KeyGone::class.java) { sealed.read() }
        val fresh = sealed.secret()
        assertFalse(secret.contentEquals(fresh))
        assertArrayEquals("the new one stays", fresh, sealed.secret())
    }

    /** What does not open for another reason is never written over. */
    @Test
    fun aDamagedFileStays() {
        sealed.secret()
        val bytes = file.readBytes().also { it[it.size - 1] = (it[it.size - 1] + 1).toByte() }
        file.writeBytes(bytes)
        assertTrue(runCatching { sealed.secret() }.isFailure)
        assertArrayEquals(bytes, file.readBytes())
    }

    private companion object {
        const val ALIAS = "cbb.test.sealed"
    }
}
