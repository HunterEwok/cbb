// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import androidx.compose.material3.Switch
import cbb.api.v1.Screen
import tools.cbb.kit.Screens.DC

/**
 * What to do about a command a device refused, by the catalogue's word
 * (docs/reference/errors.md, "Refused commands"); the device's own text goes
 * to the log and the error details.
 */
internal fun commandText(context: Context, why: String, device: String): Words {
    val d = device.ifEmpty { context.getString(R.string.refused_device) }
    return when (why) {
        "paste_off" -> Words(R.string.refused_paste_off, d)
        "enter_off" -> Words(R.string.refused_enter_off, d)
        "console_off" -> Words(R.string.refused_console_off, d)
        "app_closed" -> Words(R.string.refused_app_closed, d)
        "no_target", "no_user" -> Words(R.string.refused_no_target, d)
        "paste_asked" -> Words(R.string.refused_paste_asked, d)
        "paste_declined" -> Words(R.string.refused_paste_declined, d)
        "no_field" -> Words(R.string.refused_no_field, d)
        "admin_window" -> Words(R.string.refused_admin_window, d)
        "locked" -> Words(R.string.refused_locked, d)
        "busy", "late" -> Words(R.string.refused_busy, d)
        "too_many" -> Words(R.string.refused_too_many, d)
        "copy_missing" -> Words(R.string.refused_copy_missing, d)
        "action_off" -> Words(R.string.refused_action_off, d)
        "action_missing" -> Words(R.string.refused_action_missing, d)
        "action_not_for_you" -> Words(R.string.refused_action_not_for_you, d)
        "action_key_in_file" -> Words(R.string.refused_action_key_in_file, d)
        "no_files" -> Words(R.string.refused_no_files, d)
        "too_large" -> Words(R.string.refused_too_large, d)
        "no_room" -> Words(R.string.refused_no_room, d)
        "sync_off" -> Words(R.string.refused_sync_off, d)
        "no_command" -> Words(R.string.refused_no_command, d)
        "no_answer" -> Words(R.string.refused_no_answer, d)
        "empty" -> Words(R.string.paste_clipboard_empty)
        // The cancel of a mute that the device keeps.
        "stays" -> Words(R.string.refused_cancel_change, d)
        else -> Words(R.string.refused_other, d)
    }
}

/** The title of a quick action: the presets in words, another by its name. */
internal fun actionTitle(context: Context, id: String): String = when (id) {
    "lock" -> context.getString(R.string.action_lock)
    "sleep" -> context.getString(R.string.action_sleep)
    "reboot" -> context.getString(R.string.action_reboot)
    "shutdown" -> context.getString(R.string.action_shutdown)
    "cancel-shutdown" -> context.getString(R.string.action_cancel)
    "restart" -> context.getString(R.string.action_restart)
    "keyboard-layout" -> context.getString(R.string.action_keyboard_layout)
    else -> id
}

/** The name of the device that the screen is about; empty for a screen about none. */
internal val Screen.about: String
    get() = device?.device?.let { it.display_name.ifEmpty { it.name } } ?: paste?.device?.name ?: ""

/** Why the last step on the device did not work, where it has words of its own. */
internal fun Screen.deviceText(context: Context): Words? {
    val why = problem ?: return null
    if (name == DC.name && why.code == "api/args") return Words(R.string.rename_invalid)
    if (!why.code.startsWith("command/")) return null
    return commandText(context, if (device?.stays == true) "stays" else why.code.removePrefix("command/"), about)
}
