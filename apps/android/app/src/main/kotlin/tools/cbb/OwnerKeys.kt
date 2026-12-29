// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyInfo
import android.security.keystore.KeyProperties
import android.security.keystore.KeyProtection
import android.security.keystore.StrongBoxUnavailableException
import android.util.AtomicFile
import android.util.Log
import androidx.annotation.RequiresApi
import tools.cbb.kit.Engine
import java.io.File
import java.io.FileNotFoundException
import java.security.GeneralSecurityException
import java.security.KeyStore
import java.security.MessageDigest
import java.security.SecureRandom
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.SecretKeyFactory

/**
 * What the engine has the phone seal and open for the keys of the group owner
 * (docs/bus-owner.md, "On a phone"), and the keys of the Keystore that do it.
 *
 * On Android 10 one confirmation lets the key serve for a time; from Android 11
 * on the Keystore asks for each operation. A phone that went from the one to
 * the other has a key of the first kind, whose rules nobody can change. So the
 * first [open] there, confirmed as before, seals what it opened to a key of the
 * second kind. The engine still brings what the old key sealed, and [again]
 * keeps what stands for it. The old key goes only once the new one has opened
 * it, so whenever the phone stops, one of the two serves.
 *
 * One call at a time: another one waits while the person is asked.
 */
class OwnerKeys(private val context: Context, again: File) {
    /** The SHA-256 of what the old key sealed, and the same sealed by the new one. */
    private val again = AtomicFile(again)

    /**
     * Seals bytes to a new key, for a new group or one that moves here. A key
     * left from an earlier group goes, so only the engine asks for it, once it
     * knows that no group of this phone needs that one. The key of a debug
     * build on a phone without a screen lock asks nobody.
     *
     * The Keystore would ask the person for the sealing and again for each
     * opening. So the app draws the key, seals with it and gives it to the
     * Keystore, which never lets it out and only opens with it: sealing asks
     * nobody, as with a public key. What the key seals is in the app's memory
     * at that moment too, so the key tells nobody there more. On Android 10 the
     * Keystore makes the key, and one confirmation serves both. Android 11 takes
     * no key into StrongBox: a phone that has one makes the key there, and the
     * person is asked for the sealing too.
     */
    @Synchronized
    fun seal(bytes: ByteArray, confirm: Confirm): ByteArray = OwnerKey.used {
        Keys.checkOwner(context)
        forget()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) return@used sealAnew(Keys.ROOT, bytes, confirm)
        inStrongBoxOrTee { generate(Keys.ROOT, it) }
        checkNotNull(key(Keys.ROOT, confirm)) { "the Keystore has no key it just made" }.seal(bytes)
    }

    /** Opens what [seal] gave, after the person confirmed. */
    @Synchronized
    fun open(sealed: ByteArray, confirm: Confirm): ByteArray = OwnerKey.used {
        openAgain(sealed, confirm)?.let { return@used it }
        val key = key(Keys.ROOT, confirm) ?: throw Engine.OwnerKeyLost()
        val bytes = key.open(sealed)
        if (key.outdated && Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            try {
                again.delete()
                keep(sealed, sealAnew(Keys.ROOT_AGAIN, bytes, confirm))
                Log.i(TAG, "the keys of the group owner are sealed to a key that asks for each operation")
            } catch (e: Exception) {
                // The old key serves on, and the next opening tries again.
                Log.w(TAG, "no key that asks for each operation yet", e)
            }
        }
        bytes
    }

    /** Deletes the keys, when no group of this phone needs them. */
    @Synchronized
    fun forget() {
        Keys.remove(Keys.ROOT)
        Keys.remove(Keys.ROOT_AGAIN)
        again.delete()
    }

    /**
     * Opens with the key that took the place of the old one, which goes then;
     * null when there is none, or when it fails while the old one is still there.
     */
    private fun openAgain(sealed: ByteArray, confirm: Confirm): ByteArray? {
        val instead = kept(sealed) ?: return null
        val bytes = try {
            key(Keys.ROOT_AGAIN, confirm)?.open(instead) ?: return null
        } catch (e: Authenticator.Cancelled) {
            throw e
        } catch (e: Exception) {
            if (!Keys.store().containsAlias(Keys.ROOT)) throw e
            Log.w(TAG, "the new key did not open, so the old one does", e)
            return null
        }
        // It goes the next time when not now.
        runCatching { Keys.remove(Keys.ROOT) }.onFailure { Log.w(TAG, "removing the old key", it) }
        return bytes
    }

    private fun kept(sealed: ByteArray): ByteArray? {
        val all = try {
            again.readFully()
        } catch (e: FileNotFoundException) {
            return null
        }
        val of = MessageDigest.getInstance("SHA-256").digest(sealed)
        if (all.size <= of.size || !all.copyOf(of.size).contentEquals(of)) return null
        return all.copyOfRange(of.size, all.size)
    }

    private fun keep(sealed: ByteArray, instead: ByteArray) {
        again.baseFile.parentFile?.mkdirs()
        val out = again.startWrite()
        try {
            out.write(MessageDigest.getInstance("SHA-256").digest(sealed) + instead)
            again.finishWrite(out)
        } catch (e: Exception) {
            again.failWrite(out)
            throw e
        }
    }

    /**
     * The key under alias, which asks the user through confirm; null when the
     * Keystore has none. A release build does not use a key that asks nobody,
     * which a debug build made ([Keys.OldKey]).
     */
    private fun key(alias: String, confirm: Confirm): OwnerKey? {
        val key = Keys.store().getKey(alias, null) as? SecretKey ?: return null
        val info = SecretKeyFactory.getInstance(key.algorithm, Keys.PROVIDER).getKeySpec(key, KeyInfo::class.java) as KeyInfo
        if (!info.isUserAuthenticationRequired && !Keys.isDebuggable(context)) throw Keys.OldKey()
        return OwnerKey(key, outdated = Keys.asksForATime(info), confirm.takeIf { info.isUserAuthenticationRequired })
    }

    /** Seals bytes to a key that asks for each operation, under alias in place of one there. */
    @RequiresApi(Build.VERSION_CODES.R)
    private fun sealAnew(alias: String, bytes: ByteArray, confirm: Confirm): ByteArray {
        Keys.remove(alias)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) return sealGiven(bytes) { inStrongBoxOrTee { strongBox -> give(alias, it) { setIsStrongBoxBacked(strongBox) } } }
        if (hasStrongBox()) {
            try {
                generate(alias, strongBox = true)
                return checkNotNull(key(alias, confirm)) { "the Keystore has no key it just made" }.seal(bytes)
            } catch (e: StrongBoxUnavailableException) {
                Log.i(TAG, "StrongBox makes no key of the main device, so the TEE does", e)
            }
        }
        return sealGiven(bytes) { give(alias, it) {} }
    }

    /** Seals bytes with a key that the app draws, and has give hand it to the Keystore. */
    private fun sealGiven(bytes: ByteArray, give: (SecretKey) -> Unit): ByteArray {
        val drawn = Drawn(ByteArray(KEY).also(SecureRandom()::nextBytes))
        try {
            give(drawn)
            return OwnerKey.seal(drawn, bytes)
        } finally {
            drawn.destroy()
        }
    }

    /** Gives key to the Keystore under alias, which only opens with it. */
    @RequiresApi(Build.VERSION_CODES.R)
    private fun give(alias: String, key: SecretKey, more: KeyProtection.Builder.() -> Unit) {
        val rules = KeyProtection.Builder(KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .apply { if (!Keys.asksNobody(context)) asksForEach(this) }
            .apply(more)
            .build()
        Keys.store().setEntry(alias, KeyStore.SecretKeyEntry(key), rules)
    }

    private fun hasStrongBox() = context.packageManager.hasSystemFeature(PackageManager.FEATURE_STRONGBOX_KEYSTORE)

    /** Runs make for StrongBox where the phone has it; when that is busy or lacks such keys, for the TEE. */
    private fun inStrongBoxOrTee(make: (strongBox: Boolean) -> Unit) {
        if (hasStrongBox()) {
            try {
                return make(true)
            } catch (e: GeneralSecurityException) {
                // The Keystore says it so of a key it is given,
                Log.i(TAG, "StrongBox takes no key of the main device, so the TEE does", e)
            } catch (e: StrongBoxUnavailableException) {
                // and so of one it makes.
                Log.i(TAG, "StrongBox makes no key of the main device, so the TEE does", e)
            }
        }
        make(false)
    }

    /** Has the Keystore make the key, on Android 10 and in the StrongBox of Android 11. */
    private fun generate(alias: String, strongBox: Boolean) {
        val spec = KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(KEY * 8)
            .setIsStrongBoxBacked(strongBox)
            .apply {
                when {
                    Keys.asksNobody(context) -> {}
                    Build.VERSION.SDK_INT >= Build.VERSION_CODES.R -> Keys.asksForEach(this)
                    else -> asksForATime(this)
                }
            }
            .build()
        KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, Keys.PROVIDER).apply { init(spec) }.generateKey()
    }

    /** The rules of [Keys.asksForEach], for a key that the Keystore is given. */
    @RequiresApi(Build.VERSION_CODES.R)
    private fun asksForEach(b: KeyProtection.Builder) {
        b.setUserAuthenticationRequired(true)
        b.setInvalidatedByBiometricEnrollment(false)
        b.setUnlockedDeviceRequired(true)
        b.setUserAuthenticationParameters(Keys.EACH_OPERATION, KeyProperties.AUTH_BIOMETRIC_STRONG or KeyProperties.AUTH_DEVICE_CREDENTIAL)
    }

    /**
     * The same on Android 10, for KEEP_SECONDS after any authentication of the
     * user, the screen lock too: it takes no screen lock for one operation.
     */
    @Suppress("DEPRECATION")
    private fun asksForATime(b: KeyGenParameterSpec.Builder) {
        b.setUserAuthenticationRequired(true)
        b.setInvalidatedByBiometricEnrollment(false)
        b.setUnlockedDeviceRequired(true)
        b.setUserAuthenticationValidityDurationSeconds(Keys.KEEP_SECONDS)
    }

    /** A key on its way to the Keystore, whose bytes are erased then. */
    private class Drawn(private val bytes: ByteArray) : SecretKey {
        override fun getAlgorithm(): String = KeyProperties.KEY_ALGORITHM_AES
        override fun getFormat() = "RAW"
        override fun getEncoded() = bytes.clone()
        override fun destroy() = bytes.fill(0)
    }

    companion object {
        private const val TAG = "cbb"

        /** The length of an AES-256 key. */
        private const val KEY = 32
    }
}
