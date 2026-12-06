// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import java.security.KeyPair
import java.security.KeyPairGenerator
import java.security.MessageDigest
import java.security.Signature
import java.security.spec.ECGenParameterSpec

/**
 * A P-256 key that signs certificates: a software key in tests, a key in
 * the Android Keystore in the app, which never leaves it.
 */
interface CertificateSigner {
    /** The public key as a SubjectPublicKeyInfo, DER. */
    val publicKeyDER: ByteArray

    /** An ECDSA signature with SHA-256 over data, DER. */
    fun signature(data: ByteArray): ByteArray

    /** An ECDSA signature, DER, of a SHA-256 digest: what the Rust core's signing callback asks for; not every key gives one. */
    fun signDigest(digest: ByteArray): ByteArray = throw UnsupportedOperationException("this key signs only whole data")
}

/** A software P-256 key as a CertificateSigner. */
class SoftwareSigner(val keyPair: KeyPair = generate()) : CertificateSigner {
    override val publicKeyDER: ByteArray get() = keyPair.public.encoded

    override fun signature(data: ByteArray): ByteArray =
        Signature.getInstance("SHA256withECDSA").run {
            initSign(keyPair.private)
            update(data)
            sign()
        }

    /** An ECDSA signature, DER, of a SHA-256 digest: what the Rust member's signing callback asks for. */
    override fun signDigest(digest: ByteArray): ByteArray =
        Signature.getInstance("NONEwithECDSA").run {
            initSign(keyPair.private)
            update(digest)
            sign()
        }

    companion object {
        fun generate(): KeyPair =
            KeyPairGenerator.getInstance("EC").run {
                initialize(ECGenParameterSpec("secp256r1"))
                generateKeyPair()
            }
    }
}

internal fun sha256(b: ByteArray): ByteArray = MessageDigest.getInstance("SHA-256").digest(b)

internal fun ByteArray.toHex(): String = joinToString("") { "%02x".format(it) }

/**
 * What the group's records name that the app reads too: device IDs and
 * names, where a device's keys live and the group's key levels
 * (docs/protocol.md, section 17). The member keeps the records themselves.
 */
object Records {
    /** Whether s is a device ID: 32 of 0-9 and a-f. */
    fun isDeviceID(s: String?): Boolean = s != null && s.length == 32 && s.all { it in '0'..'9' || it in 'a'..'f' }

    /** Whether s is a device name: 1 to 64 bytes of UTF-8 without control characters. */
    fun validName(s: String?): Boolean =
        s != null && s.isNotEmpty() && s.toByteArray().size <= 64 && s.codePoints().noneMatch { Character.isISOControl(it) }

    const val FILE = "file"
    const val HARDWARE = "hardware"

    /** How long a copy and a secret live without a copies record, in milliseconds (D-129). */
    const val DEFAULT_TTL_MS = 300_000L
    const val DEFAULT_SECRET_TTL_MS = 60_000L

    /** A key in hardware whose attestation a signer checked. */
    const val PROVEN = "proven"

    /**
     * A rootless install's keys: in a file every program of its user may
     * read, so the device is never the root, an admin or a hub (D-79).
     */
    const val ROOTLESS = "rootless"

    /**
     * The group's key levels (docs/guide/keys.md; D-151): proven when the
     * group requires attestation of its root's and admins' keys, else
     * hardware. A key in a file is never an admin's.
     */
    val KEY_LEVELS = listOf(PROVEN, HARDWARE)

    /** Whether a device whose keys are in store may be the group's root or an admin at the key level: never a key in a file nor a rootless install; with attestation required only a proven key. */
    fun levelAllows(level: String, store: String): Boolean = when (store) {
        ROOTLESS, FILE -> false
        PROVEN -> true
        else -> level != PROVEN
    }
}
