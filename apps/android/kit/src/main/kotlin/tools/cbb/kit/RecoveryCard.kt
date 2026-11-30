// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

/**
 * A connection to a smart card, as the app gets one over NFC (IsoDep):
 * [transmit] sends one APDU and returns the answer with its status word last.
 */
fun interface SmartCard {
    fun transmit(apdu: ByteArray): ByteArray
}

/**
 * The bulk endpoints of a YubiKey's CCID interface on USB-C, which the app
 * claimed: the core frames each APDU (the card's transport `ccid_bulk`).
 */
interface CcidBulk {
    /** Writes bytes to the bulk-out endpoint. */
    fun write(data: ByteArray)

    /** Reads one bulk-in transfer, at most max bytes; empty when nothing came within about a second. */
    fun read(max: Int): ByteArray
}

/** How the app reaches the card: an APDU at a time (NFC), or the bytes of its CCID interface (USB-C). */
sealed class CardLink {
    class Apdu(val card: SmartCard) : CardLink()

    class Ccid(val bulk: CcidBulk) : CardLink()
}

/**
 * The group's recovery secret on a YubiKey (docs/protocol.md, "The recovery
 * key on a YubiKey (0.6)"): the engine speaks PIV through the host's
 * `transmit` (docs/api.md) and the app only carries each APDU to the card.
 * The root phone seals the sheet's secret onto the card; a phone in the
 * group opens it with the PIN to change the root. This names what the core
 * refuses, as the Swift kit's RecoveryCard does.
 */
object RecoveryCard {
    enum class Kind {
        /** The PIN is wrong; [Failure.left] says how many tries are left. */
        WRONG_PIN,

        /** The PIN is blocked: the card's PUK unblocks it. */
        BLOCKED,

        /** The card is older than firmware 5.3 or no YubiKey 5. */
        OLD_FIRMWARE,

        /** The card holds no recovery key of cbb. */
        NO_KEY,

        /** The card holds this group's recovery key already, which is never sealed again. */
        HOLDS_ONE,

        /** Every retired PIV slot of the card is in use. */
        NO_FREE_SLOT,

        /** The card holds two recovery keys for the group, and cbb does not choose. */
        TWO_SLOTS,

        /** The card's management key is one the app cannot use. */
        MANAGEMENT_KEY,

        /** The card left, refused, or its answer does not parse. */
        CARD,
    }

    /** The core's refusal, with what the app says of it; [left] is the PIN's tries left after [Kind.WRONG_PIN]. */
    class Failure(val kind: Kind, message: String, val details: String = "", val left: Int = 0) :
        Exception(if (details.isEmpty()) "yubikey: $message" else "yubikey: $message: $details") {
        /** The core's own message, without the prefix. */
        val reason: String = message

        companion object {
            /** The kind of the core's message (member/src/piv.rs and piv/recovery.rs). */
            fun of(m: String, details: String): Failure = when {
                "wrong PIN" in m -> Failure(
                    Kind.WRONG_PIN, m, details,
                    m.substringAfterLast(';').trim().split(' ').firstNotNullOfOrNull { it.toIntOrNull() } ?: 0,
                )
                "PIN is blocked" in m -> Failure(Kind.BLOCKED, m, details)
                "firmware 5.3" in m -> Failure(Kind.OLD_FIRMWARE, m, details)
                "holds no recovery key" in m -> Failure(Kind.NO_KEY, m, details)
                "already holds this group's recovery key" in m -> Failure(Kind.HOLDS_ONE, m, details)
                "retired PIV slot" in m -> Failure(Kind.NO_FREE_SLOT, m, details)
                "two recovery keys" in m || "more than one group" in m -> Failure(Kind.TWO_SLOTS, m, details)
                "management key" in m -> Failure(Kind.MANAGEMENT_KEY, m, details)
                else -> Failure(Kind.CARD, m, details)
            }
        }
    }
}
