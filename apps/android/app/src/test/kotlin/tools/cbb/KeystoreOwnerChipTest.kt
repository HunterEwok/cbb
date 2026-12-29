// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.KeyguardManager
import android.content.Context
import android.content.pm.PackageManager
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyInfo
import android.security.keystore.KeyProperties
import android.security.keystore.StrongBoxUnavailableException
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode
import org.robolectric.util.ReflectionHelpers
import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.io.OutputStream
import java.security.Key
import java.security.KeyFactorySpi
import java.security.KeyPair
import java.security.KeyPairGeneratorSpi
import java.security.KeyStoreSpi
import java.security.PrivateKey
import java.security.Provider
import java.security.ProviderException
import java.security.PublicKey
import java.security.SecureRandom
import java.security.Security
import java.security.SignatureSpi
import java.security.cert.Certificate
import java.security.spec.AlgorithmParameterSpec
import java.security.spec.KeySpec
import java.util.Collections
import java.util.Date
import java.util.Enumeration

/**
 * What the app asks the Android Keystore for (KeystoreOwnerChip), with a
 * Keystore that only remembers it: a test on a computer has no real one.
 */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35])
@ConscryptMode(ConscryptMode.Mode.OFF)
class KeystoreOwnerChipTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val chip = KeystoreOwnerChip(context, knows = true)

    @Before
    fun setUp() {
        Fake.reset()
        Security.addProvider(FakeProvider(mlDsa = true))
        shadowOf(context.getSystemService(KeyguardManager::class.java)).setIsDeviceSecure(true)
        strongBox(true)
    }

    @After
    fun tearDown() = Security.removeProvider("AndroidKeyStore")

    private fun strongBox(there: Boolean) =
        shadowOf(context.packageManager).setSystemFeature(PackageManager.FEATURE_STRONGBOX_KEYSTORE, there)

    private fun refused(chip: OwnerChip = this.chip): ChipFailure = assertThrows(ChipFailure::class.java) { ChipOwnerKey(chip) { it }.make() }
        .also { assertEquals("no key stays", emptyMap<String, KeyGenParameterSpec>(), Fake.keys) }

    @Test
    fun makesAKeyThatAsksThePerson() {
        val public = chip.make(NAME)
        assertArrayEquals(ByteArray(ChipOwnerKey.PUBLIC_KEY) { 7 }, public)
        val s = Fake.keys[NAME]!!
        assertTrue(s.isStrongBoxBacked)
        assertEquals(KeyProperties.PURPOSE_SIGN, s.purposes)
        assertArrayEquals(arrayOf(KeyProperties.DIGEST_NONE), s.digests)
        assertTrue(s.isUserAuthenticationRequired)
        assertEquals(0, s.userAuthenticationValidityDurationSeconds)
        assertEquals(KeyProperties.AUTH_BIOMETRIC_STRONG or KeyProperties.AUTH_DEVICE_CREDENTIAL, s.userAuthenticationType)
        assertFalse(s.isInvalidatedByBiometricEnrollment)
        assertTrue(s.isUnlockedDeviceRequired)
    }

    @Test
    fun takesTheTeeWhenStrongBoxDoesNot() {
        for (e in listOf(StrongBoxUnavailableException(), ProviderException("x", keystoreError(HARDWARE_SILENT)))) {
            Fake.strongBox = e
            chip.make(NAME)
            assertFalse(Fake.keys[NAME]!!.isStrongBoxBacked)
        }
        strongBox(false)
        Fake.strongBox = null
        chip.make(NAME)
        assertFalse(Fake.keys[NAME]!!.isStrongBoxBacked)
    }

    /** An older KeyMint may refuse with any error; KeyMint 5 that fails may work the next time. */
    @Test
    fun tellsAChipThatCannotFromAFailure() {
        Fake.strongBox = ProviderException("x", keystoreError(HARDWARE_SILENT))
        Fake.tee = Fake.strongBox
        assertEquals(ChipFailure.Kind.FAILED, refused().kind)
        val f = refused(KeystoreOwnerChip(context, knows = false))
        assertEquals(ChipFailure.Kind.UNSUPPORTED, f.kind)
        assertEquals(Fake.tee, f.cause)
        // An Android that does not know the algorithm.
        Security.removeProvider("AndroidKeyStore")
        Security.addProvider(FakeProvider(mlDsa = false))
        assertEquals(ChipFailure.Kind.UNSUPPORTED, refused().kind)
    }

    @Test
    fun aKeyOutsideTheChipIsNotKept() {
        for (level in listOf(KeyProperties.SECURITY_LEVEL_SOFTWARE, KeyProperties.SECURITY_LEVEL_UNKNOWN)) {
            Fake.level = level
            assertEquals(ChipFailure.Kind.UNSUPPORTED, refused().kind)
        }
    }

    @Test
    fun aKeyOfAnotherKindIsNotKept() {
        // id-ml-dsa-65 with the length of ML-DSA-87.
        Fake.public = Fake.INFO.clone().also { it[16] = 0x12 }
        assertEquals(ChipFailure.Kind.UNSUPPORTED, refused().kind)
        Fake.public = Fake.INFO.copyOf(1974)
        assertEquals(ChipFailure.Kind.UNSUPPORTED, refused().kind)
    }

    @Test
    fun aPhoneWithoutAScreenLockMakesNone() {
        shadowOf(context.getSystemService(KeyguardManager::class.java)).setIsDeviceSecure(false)
        val f = refused()
        assertEquals(ChipFailure.Kind.FAILED, f.kind)
        assertTrue(f.cause is Keys.NoScreenLock)
    }

    @Test
    fun signsTheBytesAsTheyAre() {
        chip.make(NAME)
        val bytes = ByteArray(ChipOwnerKey.MOST) { it.toByte() }
        val signer = chip.signer(NAME)
        signer.update(bytes)
        assertArrayEquals(ByteArray(ChipOwnerKey.SIGNATURE) { 9 }, signer.sign())
        assertArrayEquals(bytes, Fake.signed)
    }

    /** A key that one confirmation opens for a time is not used. */
    @Test
    fun aKeyThatServesForATimeIsNotUsed() {
        chip.make(NAME)
        Fake.seconds = 30
        val f = assertThrows(ChipFailure::class.java) { chip.signer(NAME) }
        assertEquals(ChipFailure.Kind.LOST, f.kind)
        assertTrue(f.cause is Keys.OldKey)
    }

    @Test
    fun findsAndDeletesTheOwnerKeysAlone() {
        chip.make(NAME)
        chip.make("cbb.owner.2")
        Fake.keys[Keys.MEMBER] = Fake.keys[NAME]!!
        assertEquals(listOf(NAME, "cbb.owner.2"), chip.names().sorted())
        chip.remove(NAME)
        chip.remove(NAME)
        assertEquals(listOf("cbb.owner.2"), chip.names())
        val f = assertThrows(ChipFailure::class.java) { chip.signer(NAME) }
        assertEquals(ChipFailure.Kind.LOST, f.kind)
    }

    private companion object {
        const val NAME = "cbb.owner.1"
    }
}

/** The provider AndroidKeyStore, as Fake has it. */
private class FakeProvider(mlDsa: Boolean) : Provider("AndroidKeyStore", 1.0, "") {
    init {
        if (mlDsa) {
            put("KeyPairGenerator.ML-DSA-87", Fake.Generator::class.java.name)
            put("KeyFactory.ML-DSA-87", Fake.Factory::class.java.name)
            put("Signature.ML-DSA-87", Fake.Signer::class.java.name)
        }
        put("KeyStore.AndroidKeyStore", Fake.Store::class.java.name)
    }
}

/** A Keystore that keeps the settings of each key, and signs with nines. */
private object Fake {
    /** The SubjectPublicKeyInfo of an ML-DSA-87 key whose bytes are all 7. */
    val INFO: ByteArray = "30820a32300b060960864801650304031303820a2100".chunked(2).map { it.toInt(16).toByte() }.toByteArray() +
        ByteArray(2592) { 7 }

    val keys = mutableMapOf<String, KeyGenParameterSpec>()
    var strongBox: Exception? = null
    var tee: Exception? = null
    var level = 0
    var public = INFO
    var signed = ByteArray(0)

    /** How long one confirmation serves. */
    var seconds = 0

    fun reset() {
        seconds = 0
        keys.clear()
        strongBox = null
        tee = null
        level = KeyProperties.SECURITY_LEVEL_TRUSTED_ENVIRONMENT
        public = INFO
        signed = ByteArray(0)
    }

    class Private(val name: String) : PrivateKey {
        override fun getAlgorithm() = "ML-DSA"
        override fun getFormat() = null
        override fun getEncoded() = null
    }

    class Public(private val info: ByteArray) : PublicKey {
        override fun getAlgorithm() = "ML-DSA"
        override fun getFormat() = "X.509"
        override fun getEncoded() = info
    }

    class Generator : KeyPairGeneratorSpi() {
        private lateinit var spec: KeyGenParameterSpec

        override fun initialize(size: Int, random: SecureRandom?) = throw UnsupportedOperationException()

        override fun initialize(params: AlgorithmParameterSpec, random: SecureRandom?) {
            spec = params as KeyGenParameterSpec
        }

        override fun generateKeyPair(): KeyPair {
            (if (spec.isStrongBoxBacked) strongBox else tee)?.let { throw it }
            keys[spec.keystoreAlias] = spec
            return KeyPair(Public(public), Private(spec.keystoreAlias))
        }
    }

    class Factory : KeyFactorySpi() {
        override fun engineGeneratePublic(spec: KeySpec?) = throw UnsupportedOperationException()
        override fun engineGeneratePrivate(spec: KeySpec?) = throw UnsupportedOperationException()
        override fun engineTranslateKey(key: Key?) = throw UnsupportedOperationException()

        override fun <T : KeySpec> engineGetKeySpec(key: Key, kind: Class<T>): T {
            val info = ReflectionHelpers.newInstance(KeyInfo::class.java)
            ReflectionHelpers.setField(info, "mSecurityLevel", level)
            ReflectionHelpers.setField(info, "mUserAuthenticationRequired", true)
            ReflectionHelpers.setField(info, "mUserAuthenticationValidityDurationSeconds", seconds)
            return kind.cast(info)!!
        }
    }

    class Signer : SignatureSpi() {
        private val bytes = ByteArrayOutputStream()

        override fun engineInitSign(key: PrivateKey) = check((key as Private).name in keys)
        override fun engineUpdate(b: Byte) = bytes.write(b.toInt())
        override fun engineUpdate(b: ByteArray, off: Int, len: Int) = bytes.write(b, off, len)

        override fun engineSign(): ByteArray {
            signed = bytes.toByteArray()
            return ByteArray(4627) { 9 }
        }

        override fun engineInitVerify(key: PublicKey?) = throw UnsupportedOperationException()
        override fun engineVerify(signature: ByteArray?) = throw UnsupportedOperationException()

        @Deprecated("of the base class")
        override fun engineSetParameter(name: String?, value: Any?) = throw UnsupportedOperationException()

        @Deprecated("of the base class")
        override fun engineGetParameter(name: String?) = throw UnsupportedOperationException()
    }

    class Store : KeyStoreSpi() {
        override fun engineLoad(stream: InputStream?, password: CharArray?) {}
        override fun engineAliases(): Enumeration<String> = Collections.enumeration(keys.keys.toList())
        override fun engineContainsAlias(alias: String) = alias in keys
        override fun engineSize() = keys.size
        override fun engineGetKey(alias: String, password: CharArray?): Key? = if (alias in keys) Private(alias) else null

        override fun engineDeleteEntry(alias: String) {
            keys.remove(alias)
        }

        override fun engineGetCertificate(alias: String): Certificate? = if (alias !in keys) {
            null
        } else {
            object : Certificate("X.509") {
                override fun getPublicKey(): PublicKey = Public(public)
                override fun getEncoded() = throw UnsupportedOperationException()
                override fun verify(key: PublicKey?) = throw UnsupportedOperationException()
                override fun verify(key: PublicKey?, provider: String?) = throw UnsupportedOperationException()
                override fun toString() = "a certificate"
            }
        }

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
