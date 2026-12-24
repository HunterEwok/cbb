// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.KeyguardManager
import android.content.Context
import android.content.pm.PackageManager
import android.hardware.biometrics.BiometricManager
import android.os.Build
import android.os.SystemClock
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyInfo
import android.security.keystore.KeyProperties
import android.security.keystore.UserNotAuthenticatedException
import android.security.keystore.StrongBoxUnavailableException
import cbb.api.v1.Error
import tools.cbb.kit.Attestation
import tools.cbb.kit.CertificateSigner
import tools.cbb.kit.Engine
import java.security.KeyFactory
import java.security.KeyPairGenerator
import java.security.KeyStore
import java.security.PrivateKey
import java.security.ProviderException
import java.security.Signature
import java.security.spec.ECGenParameterSpec
import java.util.Base64
import java.util.concurrent.atomic.AtomicBoolean
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.SecretKeyFactory

/**
 * The phone's keys in the Android Keystore, which never lets them out: in
 * StrongBox where the phone has it, else in the TEE.
 *
 * - The member key signs the TLS handshakes with the computers; it needs no
 *   unlock, so the phone syncs in the background.
 * - The key of the main device, which the keys of the group owner are
 *   sealed to ([OwnerKey]), and the admin key (a phone the root made an
 *   admin), which signs records, need the fingerprint, the face or the
 *   screen lock first ([Authenticator]).
 *
 * - The keys for the servers of each period (docs/protocol.md, section
 *   18), the server key and on the root the period key, sign in the
 *   background like the member key ([PhoneKeys]).
 *
 * Each key is made with an attestation challenge ([Attestation.challenge]),
 * so its certificate chain from the Keystore can prove later where it lives
 * ([evidence]).
 */
object Keys {
    const val MEMBER = "cbb.member"

    /** The main device's: an AES key ([OwnerKey]). */
    const val ROOT = "cbb.ca"
    const val ADMIN = "cbb.admin"

    private const val PROVIDER = "AndroidKeyStore"

    /** The throwaway key that tells whether the Keystore is in hardware (guardsLikeAPhone). */
    private const val PROBE = "cbb.probe"

    /** The phone has no screen lock, which the root and admin keys need. */
    class NoScreenLock : Exception("set a screen lock first: the group's keys need it")

    /** Android 10 has no fingerprint or face enrolled, which its root and admin keys need. */
    class NoBiometric : Exception("add a fingerprint or face first: on Android 10 the group's keys need one")

    /**
     * The root or admin key was made by an earlier version of the app, for
     * another time after an authentication than KEEP_SECONDS; the Keystore
     * keeps what a key was made with, so the phone sets the group up again.
     */
    class OldKey : Exception("this group key was made by an earlier version of the app")

    private fun store(): KeyStore = KeyStore.getInstance(PROVIDER).apply { load(null) }

    /** The signer of the key under alias, or null when there is none. */
    fun load(alias: String): KeystoreSigner? {
        val entry = store().getEntry(alias, null) as? KeyStore.PrivateKeyEntry ?: return null
        return KeystoreSigner(entry.privateKey, entry.certificate.publicKey.encoded)
    }

    /** The signer of the key under alias, made now when there is none. */
    fun loadOrCreate(context: Context, alias: String, groupTag: String = ""): KeystoreSigner =
        load(alias) ?: create(context, alias, groupTag)

    /**
     * The signer of the admin key under alias, made now when there
     * is none, which asks the user through authorize: once for KEEP_SECONDS
     * for a key made so, or for each signature for one an earlier version
     * made. A key made without authentication (a debug build on a phone
     * without a screen lock) signs without asking in a debug build only: a
     * release build of the same signature installed over it does not sign
     * with it and throws OldKey, so the phone sets the group up again. Throws
     * OldKey for a key made for another time, too.
     */
    fun loadOrCreateAuthorized(context: Context, alias: String, groupTag: String = "", authorize: (Signature?) -> Signature?): KeystoreSigner {
        val k = loadOrCreate(context, alias, groupTag)
        val info = info(k)
        if (!info.isUserAuthenticationRequired) {
            if (isDebuggable(context)) return k
            throw OldKey()
        }
        if (isOld(info)) throw OldKey()
        return KeystoreSigner(k.privateKey, k.publicKeyDER, authorize, timed = info.userAuthenticationValidityDurationSeconds > 0)
    }

    /** The signer of the key under alias, or null when there is none or an earlier version made it (OldKey). */
    fun loadCurrent(alias: String): KeystoreSigner? = load(alias)?.takeUnless { isOld(info(it)) }

    private fun info(k: KeystoreSigner): KeyInfo =
        KeyFactory.getInstance(k.privateKey.algorithm, PROVIDER).getKeySpec(k.privateKey, KeyInfo::class.java)

    /**
     * How long one authentication lets the admin key sign: the group's
     * changes for 30 seconds take one fingerprint, face or screen lock, as
     * on every device (docs/design.md, "Confirming admin actions"). The
     * Keystore keeps the time a key was made with: an admin key made
     * before keeps its own. So do the uses of the owner's key.
     */
    const val KEEP_SECONDS = 30

    /**
     * A key for another time after an authentication than KEEP_SECONDS;
     * one for each signature (an admin key from an earlier version) has 0 (Android 11 on) or -1 (Android 10) and signs,
     * asking each time.
     */
    private fun isOld(info: KeyInfo): Boolean =
        info.isUserAuthenticationRequired && info.userAuthenticationValidityDurationSeconds > 0 &&
            info.userAuthenticationValidityDurationSeconds != KEEP_SECONDS

    /**
     * What proves where the key under alias lives: the Keystore's chain
     * for it, leaf first, and the salt and group tag of its challenge. A
     * key on a phone whose Keystore could not attest it has none.
     */
    class Evidence(val chain: List<ByteArray>, val salt: ByteArray, val groupTag: String)

    fun evidence(context: Context, alias: String): Evidence? {
        val chain = store().getCertificateChain(alias)?.map { it.encoded } ?: return null
        // A key made without a challenge has only its self-signed certificate.
        if (chain.size < 2) return null
        val p = prefs(context)
        val salt = p.getString("salt.$alias", null)?.let { Base64.getDecoder().decode(it) } ?: return null
        return Evidence(chain, salt, p.getString("tag.$alias", "")!!)
    }

    private fun prefs(context: Context) = context.applicationContext.getSharedPreferences("keys", Context.MODE_PRIVATE)

    /**
     * Makes a P-256 key under alias, replacing one that was there. The
     * admin key needs the user's authentication; a debug build on a
     * device without a screen lock, such as a fresh emulator, makes it
     * without, so the app can be tried there.
     *
     * groupTag is the group the key is made in, when there is one already
     * (an admin key made for the group the phone is joining). The admin
     * key's challenge also binds the member key, which is made first when
     * there is none.
     */
    fun create(context: Context, alias: String, groupTag: String = ""): KeystoreSigner {
        val auth = alias != MEMBER
        if (auth && !context.getSystemService(KeyguardManager::class.java).isDeviceSecure && !isDebuggable(context)) throw NoScreenLock()
        val secure = auth && context.getSystemService(KeyguardManager::class.java).isDeviceSecure
        if (secure && Build.VERSION.SDK_INT < Build.VERSION_CODES.R && !hasBiometric(context)) throw NoBiometric()
        val member = if (alias == MEMBER) ByteArray(0) else loadOrCreate(context, MEMBER).publicKeyDER
        remove(alias)
        val salt = Attestation.newSalt()
        val challenge = Attestation.challenge(groupTag, member, salt)
        prefs(context).edit()
            .putString("salt.$alias", Base64.getEncoder().encodeToString(salt))
            .putString("tag.$alias", groupTag)
            .commit()
        val strongBox = context.packageManager.hasSystemFeature(PackageManager.FEATURE_STRONGBOX_KEYSTORE)
        if (strongBox) {
            try {
                return generate(alias, secure, strongBox = true, challenge)
            } catch (e: StrongBoxUnavailableException) {
                // Some StrongBox chips lack P-256 or are busy: the TEE then.
            }
        }
        return try {
            generate(alias, secure, strongBox = false, challenge)
        } catch (e: ProviderException) {
            // A Keystore that cannot attest now (no attestation key
            // provisioned yet, as after a factory reset offline) still
            // makes the key, which then has no evidence.
            generate(alias, secure, strongBox = false, challenge = null)
        }
    }

    private fun generate(alias: String, auth: Boolean, strongBox: Boolean, challenge: ByteArray?): KeystoreSigner {
        val spec = KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_SIGN)
            .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
            // The core signs the TLS handshake over a digest it computed, which needs NONE.
            .setDigests(KeyProperties.DIGEST_SHA256, KeyProperties.DIGEST_NONE)
            .setIsStrongBoxBacked(strongBox)
            .apply { if (challenge != null) setAttestationChallenge(challenge) }
            .apply { if (auth) authenticate(this) }
            .build()
        val kpg = KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, PROVIDER)
        kpg.initialize(spec)
        val kp = kpg.generateKeyPair()
        return KeystoreSigner(kp.private, kp.public.encoded)
    }

    /**
     * Throws when this device may not own a group (docs/bus-owner.md, "On a
     * phone"): without a screen lock, or with keys in software alone. A debug
     * build may, for the emulator. Changes nothing.
     */
    fun checkOwner(context: Context) {
        if (isDebuggable(context)) return
        if (!isSecure(context)) throw NoScreenLock()
        if (keyInHardware() == false) {
            val m = "This device keeps its keys in a file, so it cannot make a group."
            throw Engine.Failure(Error(kind = Error.Kind.REFUSED, code = "group/keys", message = m, details = "the Keystore keeps its keys in software"))
        }
    }

    private fun isSecure(context: Context) = context.getSystemService(KeyguardManager::class.java).isDeviceSecure

    /**
     * Makes the key that the keys of the group owner are sealed to, for a new
     * group or one that moves here; one left from an earlier group goes, so
     * only the engine asks for it (LiveGroup.Host.ownerKey), once it knows
     * that no group of this phone needs that one. The key of a debug build on
     * a phone without a screen lock asks nobody.
     */
    fun makeOwner(context: Context) {
        checkOwner(context)
        val secure = isSecure(context)
        remove(ROOT)
        if (context.packageManager.hasSystemFeature(PackageManager.FEATURE_STRONGBOX_KEYSTORE)) {
            try {
                return generateOwner(secure, strongBox = true)
            } catch (e: StrongBoxUnavailableException) {
                // StrongBox is busy or lacks AES-256: the TEE then.
            }
        }
        generateOwner(secure, strongBox = false)
    }

    private fun generateOwner(auth: Boolean, strongBox: Boolean) {
        val spec = KeyGenParameterSpec.Builder(ROOT, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .setIsStrongBoxBacked(strongBox)
            .apply { if (auth) authenticate(this) }
            .build()
        KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, PROVIDER).apply { init(spec) }.generateKey()
    }

    /**
     * The key makeOwner made, which asks the user through authorize; null
     * when the Keystore has none. A release build does not use a key that
     * asks nobody, which a debug build made (OldKey).
     */
    fun owner(context: Context, authorize: () -> Unit): OwnerKey? {
        val key = store().getKey(ROOT, null) as? SecretKey ?: return null
        val info = SecretKeyFactory.getInstance(key.algorithm, PROVIDER).getKeySpec(key, KeyInfo::class.java) as KeyInfo
        if (!info.isUserAuthenticationRequired && !isDebuggable(context)) throw OldKey()
        return OwnerKey(key, authorize.takeIf { info.isUserAuthenticationRequired })
    }

    /**
     * Makes the key serve for KEEP_SECONDS after the fingerprint, the face
     * or the screen lock. A fingerprint or face added later keeps the key:
     * whoever adds one passed the screen lock, which the key takes anyway.
     * A removed screen lock takes the key with it.
     */
    @Suppress("DEPRECATION")
    private fun authenticate(b: KeyGenParameterSpec.Builder) {
        b.setUserAuthenticationRequired(true)
        b.setInvalidatedByBiometricEnrollment(false)
        // Never on a locked phone, whatever authentication came before.
        b.setUnlockedDeviceRequired(true)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            b.setUserAuthenticationParameters(KEEP_SECONDS, KeyProperties.AUTH_BIOMETRIC_STRONG or KeyProperties.AUTH_DEVICE_CREDENTIAL)
        } else {
            // Android 10: any authentication of the user, the screen lock too.
            b.setUserAuthenticationValidityDurationSeconds(KEEP_SECONDS)
        }
    }

    fun remove(alias: String) {
        val s = store()
        if (s.containsAlias(alias)) s.deleteEntry(alias)
    }

    /** The prefix of the keys for the servers, one per kind and period, of an old group. */
    private const val PERIOD = "cbb.period."

    /** Drops the keys for the servers that a phone of an old group made. */
    fun clearPeriodKeys() {
        val s = store()
        for (a in s.aliases().toList()) if (a.startsWith(PERIOD)) s.deleteEntry(a)
    }

    @Suppress("DEPRECATION")
    /**
     * Whether this device guards its keys as a phone does (docs/apps.md,
     * "Big screens"): its keys in secure hardware (StrongBox or the TEE) and
     * a strong fingerprint or face sensor, enrolled or not yet. One rule for
     * phones and tablets alike: such a device gets the phone's set; another
     * one the computer's, and the app warns before it becomes the group's
     * main device. Null when the Keystore cannot tell, which says nothing
     * either way.
     */
    fun guardsLikeAPhone(context: Context): Boolean? = keyInHardware()?.let { it && strongBiometric(context) }

    /**
     * Whether the Keystore keeps keys in secure hardware: the member key
     * where there is one, else a throwaway key made and removed at once,
     * which leaves the member key to be made with its group's challenge.
     */
    private fun keyInHardware(): Boolean? = try {
        val k = load(MEMBER) ?: generate(PROBE, auth = false, strongBox = false, challenge = null)
        val i = try {
            info(k)
        } finally {
            remove(PROBE)
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            i.securityLevel == KeyProperties.SECURITY_LEVEL_TRUSTED_ENVIRONMENT || i.securityLevel == KeyProperties.SECURITY_LEVEL_STRONGBOX
        } else {
            @Suppress("DEPRECATION")
            i.isInsideSecureHardware
        }
    } catch (e: Exception) {
        null
    }

    private fun strongBiometric(context: Context): Boolean {
        val m = context.getSystemService(BiometricManager::class.java) ?: return false
        val r = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            m.canAuthenticate(BiometricManager.Authenticators.BIOMETRIC_STRONG)
        } else {
            @Suppress("DEPRECATION")
            m.canAuthenticate()
        }
        return r == BiometricManager.BIOMETRIC_SUCCESS || r == BiometricManager.BIOMETRIC_ERROR_NONE_ENROLLED
    }

    // Only on Android 10 (see the caller), whose BiometricManager has only
    // canAuthenticate(); canAuthenticate(authenticators) comes in Android 11.
    @Suppress("DEPRECATION")
    private fun hasBiometric(context: Context): Boolean =
        context.getSystemService(BiometricManager::class.java).canAuthenticate() == BiometricManager.BIOMETRIC_SUCCESS

    private fun isDebuggable(context: Context): Boolean =
        context.applicationInfo.flags and android.content.pm.ApplicationInfo.FLAG_DEBUGGABLE != 0
}

/**
 * A Keystore key as a CertificateSigner, and as the private key of the
 * phone's TLS identity. With authorize, the user allows the signatures
 * first (Keys.loadOrCreateAuthorized): for a timed key, authorize(null)
 * asks once when the Keystore wants it, for Keys.KEEP_SECONDS; for a key of
 * an earlier version each signature goes to the user, who gives back the
 * Signature that may sign.
 */
class KeystoreSigner(
    val privateKey: PrivateKey,
    override val publicKeyDER: ByteArray,
    private val authorize: ((Signature?) -> Signature?)? = null,
    private val timed: Boolean = false,
) : CertificateSigner {
    /** A Signature of the algorithm, ready to sign, after the user allowed it where the key asks. */
    private fun ready(algorithm: String): Signature {
        val s = Signature.getInstance(algorithm)
        val authorize = authorize ?: return s.apply { initSign(privateKey) }
        if (!timed) return authorize(s.apply { initSign(privateKey) }) ?: error("the prompt returned no signature")
        timed({ authorize(null) }) { s.initSign(privateKey) }
        return s
    }

    companion object {
        /** The app's own KEEP_SECONDS after its prompt, for every timed key. */
        val window = KeepWindow(Keys.KEEP_SECONDS * 1000L)

        /**
         * Runs init, which readies a timed key, after the user confirmed.
         * The Keystore opens such a key after any authentication of the
         * user, the screen unlock too; the app asks itself once its window
         * is over, so that a phone handed over unlocked does nothing without
         * its owner.
         */
        internal fun timed(authorize: () -> Unit, init: () -> Unit) {
            fun ask() {
                authorize()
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
    }

    override fun signature(data: ByteArray): ByteArray = ready("SHA256withECDSA").run {
        update(data)
        sign()
    }

    /**
     * A signer for one signature that asks the user now rather than when
     * it signs: for a signature made where waiting for the user would hold
     * others up.
     */
    fun once(): CertificateSigner {
        val ready = ready("SHA256withECDSA")
        val used = AtomicBoolean(false)
        return object : CertificateSigner {
            override val publicKeyDER = this@KeystoreSigner.publicKeyDER

            override fun signature(data: ByteArray): ByteArray {
                check(used.compareAndSet(false, true)) { "a signer for one signature signed twice" }
                ready.update(data)
                return ready.sign()
            }
        }
    }

    /**
     * An ECDSA signature, ASN.1 DER, of a SHA-256 digest: what the Rust
     * core's signing callback asks for, as the member key signs the node's
     * TLS, and the root or admin key the
     * certificates and records the core issues. With authorize, the user
     * allows each signature first.
     */
    override fun signDigest(digest: ByteArray): ByteArray = ready("NONEwithECDSA").run {
        update(digest)
        sign()
    }
}

/**
 * The time after the app's own prompt within which a timed key signs
 * without asking again: from the prompt, for keepMs, on a clock that
 * never goes back (elapsedRealtime). Before the first prompt, after a
 * restart of the app too, it is closed.
 */
class KeepWindow(private val keepMs: Long) {
    @Volatile private var since: Long? = null

    fun isOpen(now: Long): Boolean = since?.let { now >= it && now - it < keepMs } ?: false

    fun opened(now: Long) {
        since = now
    }
}
