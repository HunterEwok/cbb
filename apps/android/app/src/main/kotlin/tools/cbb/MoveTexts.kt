// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import cbb.api.v1.Error
import tools.cbb.kit.RecoveryCard

/**
 * What the app says when the group does not move to this device, or a group
 * is not made on it, by the code of the engine or of the shared logic. Null
 * for a code of something else.
 */
internal fun moveText(e: Error): Words? = when (e.code) {
    "move/host" -> Words(R.string.device_groups_main_device)
    "move/key" -> Words(R.string.recovery_key_does)
    "move/used" -> Words(R.string.recovery_key_moved)
    "move/same_key" -> Words(R.string.same_recovery_key)
    "move/removed" -> Words(R.string.device_removed_group)
    "move/other" -> Words(R.string.device_cannot_take)
    "move/damaged" -> Words(R.string.copy_group_damaged)
    "move/changed" -> Words(R.string.group_changed_look)
    "process/stale" -> Words(R.string.changed_meanwhile_look)
    "move/no_copy" -> Words(R.string.copy_group_found)
    "move/going" -> Words(R.string.group_moving_device)
    "move/interrupted" -> Words(R.string.interrupted_group_did)
    "create/interrupted" -> Words(R.string.interrupted_group_made)
    "recovery/sheet" -> Words(R.string.recovery_key_cbb)
    "recovery/card" -> cardText(RecoveryCard.Failure.of(e.message, e.details))
    "recovery/no_card" -> Words(R.string.yubikey_held_phone)
    "recovery/no_nfc" -> Words(R.string.device_cannot_read)
    "screens/panic", "screens/bytes" -> Words(R.string.something_cbb_broke)
    "host/unreachable" -> Words(R.string.cbb_did_not_answer)
    "owner/declined" -> Words(R.string.you_did_not_confirm)
    else -> null
}

/**
 * What becomes of the recovery key that moved the group here (docs/apps.md,
 * "Notices"). Null for a notice of something else.
 */
internal fun usedKeyText(context: Context, kind: String, args: Map<String, String>): String? = when (kind) {
    "last_recovery_key" -> context.getString(R.string.keep_recovery_key)
    "former_recovery_key" -> {
        val has = args["name"]?.let { context.getString(R.string.new_copy_group, it) + " " } ?: ""
        val card = args["yubikey"]
        has + if (card == null) {
            context.getString(R.string.recovery_key_you)
        } else {
            context.getString(R.string.recovery_key_you_used, card)
        }
    }
    else -> null
}

/** What a YubiKey with a recovery key refused. */
internal fun cardText(f: RecoveryCard.Failure): Words = when (f.kind) {
    RecoveryCard.Kind.WRONG_PIN -> Words(R.string.wrong_pin_tries, f.left.toString())
    RecoveryCard.Kind.BLOCKED -> Words(R.string.error_yubikey_blocked)
    RecoveryCard.Kind.OLD_FIRMWARE -> Words(R.string.error_yubikey_old)
    RecoveryCard.Kind.NO_KEY -> Words(R.string.error_yubikey_no_key)
    RecoveryCard.Kind.HOLDS_ONE -> Words(R.string.error_yubikey_holds_one)
    RecoveryCard.Kind.NO_FREE_SLOT -> Words(R.string.error_yubikey_no_free_slot)
    RecoveryCard.Kind.TWO_SLOTS -> Words(R.string.error_yubikey_two_slots)
    RecoveryCard.Kind.MANAGEMENT_KEY -> Words(R.string.error_yubikey_management_key)
    RecoveryCard.Kind.CARD -> Words(R.string.yubikey_did_not_answer)
}
