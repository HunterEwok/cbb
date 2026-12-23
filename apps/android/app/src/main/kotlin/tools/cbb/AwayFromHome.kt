// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Log
import cbb.api.v1.Away
import java.io.File
import java.io.IOException
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Sync over the internet (docs/design.md, "Sync over the internet") as the
 * screens show it, from where the engine says it stands. A phone is no hub
 * (D-134).
 */
object AwayFromHome {
    /** What the screens show. */
    enum class Status { OFF, WAITING_FOR_HUB, AT_HOME, CONNECTING, CONNECTED }

    /**
     * Where it stands: off; waiting until the group has a hub; through the
     * hub; on the local network, where the member reaches the hub directly;
     * or on its way to the hub.
     */
    fun status(a: Away?, reached: (String) -> Boolean): Status {
        val hub = a?.hub?.id?.hex().orEmpty()
        return when {
            a == null || !a.on -> Status.OFF
            a.through != null -> Status.CONNECTED
            hub.isEmpty() -> Status.WAITING_FOR_HUB
            reached(hub) -> Status.AT_HOME
            else -> Status.CONNECTING
        }
    }
}

/**
 * A small file encrypted with an AES key in the Keystore, under alias,
 * that never leaves it and needs no unlock, so the phone syncs in the
 * background as on the local network.
 */
class SealedFile(private val file: File, private val alias: String) {
    /** The Keystore has no key for the file: the file is another phone's, or the phone's keys were erased. */
    class KeyGone(file: File) : IOException("the Keystore has no key for $file")

    /** The file's contents, or null when there is none. */
    fun read(): ByteArray? {
        if (!file.exists()) return null
        val b = file.readBytes()
        if (b.size < IV) return null
        val key = kept() ?: throw KeyGone(file)
        val c = Cipher.getInstance(CIPHER)
        c.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, b, 0, IV))
        return c.doFinal(b, IV, b.size - IV)
    }

    fun write(data: ByteArray) {
        val c = Cipher.getInstance(CIPHER)
        c.init(Cipher.ENCRYPT_MODE, key())
        val tmp = File(file.path + ".tmp")
        // The phone's first secret may come before its group's folder exists.
        file.parentFile?.mkdirs()
        tmp.writeBytes(c.iv + c.doFinal(data))
        if (!tmp.renameTo(file)) throw IOException("cannot replace $file")
    }

    /**
     * The 32 random bytes that the file keeps: new ones the first time, and
     * once the Keystore's key for them is gone, since nothing opens the file
     * then. A file that does not open for another reason stays.
     */
    fun secret(): ByteArray {
        val kept = try {
            read()
        } catch (x: KeyGone) {
            Log.e(TAG, "a new key takes the place of the lost one", x)
            null
        }
        return kept?.takeIf { it.size == SECRET } ?: ByteArray(SECRET).also {
            SecureRandom().nextBytes(it)
            write(it)
        }
    }

    /** Deletes the file and its key. */
    fun delete() {
        file.delete()
        val ks = KeyStore.getInstance(PROVIDER).apply { load(null) }
        if (ks.containsAlias(alias)) ks.deleteEntry(alias)
    }

    /** The file's key, or null when the Keystore has none. */
    private fun kept(): SecretKey? =
        KeyStore.getInstance(PROVIDER).apply { load(null) }.getKey(alias, null) as? SecretKey

    private fun key(): SecretKey {
        kept()?.let { return it }
        val g = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, PROVIDER)
        g.init(
            KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build(),
        )
        return g.generateKey()
    }

    companion object {
        private const val PROVIDER = "AndroidKeyStore"
        private const val CIPHER = "AES/GCM/NoPadding"
        private const val IV = 12
        private const val SECRET = 32
        private const val TAG = "cbb"
    }
}
