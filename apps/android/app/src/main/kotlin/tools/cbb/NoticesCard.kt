// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedSecureTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import cbb.api.v1.Notice
import cbb.api.v1.NoticesScreen
import cbb.api.v1.ProcessAnswer
import cbb.api.v1.Screen
import cbb.api.v1.ScreenPress
import tools.cbb.kit.Screens.NT
import tools.cbb.kit.can

/** Where a button of a notice leads. */
internal sealed interface NoticesWay {
    /** AD with the new device that waits. */
    data class Answer(val request: String) : NoticesWay

    /** LV: the change of the main device was not this person's. */
    data object Leave : NoticesWay

    data object Move : NoticesWay

    /** DC of the device with this ID in hex. */
    data class Device(val id: String) : NoticesWay
}

/** What the person is asked before a button of a notice does it. */
private sealed interface NoticeAsks {
    data object NotMe : NoticeAsks

    data class Erase(val of: Notice) : NoticeAsks

    data class Gone(val of: Notice) : NoticeAsks
}

/**
 * The notices of the screen NT (docs/scenario.md), over the devices on Home:
 * each in a sentence, with what it leads to. [go] opens the screen that a
 * notice leads to; [names] has the devices' names by their IDs in hex.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun NoticesCard(screen: Screen, problem: AppModel.Note?, names: Map<String, String>, go: (NoticesWay) -> Unit, press: Pressed) {
    val rows = screen.notices?.notices.orEmpty()
    if (rows.isEmpty() && problem == null) return
    val context = LocalContext.current
    var asks by remember { mutableStateOf<NoticeAsks?>(null) }
    Card {
        for (row in rows) {
            val n = row.notice ?: continue
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
                Row(verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
                    Text(noticeText(context, row, names), style = MaterialTheme.typography.bodyMedium, modifier = Modifier.weight(1f))
                    if (NT.close in row.buttons) {
                        IconText("✕", stringResource(R.string.close), Modifier.testTag(NT.close), small = true, enabled = screen.can(NT.close)) { press(NT.close, of(n)) }
                    }
                }
                // Under one another where a line is too short for them.
                FlowRow(horizontalArrangement = Arrangement.spacedBy(Tokens.spacingSmall), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
                    for (name in row.buttons) {
                        if (name == NT.close) continue
                        QuietButton(buttonTitle(context, name, n), {
                            when (name) {
                                NT.notMe -> asks = NoticeAsks.NotMe
                                NT.answer -> go(NoticesWay.Answer(n.args["request"].orEmpty()))
                                NT.erase -> asks = NoticeAsks.Erase(n)
                                NT.gone -> asks = NoticeAsks.Gone(n)
                                NT.move -> go(NoticesWay.Move)
                                else -> go(NoticesWay.Device(n.args["device"].orEmpty()))
                            }
                        }, Modifier.testTag(name), screen.can(name), fill = false)
                    }
                }
            }
        }
        if (screen.waits == Screen.Wait.What.CARD) Waits(screen)
        Problem(NT.name, problem)
    }
    val dismiss = { asks = null }
    when (val it = asks) {
        null -> Unit
        NoticeAsks.NotMe -> Question(
            stringResource(R.string.root_changed_not_me_title),
            stringResource(R.string.root_changed_not_me_body),
            stringResource(R.string.leave_group), dismiss,
        ) { go(NoticesWay.Leave) }
        is NoticeAsks.Erase -> {
            val pin = rememberTextFieldState()
            Question(
                stringResource(R.string.erase_recovery_key),
                stringResource(R.string.recovery_key_you_used_goes, it.of.args["yubikey"].orEmpty()),
                stringResource(R.string.erase), dismiss,
                field = {
                    OutlinedSecureTextField(pin, Modifier.testTag("NT.pin"), label = { Text(stringResource(R.string.yubikey_pin)) })
                },
            ) { press(NT.erase, of(it.of, ProcessAnswer.Card(pin = pin.text.toString()))) }
        }
        is NoticeAsks.Gone -> Question(
            stringResource(R.string.recovery_key_you_used_gone),
            stringResource(R.string.cbb_asks_about),
            buttonTitle(context, NT.gone, it.of), dismiss,
        ) { press(NT.gone, of(it.of)) }
    }
}

private fun of(n: Notice, card: ProcessAnswer.Card? = null) = ScreenPress(notice = ScreenPress.OfNotice(id = n.id, card = card))

private fun buttonTitle(context: Context, name: String, n: Notice): String = when (name) {
    NT.notMe -> context.getString(R.string.root_changed_not_me)
    NT.answer -> context.getString(R.string.answer)
    NT.erase -> context.getString(R.string.erase_yubikey)
    NT.gone -> if ("yubikey" in n.args) context.getString(R.string.yubikey_gone) else context.getString(R.string.sheet_destroyed)
    NT.move -> context.getString(R.string.move_group)
    else -> context.getString(R.string.open_device)
}

/** A notice in a sentence. */
internal fun noticeText(context: Context, row: NoticesScreen.Row, names: Map<String, String>): String {
    val n = row.notice ?: return ""
    val device = row.device
    return when (n.kind) {
        "change_arriving" -> context.getString(R.string.notice_change_arriving)
        "asks_to_join" -> context.getString(R.string.asks_join_group, device, n.args["by"].orEmpty())
        "device_left" -> context.getString(R.string.notice_device_left, device)
        // Of an action on a device whose card is closed now.
        "action_refused", "action_no_answer", "cancel_refused" -> {
            val code = n.args["code"].orEmpty()
            val why = when {
                n.kind == "cancel_refused" -> "stays"
                code.startsWith("command/") -> code.removePrefix("command/")
                n.kind == "action_refused" -> ""
                else -> "late"
            }
            commandText(context, why, device).say(context)
        }
        // The group moved here, and its admins added devices alone before.
        "admins_chip_key" -> context.getString(R.string.error_admins_chip_key)
        "recovery_not_saved" -> context.getString(R.string.groups_recovery_key)
        "root_changed" -> context.getString(R.string.root_changed_body, n.args["name"].orEmpty(), n.args["from"].orEmpty())
        "group_conflict" -> context.getString(R.string.there_two_different)
        "device_key_copied" -> context.getString(R.string.key_copied_another, device)
        "refused" -> context.getString(R.string.device_refused_command, n.args["by"]?.let { names[it] ?: it }.orEmpty())
        else -> usedKeyText(context, n.kind, n.args) ?: n.kind
    }
}
