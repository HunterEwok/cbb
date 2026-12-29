// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.security.KeyStoreException
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.UserNotAuthenticatedException
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode
import org.robolectric.util.ReflectionHelpers
import org.robolectric.util.ReflectionHelpers.ClassParameter
import java.security.InvalidKeyException
import java.security.NoSuchAlgorithmException
import java.security.PrivateKey
import java.security.ProviderException
import java.security.PublicKey
import java.security.Signature
import java.security.SignatureException
import java.security.UnrecoverableKeyException
import java.util.concurrent.CompletableFuture
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/** An error of the Keystore with its public number (KeyStoreException), which only the system makes. */
internal fun keystoreError(keymint: Int): KeyStoreException = ReflectionHelpers.callConstructor(
    KeyStoreException::class.java,
    ClassParameter.from(Int::class.javaPrimitiveType, keymint),
    ClassParameter.from(String::class.java, "from KeyMint"),
)

/** KM_ERROR_UNSUPPORTED_ALGORITHM and KM_ERROR_SECURE_HW_COMMUNICATION_FAILED. */
internal const val NO_SUCH_ALGORITHM = -4
internal const val HARDWARE_SILENT = -49

/** The owner key in the chip (ChipOwnerKey), with a chip and a person of the test's own. */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35])
@ConscryptMode(ConscryptMode.Mode.OFF)
class ChipOwnerKeyTest {
    private class Chip : OwnerChip {
        val keys = sortedMapOf<String, ByteArray>()
        var signed = 0
        var publicKey = ChipOwnerKey.PUBLIC_KEY
        var signature = ChipOwnerKey.SIGNATURE
        var refusal: Exception? = null
        var atSigning: Exception? = null

        /** The signature that the person was asked about last, and what they said. */
        @Volatile var begun: Signature? = null
        @Volatile var confirmed = false

        override fun make(name: String): ByteArray {
            refusal?.let { throw it }
            return ByteArray(publicKey) { keys.size.toByte() }.also { keys[name] = it }
        }

        override fun signer(name: String): Signature {
            refusal?.let { throw it }
            if (name !in keys) throw ChipFailure(ChipFailure.Kind.LOST, IllegalStateException("none"))
            confirmed = false
            return One().also {
                it.initSign(null)
                begun = it
            }
        }

        /** One signature, which the chip makes once it was confirmed. */
        private inner class One : Signature("ML-DSA-87") {
            private var bytes = ByteArray(0)

            override fun engineInitSign(key: PrivateKey?) = Unit
            override fun engineInitVerify(key: PublicKey?) = throw UnsupportedOperationException()
            override fun engineUpdate(b: Byte) = throw UnsupportedOperationException()
            override fun engineUpdate(b: ByteArray, off: Int, len: Int) {
                bytes += b.copyOfRange(off, off + len)
            }

            override fun engineSign(): ByteArray {
                if (!confirmed || begun !== this) throw SignatureException("not confirmed", UserNotAuthenticatedException())
                confirmed = false
                atSigning?.let { throw it }
                signed++
                return bytes.copyOf(signature)
            }

            override fun engineVerify(signature: ByteArray?) = throw UnsupportedOperationException()

            @Deprecated("of the base class")
            override fun engineSetParameter(name: String?, value: Any?) = throw UnsupportedOperationException()

            @Deprecated("of the base class")
            override fun engineGetParameter(name: String?) = throw UnsupportedOperationException()
        }

        override fun names() = keys.keys.toList()

        override fun remove(name: String) {
            keys.remove(name)
        }
    }

    private val chip = Chip()
    private val asked = mutableListOf<Signature>()

    /** What the person does with the question; confirms at first. */
    private var person: () -> Unit = { chip.confirmed = true }
    private val key = ChipOwnerKey(chip) { signature ->
        synchronized(asked) { asked.add(signature) }
        person()
        signature
    }

    private fun begin(name: String, bytes: ByteArray = byteArrayOf(1, 2, 3)): CompletableFuture<Result<ByteArray>> {
        val f = CompletableFuture<Result<ByteArray>>()
        key.sign(bytes, name) { assertTrue("one answer", f.complete(it)) }
        return f
    }

    private fun sign(name: String, bytes: ByteArray = byteArrayOf(1, 2, 3)): Result<ByteArray> =
        begin(name, bytes).get(20, TimeUnit.SECONDS)

    private fun kind(r: Result<ByteArray>) = (r.exceptionOrNull() as ChipFailure).kind

    @Test
    fun makesKeysWithoutAsking() {
        val a = key.make()
        val b = key.make()
        assertTrue(a.name.matches(Regex("cbb\\.owner\\.[0-9a-f]{32}")))
        assertNotEquals(a.name, b.name)
        assertEquals(ChipOwnerKey.PUBLIC_KEY, a.publicKey.size)
        assertEquals(emptyList<Signature>(), asked)
    }

    @Test
    fun aKeyOfAnotherLengthIsNotKept() {
        chip.publicKey = 1952
        val e = assertThrows(ChipFailure::class.java) { key.make() }
        assertEquals(ChipFailure.Kind.UNSUPPORTED, e.kind)
        assertEquals(emptyList<String>(), chip.names())
    }

    @Test
    fun asksForEachSignature() {
        val k = key.make().name
        assertArrayEquals(byteArrayOf(1, 2, 3).copyOf(ChipOwnerKey.SIGNATURE), sign(k).getOrThrow())
        assertEquals(listOf(chip.begun), asked)
        sign(k).getOrThrow()
        assertEquals(2, asked.size)
        assertNotSame("a signature of its own", asked[0], asked[1])
        // Who says no to a new question has no signature by the earlier yes.
        person = { throw Authenticator.Cancelled("no") }
        assertEquals(ChipFailure.Kind.DECLINED, kind(sign(k)))
        assertEquals(3, asked.size)
        assertEquals(2, chip.signed)
    }

    /** A phone just unlocked lets no signature through. */
    @Test
    fun theScreenUnlockIsNoConfirmation() {
        val k = key.make().name
        chip.confirmed = true
        person = {}
        assertEquals(ChipFailure.Kind.FAILED, kind(sign(k)))
        assertEquals(1, asked.size)
        assertEquals(0, chip.signed)
    }

    @Test
    fun aConfirmationTheChipDoesNotTakeIsAFailure() {
        val k = key.make().name
        person = {}
        val r = sign(k)
        assertEquals(ChipFailure.Kind.FAILED, kind(r))
        assertTrue(r.exceptionOrNull()!!.cause!!.cause is UserNotAuthenticatedException)
        assertEquals("the person is asked once", 1, asked.size)
        assertEquals(0, chip.signed)
    }

    @Test
    fun aKeyThatIsGoneAsksNobody() {
        assertEquals(ChipFailure.Kind.LOST, kind(sign(ChipOwnerKey.PREFIX + "none")))
        val k = key.make().name
        chip.refusal = KeyPermanentlyInvalidatedException()
        assertEquals(ChipFailure.Kind.LOST, kind(sign(k)))
        // The Keystore names a key it lost; a key it fails to load may be there.
        chip.refusal = UnrecoverableKeyException("Failed to parse the X.509 certificate")
        assertEquals(ChipFailure.Kind.FAILED, kind(sign(k)))
        assertEquals(emptyList<Signature>(), asked)
    }

    /** A chip that cannot is told from one that did not this time; both say what the system said. */
    @Test
    fun saysWhyThereIsNoKey() {
        for ((e, kind) in listOf(
            NoSuchAlgorithmException("no such algorithm: ML-DSA-87") to ChipFailure.Kind.UNSUPPORTED,
            ProviderException("generation", keystoreError(NO_SUCH_ALGORITHM)) to ChipFailure.Kind.UNSUPPORTED,
            ProviderException("generation", keystoreError(HARDWARE_SILENT)) to ChipFailure.Kind.FAILED,
            UnrecoverableKeyException("load").initCause(keystoreError(HARDWARE_SILENT)) as Exception to ChipFailure.Kind.FAILED,
            InvalidKeyException("busy") to ChipFailure.Kind.FAILED,
        )) {
            chip.refusal = e
            val f = assertThrows(ChipFailure::class.java) { key.make() }
            assertEquals("$e", kind, f.kind)
            assertEquals(e, f.cause)
            assertTrue(f.message!!, f.message!!.startsWith("${e.javaClass.name}: ${e.message}"))
        }
        chip.refusal = ProviderException("generation", keystoreError(HARDWARE_SILENT))
        val f = assertThrows(ChipFailure::class.java) { key.make() }
        assertTrue(f.message!!, f.message!!.contains(", because of android.security.KeyStoreException ${KeyStoreException.ERROR_KEYMINT_FAILURE}: "))
    }

    @Test
    fun aFailureInTheChipForgetsTheConfirmation() {
        val k = key.make().name
        chip.atSigning = SignatureException("x", keystoreError(HARDWARE_SILENT))
        assertEquals(ChipFailure.Kind.FAILED, kind(sign(k)))
        chip.atSigning = null
        person = {}
        assertEquals("the next signature needs a yes of its own", ChipFailure.Kind.FAILED, kind(sign(k)))
        person = { chip.confirmed = true }
        chip.signature = 4595
        assertEquals(ChipFailure.Kind.UNSUPPORTED, kind(sign(k)))
    }

    @Test
    fun signsUpTo64KiB() {
        val k = key.make().name
        sign(k, ByteArray(ChipOwnerKey.MOST)).getOrThrow()
        assertEquals(ChipFailure.Kind.FAILED, kind(sign(k, ByteArray(ChipOwnerKey.MOST + 1))))
        assertEquals(1, chip.signed)
    }

    @Test
    fun cancelTakesTheQuestionAway() {
        val k = key.make().name
        val shown = CountDownLatch(1)
        val gone = CountDownLatch(1)
        person = {
            shown.countDown()
            try {
                CountDownLatch(1).await()
            } catch (e: InterruptedException) {
                gone.countDown()
                // A person who confirmed at that very moment.
                chip.confirmed = true
            }
        }
        val waits = begin(k)
        assertTrue(shown.await(20, TimeUnit.SECONDS))
        assertEquals("one at a time", ChipFailure.Kind.FAILED, kind(sign(k)))
        key.cancel()
        assertEquals(ChipFailure.Kind.DECLINED, kind(waits.get(0, TimeUnit.SECONDS)))
        assertTrue("the question is gone", gone.await(20, TimeUnit.SECONDS))
        // The late confirmation serves nothing: the next signature asks.
        person = {}
        assertEquals(ChipFailure.Kind.FAILED, kind(sign(k)))
        assertEquals(0, chip.signed)
        person = { chip.confirmed = true }
        sign(k).getOrThrow()
        assertEquals(3, asked.size)
        assertEquals(1, chip.signed)
        key.cancel()
    }

    @Test
    fun deletesOnlyOwnerKeys() {
        val (a, b, c) = List(3) { key.make().name }
        chip.keys[Keys.MEMBER] = ByteArray(1)
        key.forget(a)
        key.forget(a)
        assertThrows(IllegalArgumentException::class.java) { key.forget(Keys.MEMBER) }
        key.keepOnly(listOf(c, "cbb.owner.unknown"))
        assertEquals(setOf(c, Keys.MEMBER), chip.keys.keys)
        assertFalse(b in chip.keys)
    }
}
