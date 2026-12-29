// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.KeyguardManager
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.security.KeyStoreException
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyInfo
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import java.security.KeyFactory
import java.security.KeyPairGenerator
import java.security.KeyStore
import java.security.NoSuchAlgorithmException
import java.security.PrivateKey
import java.security.SecureRandom
import java.security.Signature
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.Future

/** Why the chip gave no key or no signature. */
class ChipFailure(val kind: Kind, cause: Throwable) : Exception(why(cause), cause) {
    enum class Kind {
        /** The person did not confirm, or the app took the question away. */
        DECLINED,

        /** The chip does not have this key any more. */
        LOST,

        /** This chip makes no such keys or signatures; trying again is no use. */
        UNSUPPORTED,

        /** It did not work this time. */
        FAILED,
    }

    companion object {
        /**
         * What the system said, from the outermost error to the first: the
         * type, the Keystore's code and the text of each, for the log and for
         * the app to show in debug mode.
         */
        private fun why(e: Throwable): String = chain(e).joinToString(", because of ") {
            val code = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU && it is KeyStoreException) " ${it.numericErrorCode}" else ""
            "${it.javaClass.name}$code: ${it.message}"
        }
    }
}

/** An error and its causes, a few at most: they may go round in a circle. */
private fun chain(e: Throwable): Sequence<Throwable> = generateSequence(e) { it.cause }.take(8)

/** The Keystore, or a stand-in for it in the tests. */
interface OwnerChip {
    /** Makes a key under name, without asking the person; returns its public key. */
    fun make(name: String): ByteArray

    /** Readies one signature with the key under name, which the person then has to confirm. */
    fun signer(name: String): Signature

    /** The names of all keys whose name begins with [ChipOwnerKey.PREFIX]. */
    fun names(): List<String>

    fun remove(name: String)
}

/**
 * Makes owner keys of a group in the phone's chip, which never lets them out,
 * and signs with them after the person confirmed. [confirm] asks them for the
 * one signature it is given, and returns that signature, which the Keystore
 * lets through then; it waits for them off the main thread, and throws
 * Authenticator.Cancelled. One signature is made at a time.
 */
class ChipOwnerKey(
    private val chip: OwnerChip,
    private val worker: ExecutorService = Executors.newSingleThreadExecutor { Thread(it, "cbb-owner-key").apply { isDaemon = true } },
    private val confirm: (signature: Signature) -> Signature,
) {
    /** A new key: the name that the Keystore keeps it under, and its public key. */
    class Made(val name: String, val publicKey: ByteArray)

    private class Request(val answer: (Result<ByteArray>) -> Unit) {
        var work: Future<*>? = null
    }

    private val lock = Any()
    private var going: Request? = null

    /** Makes a key. The person is not asked. */
    fun make(): Made {
        val name = PREFIX + ByteArray(16).also(SecureRandom()::nextBytes).joinToString("") { "%02x".format(it) }
        val key = told { chip.make(name) }
        if (key.size != PUBLIC_KEY) {
            chip.remove(name)
            throw own(ChipFailure.Kind.UNSUPPORTED, "a public key of ${key.size} bytes")
        }
        return Made(name, key)
    }

    /**
     * Signs bytes as they are with the key under name, and answers exactly
     * once, on any thread, with the signature or a ChipFailure.
     */
    fun sign(bytes: ByteArray, name: String, answer: (Result<ByteArray>) -> Unit) {
        val request = Request(answer)
        val refusal = synchronized(lock) {
            when {
                bytes.size > MOST -> "${bytes.size} bytes to sign, more than $MOST"
                going != null -> "another signature waits for the person"
                else -> {
                    going = request
                    request.work = worker.submit { finish(request, runCatching { told { signature(request, bytes, name) } }) }
                    null
                }
            }
        }
        if (refusal != null) answer(Result.failure(own(ChipFailure.Kind.FAILED, refusal)))
    }

    /**
     * Takes the question from the screen: the signature that waits is
     * answered with DECLINED, whatever the chip says later.
     */
    fun cancel() {
        val request = synchronized(lock) { going } ?: return
        finish(request, Result.failure(ChipFailure(ChipFailure.Kind.DECLINED, Authenticator.Cancelled("the app took the question away"))))
        // It interrupts confirm, which closes its prompt.
        request.work?.cancel(true)
    }

    /** Deletes the key under name; nothing when there is none. */
    fun forget(name: String) {
        require(name.startsWith(PREFIX)) { "$name is no owner key" }
        told { chip.remove(name) }
    }

    /**
     * Deletes every owner key but those under names, such as one whose group
     * was never finished. Not while a key is being made, whose name the caller
     * does not know yet.
     */
    fun keepOnly(names: Collection<String>) = told {
        for (n in chip.names()) if (n.startsWith(PREFIX) && n !in names) chip.remove(n)
    }

    private fun signature(request: Request, bytes: ByteArray, name: String): ByteArray {
        // A key that is gone is told here, before the person is asked for it.
        val confirmed = confirm(chip.signer(name))
        synchronized(lock) {
            if (going !== request) throw Authenticator.Cancelled("the app took the question away")
        }
        confirmed.update(bytes)
        val signature = confirmed.sign()
        if (signature.size != SIGNATURE) throw own(ChipFailure.Kind.UNSUPPORTED, "a signature of ${signature.size} bytes")
        return signature
    }

    /** Answers request, unless it was answered. */
    private fun finish(request: Request, result: Result<ByteArray>) {
        synchronized(lock) {
            if (going !== request) return
            going = null
        }
        request.answer(result)
    }

    companion object {
        /** The names of the owner keys in the Keystore begin with it. */
        const val PREFIX = "cbb.owner."

        /** The lengths of ML-DSA-87 (FIPS 204, table 2). */
        const val PUBLIC_KEY = 2592
        const val SIGNATURE = 4627

        /** The most bytes to sign. */
        const val MOST = 64 shl 10

        private fun own(kind: ChipFailure.Kind, message: String) = ChipFailure(kind, IllegalStateException(message))

        /** Runs block; tells what its error means. */
        private fun <T> told(block: () -> T): T = try {
            block()
        } catch (e: ChipFailure) {
            throw e
        } catch (e: Exception) {
            throw ChipFailure(meaning(e), e)
        }

        internal fun meaning(e: Exception): ChipFailure.Kind = when {
            e is Authenticator.Cancelled -> ChipFailure.Kind.DECLINED
            // The screen lock was removed.
            e is KeyPermanentlyInvalidatedException -> ChipFailure.Kind.LOST
            // An Android without these keys, and a chip that says so itself.
            e is NoSuchAlgorithmException || chain(e).any(::unimplemented) -> ChipFailure.Kind.UNSUPPORTED
            else -> ChipFailure.Kind.FAILED
        }

        private fun unimplemented(e: Throwable) = Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            e is KeyStoreException && e.numericErrorCode == KeyStoreException.ERROR_UNIMPLEMENTED
    }
}

/**
 * The Android Keystore, with keys of ML-DSA-87: in StrongBox where it makes
 * them, else in the TEE. Both sign the pure form of FIPS 204 with an empty
 * context, as the bus checks it.
 */
class KeystoreOwnerChip(
    private val context: Context,
    /** KeyMint 5 is the first to know ML-DSA. */
    private val knows: Boolean = context.packageManager.hasSystemFeature(PackageManager.FEATURE_HARDWARE_KEYSTORE, KEYMINT_5),
) : OwnerChip {
    private fun store(): KeyStore = KeyStore.getInstance(PROVIDER).apply { load(null) }

    override fun make(name: String): ByteArray {
        // The Keystore says it with an error that reads as a wrong setting.
        if (!context.getSystemService(KeyguardManager::class.java).isDeviceSecure) throw Keys.NoScreenLock()
        try {
            val strongBox = context.packageManager.hasSystemFeature(PackageManager.FEATURE_STRONGBOX_KEYSTORE) && try {
                generate(name, strongBox = true)
                true
            } catch (e: Exception) {
                // StrongBox may lack these keys, whatever it calls that, or be busy: the TEE then.
                false
            }
            if (!strongBox) generate(name, strongBox = false)
        } catch (e: Exception) {
            // An older KeyMint may refuse with any error.
            if (knows) throw e
            throw ChipFailure(ChipFailure.Kind.UNSUPPORTED, e)
        }
        try {
            val s = store()
            if (!inHardware(s.getKey(name, null) as PrivateKey)) {
                throw ChipFailure(ChipFailure.Kind.UNSUPPORTED, IllegalStateException("the Keystore keeps these keys in software"))
            }
            return publicKey(s.getCertificate(name).publicKey.encoded)
        } catch (e: Exception) {
            remove(name)
            throw e
        }
    }

    private fun generate(name: String, strongBox: Boolean) {
        val spec = KeyGenParameterSpec.Builder(name, KeyProperties.PURPOSE_SIGN)
            // ML-DSA hashes itself.
            .setDigests(KeyProperties.DIGEST_NONE)
            .setIsStrongBoxBacked(strongBox)
            // An Android older than this one has no ML-DSA either.
            .apply { if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) Keys.asksForEach(this) }
            .build()
        KeyPairGenerator.getInstance(ALGORITHM, PROVIDER).apply { initialize(spec) }.generateKeyPair()
    }

    private fun info(key: PrivateKey): KeyInfo = KeyFactory.getInstance(ALGORITHM, PROVIDER).getKeySpec(key, KeyInfo::class.java)

    private fun inHardware(key: PrivateKey): Boolean {
        val info = info(key)
        return Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
            (info.securityLevel == KeyProperties.SECURITY_LEVEL_STRONGBOX || info.securityLevel == KeyProperties.SECURITY_LEVEL_TRUSTED_ENVIRONMENT)
    }

    override fun signer(name: String): Signature {
        val key = store().getKey(name, null) as? PrivateKey
            ?: throw ChipFailure(ChipFailure.Kind.LOST, IllegalStateException("the Keystore has no key $name"))
        if (Keys.asksForATime(info(key))) throw ChipFailure(ChipFailure.Kind.LOST, Keys.OldKey())
        return Signature.getInstance(ALGORITHM).apply { initSign(key) }
    }

    override fun names(): List<String> = store().aliases().toList().filter { it.startsWith(ChipOwnerKey.PREFIX) }

    override fun remove(name: String) = Keys.remove(name)

    companion object {
        private const val PROVIDER = "AndroidKeyStore"

        /** KeyProperties.KEY_ALGORITHM_ML_DSA_87, which only the newest Android has. */
        private const val ALGORITHM = "ML-DSA-87"

        /** The version of FEATURE_HARDWARE_KEYSTORE with KeyMint 5. */
        private const val KEYMINT_5 = 500

        /** What precedes the public key in its SubjectPublicKeyInfo (RFC 9881): the lengths and id-ml-dsa-87. */
        private val HEAD = byteArrayOf(
            0x30, 0x82.toByte(), 0x0A, 0x32,
            0x30, 0x0B, 0x06, 0x09, 0x60, 0x86.toByte(), 0x48, 0x01, 0x65, 0x03, 0x04, 0x03, 0x13,
            0x03, 0x82.toByte(), 0x0A, 0x21, 0x00,
        )

        /** The bare public key of the certificate's one, which has to be of ML-DSA-87. */
        internal fun publicKey(info: ByteArray): ByteArray {
            if (info.size == HEAD.size + ChipOwnerKey.PUBLIC_KEY && info.copyOf(HEAD.size).contentEquals(HEAD)) {
                return info.copyOfRange(HEAD.size, info.size)
            }
            throw ChipFailure(ChipFailure.Kind.UNSUPPORTED, IllegalStateException("the public key is not of $ALGORITHM (${info.size} bytes)"))
        }
    }
}
