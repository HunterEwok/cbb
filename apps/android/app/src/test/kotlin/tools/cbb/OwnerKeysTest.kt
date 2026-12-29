// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.KeyguardManager
import android.content.Context
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyInfo
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import android.security.keystore.KeyProtection
import android.security.keystore.StrongBoxUnavailableException
import android.security.keystore.UserNotAuthenticatedException
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode
import org.robolectric.shadows.ShadowSystemClock
import org.robolectric.util.ReflectionHelpers
import tools.cbb.kit.Engine
import java.io.File
import java.io.InputStream
import java.io.OutputStream
import java.security.AlgorithmParameters
import java.security.InvalidKeyException
import java.security.Key
import java.security.KeyStore
import java.security.KeyStoreException
import java.security.KeyStoreSpi
import java.security.Provider
import java.security.SecureRandom
import java.security.Security
import java.security.cert.Certificate
import java.security.spec.AlgorithmParameterSpec
import java.security.spec.KeySpec
import java.time.Duration
import java.util.Collections
import java.util.Date
import java.util.Enumeration
import javax.crypto.Cipher
import javax.crypto.CipherSpi
import javax.crypto.IllegalBlockSizeException
import javax.crypto.KeyGeneratorSpi
import javax.crypto.SecretKey
import javax.crypto.SecretKeyFactorySpi
import javax.crypto.spec.SecretKeySpec

/**
 * The keys that the keys of the group owner are sealed to (OwnerKeys), with a
 * Keystore that keeps to the rules each key was made with, and a person of the
 * test's own.
 */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35])
@ConscryptMode(ConscryptMode.Mode.OFF)
class OwnerKeysTest {
    @get:Rule val folder = TemporaryFolder()

    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val again: File get() = File(folder.root, "group/owner-key-again")

    /** As after each start of the app. */
    private val keys get() = OwnerKeys(context, again)

    /** What the person was asked: for an operation, or for a time. */
    private val asked = mutableListOf<String>()

    /** What the person does with a question. */
    private var person: (BiometricPrompt.CryptoObject?) -> BiometricPrompt.CryptoObject? = ::confirms

    private fun confirms(operation: BiometricPrompt.CryptoObject?): BiometricPrompt.CryptoObject? {
        if (operation == null) AesStore.authenticated = true else AesStore.begun!!.confirmed = true
        return operation
    }

    private val confirm: Confirm = {
        asked += if (it == null) "for a time" else "for this"
        person(it)
    }

    private fun questions(block: () -> Unit): List<String> {
        asked.clear()
        // Whatever the person confirmed before is over.
        AesStore.authenticated = false
        block()
        return asked.toList()
    }

    @Before
    fun setUp() {
        AesStore.reset()
        Security.insertProviderAt(AesProvider(), 1)
        OwnerKey.window.close()
        screenLock(true)
        strongBox(true)
    }

    @After
    fun tearDown() {
        Security.removeProvider("AndroidKeyStore")
        android(35)
    }

    private fun screenLock(there: Boolean) = shadowOf(context.getSystemService(KeyguardManager::class.java)).setIsDeviceSecure(there)

    private fun strongBox(there: Boolean) =
        shadowOf(context.packageManager).setSystemFeature(PackageManager.FEATURE_STRONGBOX_KEYSTORE, there)

    private fun android(sdk: Int) = ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", sdk)

    /** What a phone with Android 10 sealed, which has a newer one now. */
    private fun sealedOnAndroid10(): ByteArray {
        android(29)
        return keys.seal(SECRET, confirm).also {
            android(35)
            OwnerKey.window.close()
        }
    }

    @Test
    fun asksForEachOpeningAndForNoSealing() {
        lateinit var sealed: ByteArray
        assertEquals(emptyList<String>(), questions { sealed = keys.seal(SECRET, confirm) })
        assertFalse("the key is not in it", sealed.asList().windowed(SECRET.size).any { it == SECRET.asList() })
        repeat(2) {
            assertEquals(listOf("for this"), questions { assertArrayEquals(SECRET, keys.open(sealed, confirm)) })
        }
        assertFalse(again.exists())
        val rules = AesStore.keys.getValue(Keys.ROOT).rules as KeyProtection
        assertEquals(KeyProperties.PURPOSE_DECRYPT, rules.purposes)
        assertTrue(inStrongBox(rules))
        assertTrue(rules.isUserAuthenticationRequired)
        assertEquals(0, rules.userAuthenticationValidityDurationSeconds)
        assertEquals(KeyProperties.AUTH_BIOMETRIC_STRONG or KeyProperties.AUTH_DEVICE_CREDENTIAL, rules.userAuthenticationType)
        assertFalse(rules.isInvalidatedByBiometricEnrollment)
        assertTrue(rules.isUnlockedDeviceRequired)
    }

    /** A new key each time, and the one before goes. */
    @Test
    fun eachSealingHasAKeyOfItsOwn() {
        val first = keys.seal(SECRET, confirm)
        val key = AesStore.keys.getValue(Keys.ROOT).bytes
        val second = keys.seal(SECRET, confirm)
        assertFalse(key.contentEquals(AesStore.keys.getValue(Keys.ROOT).bytes))
        assertThrows(Exception::class.java) { keys.open(first, confirm) }
        assertArrayEquals(SECRET, keys.open(second, confirm))
    }

    @Test
    fun nothingOpensWithoutThePerson() {
        val sealed = keys.seal(SECRET, confirm)
        person = { throw Authenticator.Cancelled("no") }
        assertThrows(Engine.OwnerKeyDeclined::class.java) { keys.open(sealed, confirm) }
        // A prompt that ended well without the operation, or with one it did not let through.
        person = { null }
        assertThrows(IllegalStateException::class.java) { keys.open(sealed, confirm) }
        person = { it }
        assertThrows(IllegalBlockSizeException::class.java) { keys.open(sealed, confirm) }
        // The screen unlock lets nothing through.
        AesStore.authenticated = true
        assertThrows(IllegalBlockSizeException::class.java) { keys.open(sealed, confirm) }
    }

    @Test
    fun takesTheTeeWhenStrongBoxDoesNot() {
        for (e in listOf(KeyStoreException("no"), StrongBoxUnavailableException())) {
            AesStore.strongBox = e
            val sealed = keys.seal(SECRET, confirm)
            assertFalse(inStrongBox(AesStore.keys.getValue(Keys.ROOT).rules as KeyProtection))
            assertArrayEquals(SECRET, keys.open(sealed, confirm))
        }
    }

    /** Android 11 takes no key into StrongBox, so the key is made there, and sealing asks too. */
    @Test
    fun theKeyIsMadeInTheStrongBoxOfAndroid11() {
        android(30)
        lateinit var sealed: ByteArray
        assertEquals(listOf("for this"), questions { sealed = keys.seal(SECRET, confirm) })
        val rules = AesStore.keys.getValue(Keys.ROOT).rules as KeyGenParameterSpec
        assertTrue(rules.isStrongBoxBacked)
        assertEquals(0, rules.userAuthenticationValidityDurationSeconds)
        assertTrue(rules.isUnlockedDeviceRequired)
        assertEquals(listOf("for this"), questions { assertArrayEquals(SECRET, keys.open(sealed, confirm)) })
        // Without StrongBox it is given one, as a newer Android is.
        AesStore.strongBox = StrongBoxUnavailableException()
        assertEquals(emptyList<String>(), questions { sealed = keys.seal(SECRET, confirm) })
        assertFalse(inStrongBox(AesStore.keys.getValue(Keys.ROOT).rules as KeyProtection))
        assertEquals(listOf("for this"), questions { assertArrayEquals(SECRET, keys.open(sealed, confirm)) })
    }

    @Test
    fun oneConfirmationServesFor30SecondsOnAndroid10() {
        android(29)
        lateinit var sealed: ByteArray
        val first = questions {
            sealed = keys.seal(SECRET, confirm)
            assertArrayEquals(SECRET, keys.open(sealed, confirm))
            ShadowSystemClock.advanceBy(Duration.ofMillis(29_000))
            assertArrayEquals(SECRET, keys.open(sealed, confirm))
        }
        assertEquals(listOf("for a time"), first)
        ShadowSystemClock.advanceBy(Duration.ofMillis(1_000))
        // The Keystore would still open, but the app asks.
        asked.clear()
        assertArrayEquals(SECRET, keys.open(sealed, confirm))
        assertEquals(listOf("for a time"), asked)
        assertFalse(again.exists())
    }

    /** The phone went from Android 10 to a newer one: the group stays, with one question for each action. */
    @Test
    fun aKeyOfAndroid10GivesItsPlaceToOneThatAsksEachTime() {
        val sealed = sealedOnAndroid10()
        assertEquals(listOf("for a time"), questions { assertArrayEquals(SECRET, keys.open(sealed, confirm)) })
        assertEquals("the old key waits for the new one", setOf(Keys.ROOT, Keys.ROOT_AGAIN), AesStore.keys.keys)
        assertEquals(0, (AesStore.keys.getValue(Keys.ROOT_AGAIN).rules as KeyProtection).userAuthenticationValidityDurationSeconds)
        // Who says no changes nothing.
        person = { throw Authenticator.Cancelled("no") }
        assertThrows(Engine.OwnerKeyDeclined::class.java) { keys.open(sealed, confirm) }
        assertEquals(setOf(Keys.ROOT, Keys.ROOT_AGAIN), AesStore.keys.keys)
        person = ::confirms
        repeat(2) {
            assertEquals(listOf("for this"), questions { assertArrayEquals(SECRET, keys.open(sealed, confirm)) })
            assertEquals("the new key opened it", setOf(Keys.ROOT_AGAIN), AesStore.keys.keys)
        }
        // The next group has nothing of it.
        val next = keys.seal(SECRET, confirm)
        assertEquals(setOf(Keys.ROOT), AesStore.keys.keys)
        assertFalse(again.exists())
        assertEquals(listOf("for this"), questions { assertArrayEquals(SECRET, keys.open(next, confirm)) })
        keys.forget()
        assertEquals(emptySet<String>(), AesStore.keys.keys)
    }

    /** Wherever the app ends on the way to the new key, the phone opens what it sealed, and then has the new key alone. */
    @Test
    fun aMoveToANewKeyThatIsCutLosesNothing() {
        val cuts = mapOf<String, (ByteArray) -> Unit>(
            "the Keystore took no new key" to {
                AesStore.tee = KeyStoreException("no")
                assertArrayEquals(SECRET, keys.open(it, confirm))
                AesStore.tee = null
                assertEquals(setOf(Keys.ROOT), AesStore.keys.keys)
            },
            "the new key is there, and what it sealed is not" to {
                keys.open(it, confirm)
                assertTrue(again.delete())
            },
            "what it sealed was half written" to {
                keys.open(it, confirm)
                again.writeBytes(again.readBytes().copyOf(20))
            },
            "what another new key sealed is there" to {
                keys.open(it, confirm)
                val before = again.readBytes()
                again.delete()
                keys.open(it, confirm)
                again.writeBytes(before)
            },
            "what the new key sealed is there, and the key is not" to {
                keys.open(it, confirm)
                AesStore.keys.remove(Keys.ROOT_AGAIN)
            },
            "the old key did not go" to {
                keys.open(it, confirm)
                AesStore.stays = true
                assertArrayEquals(SECRET, keys.open(it, confirm))
                AesStore.stays = false
                assertEquals(setOf(Keys.ROOT, Keys.ROOT_AGAIN), AesStore.keys.keys)
            },
        )
        AesStore.strongBox = KeyStoreException("no")
        for ((cut, happens) in cuts) {
            val sealed = sealedOnAndroid10()
            happens(sealed)
            assertTrue(cut, Keys.ROOT in AesStore.keys)
            repeat(2) { assertArrayEquals(cut, SECRET, keys.open(sealed, confirm)) }
            assertEquals(cut, setOf(Keys.ROOT_AGAIN), AesStore.keys.keys)
            assertEquals(cut, listOf("for this"), questions { assertArrayEquals(SECRET, keys.open(sealed, confirm)) })
        }
    }

    @Test
    fun aKeyThatIsGoneAsksNobody() {
        val sealed = keys.seal(SECRET, confirm)
        AesStore.refusal = KeyPermanentlyInvalidatedException()
        assertThrows(Engine.OwnerKeyLost::class.java) { keys.open(sealed, confirm) }
        AesStore.refusal = null
        keys.forget()
        assertThrows(Engine.OwnerKeyLost::class.java) { keys.open(sealed, confirm) }
        assertEquals(emptyList<String>(), asked)
    }

    /** A debug build on a phone without a screen lock makes a key that asks nobody; a release build does not use it. */
    @Test
    fun aKeyThatAsksNobodyIsForADebugBuildAlone() {
        screenLock(false)
        val sealed = keys.seal(SECRET, confirm)
        assertArrayEquals(SECRET, keys.open(sealed, confirm))
        assertEquals(emptyList<String>(), asked)
        val info = context.applicationInfo
        info.flags = info.flags and ApplicationInfo.FLAG_DEBUGGABLE.inv()
        try {
            val e = assertThrows(Engine.OwnerKeyLost::class.java) { keys.open(sealed, confirm) }
            assertTrue(e.cause is Keys.OldKey)
        } finally {
            info.flags = info.flags or ApplicationInfo.FLAG_DEBUGGABLE
        }
    }

    private companion object {
        val SECRET = ByteArray(32) { (it + 1).toByte() }
    }
}

/** KeyProtection tells apps nothing of this rule. */
private fun inStrongBox(rules: KeyProtection): Boolean = ReflectionHelpers.callInstanceMethod(rules, "isStrongBoxBacked")

/** The provider AndroidKeyStore, as AesStore has it. */
private class AesProvider : Provider("AndroidKeyStore", 1.0, "") {
    init {
        put("KeyStore.AndroidKeyStore", AesStore.Store::class.java.name)
        put("KeyGenerator.AES", AesStore.Generator::class.java.name)
        put("SecretKeyFactory.AES", AesStore.Factory::class.java.name)
        put("Cipher.AES/GCM/NoPadding", AesStore.Aes::class.java.name)
    }
}

/** A Keystore of AES keys that lets a key serve only as its rules say. */
private object AesStore {
    /** A key, and the KeyProtection or KeyGenParameterSpec it came with. */
    class Entry(val bytes: ByteArray, val rules: Any, val asks: Boolean, val seconds: Int)

    val keys = mutableMapOf<String, Entry>()

    /** The person authenticated less than the time of any key ago. */
    var authenticated = false

    /** The operation begun last. */
    var begun: Aes? = null
    var strongBox: Exception? = null
    var tee: Exception? = null
    var refusal: Exception? = null

    /** The Keystore deletes nothing now. */
    var stays = false

    fun reset() {
        keys.clear()
        authenticated = false
        begun = null
        strongBox = null
        tee = null
        refusal = null
        stays = false
    }

    class Held(val name: String) : SecretKey {
        override fun getAlgorithm() = "AES"
        override fun getFormat() = null
        override fun getEncoded() = null
    }

    class Generator : KeyGeneratorSpi() {
        private lateinit var spec: KeyGenParameterSpec

        override fun engineInit(random: SecureRandom?) = throw UnsupportedOperationException()
        override fun engineInit(size: Int, random: SecureRandom?) = throw UnsupportedOperationException()
        override fun engineInit(params: AlgorithmParameterSpec, random: SecureRandom?) {
            spec = params as KeyGenParameterSpec
        }

        override fun engineGenerateKey(): SecretKey {
            (if (spec.isStrongBoxBacked) strongBox as? StrongBoxUnavailableException else null)?.let { throw it }
            val bytes = ByteArray(spec.keySize / 8).also(SecureRandom()::nextBytes)
            keys[spec.keystoreAlias] = Entry(bytes, spec, spec.isUserAuthenticationRequired, spec.userAuthenticationValidityDurationSeconds)
            return Held(spec.keystoreAlias)
        }
    }

    class Factory : SecretKeyFactorySpi() {
        override fun engineGenerateSecret(spec: KeySpec?) = throw UnsupportedOperationException()
        override fun engineTranslateKey(key: SecretKey?) = throw UnsupportedOperationException()

        override fun engineGetKeySpec(key: SecretKey, kind: Class<*>): KeySpec {
            val entry = keys.getValue((key as Held).name)
            val info = ReflectionHelpers.newInstance(KeyInfo::class.java)
            ReflectionHelpers.setField(info, "mUserAuthenticationRequired", entry.asks)
            ReflectionHelpers.setField(info, "mUserAuthenticationValidityDurationSeconds", entry.seconds)
            return info
        }
    }

    /** Ciphers with the keys above, each once its person confirmed. */
    class Aes : CipherSpi() {
        private lateinit var entry: Entry
        private val real = Cipher.getInstance("AES/GCM/NoPadding", "SunJCE")
        var confirmed = false

        private fun begin(key: Key): SecretKeySpec {
            if (key !is Held) throw InvalidKeyException("no key of this Keystore")
            refusal?.let { throw it }
            entry = keys[key.name] ?: throw InvalidKeyException("no key ${key.name}")
            if (entry.asks && entry.seconds > 0 && !authenticated) throw UserNotAuthenticatedException()
            begun = this
            return SecretKeySpec(entry.bytes, "AES")
        }

        override fun engineInit(mode: Int, key: Key, random: SecureRandom?) = real.init(mode, begin(key))
        override fun engineInit(mode: Int, key: Key, params: AlgorithmParameterSpec?, random: SecureRandom?) = real.init(mode, begin(key), params)
        override fun engineInit(mode: Int, key: Key, params: AlgorithmParameters?, random: SecureRandom?) = throw UnsupportedOperationException()

        override fun engineDoFinal(input: ByteArray?, offset: Int, len: Int): ByteArray {
            if (entry.asks && entry.seconds <= 0 && !confirmed) throw IllegalBlockSizeException("not confirmed")
            confirmed = false
            return real.doFinal(input, offset, len)
        }

        override fun engineGetIV(): ByteArray = real.iv
        override fun engineSetMode(mode: String?) = Unit
        override fun engineSetPadding(padding: String?) = Unit
        override fun engineGetBlockSize() = 16
        override fun engineGetOutputSize(len: Int) = len + 16
        override fun engineGetParameters() = null
        override fun engineUpdate(input: ByteArray?, offset: Int, len: Int) = throw UnsupportedOperationException()
        override fun engineUpdate(input: ByteArray?, offset: Int, len: Int, out: ByteArray?, at: Int) = throw UnsupportedOperationException()
        override fun engineDoFinal(input: ByteArray?, offset: Int, len: Int, out: ByteArray?, at: Int) = throw UnsupportedOperationException()
    }

    class Store : KeyStoreSpi() {
        override fun engineLoad(stream: InputStream?, password: CharArray?) = Unit
        override fun engineAliases(): Enumeration<String> = Collections.enumeration(keys.keys.toList())
        override fun engineContainsAlias(alias: String) = alias in keys
        override fun engineSize() = keys.size
        override fun engineGetKey(alias: String, password: CharArray?): Key? = if (alias in keys) Held(alias) else null

        override fun engineSetEntry(alias: String, entry: KeyStore.Entry, rules: KeyStore.ProtectionParameter?) {
            rules as KeyProtection
            (if (inStrongBox(rules)) strongBox else tee)?.let { throw it }
            val key = (entry as KeyStore.SecretKeyEntry).secretKey
            assertEquals("RAW", key.format)
            keys[alias] = Entry(key.encoded, rules, rules.isUserAuthenticationRequired, rules.userAuthenticationValidityDurationSeconds)
        }

        override fun engineDeleteEntry(alias: String) {
            if (stays) throw KeyStoreException("not now")
            keys.remove(alias)
        }

        override fun engineGetCertificate(alias: String?): Certificate? = null
        override fun engineGetCertificateChain(alias: String?): Array<Certificate>? = null
        override fun engineGetCreationDate(alias: String?): Date? = null
        override fun engineIsKeyEntry(alias: String) = alias in keys
        override fun engineIsCertificateEntry(alias: String?) = false
        override fun engineGetCertificateAlias(cert: Certificate?): String? = null
        override fun engineSetKeyEntry(alias: String?, key: Key?, password: CharArray?, chain: Array<out Certificate>?) = throw UnsupportedOperationException()
        override fun engineSetKeyEntry(alias: String?, key: ByteArray?, chain: Array<out Certificate>?) = throw UnsupportedOperationException()
        override fun engineSetCertificateEntry(alias: String?, cert: Certificate?) = throw UnsupportedOperationException()
        override fun engineStore(stream: OutputStream?, password: CharArray?) = throw UnsupportedOperationException()
    }
}
