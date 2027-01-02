// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import cbb.api.v1.DeviceScreen
import cbb.api.v1.Pending
import cbb.api.v1.Screen
import cbb.api.v1.ScreenPress
import tools.cbb.kit.Screens.DC
import tools.cbb.kit.can
import tools.cbb.kit.has

/** What the person is asked before the press. */
private sealed interface Asks {
    data object MakeAdmin : Asks

    data object TakeAdmin : Asks

    data object AskAgain : Asks

    data object Remove : Asks

    data object ActionsOff : Asks

    data class Action(val id: String) : Asks
}

/**
 * What this device may do to the one of the screen DC (docs/scenario.md): its
 * mute, the row of icons, the actions a row each with the dangerous ones last
 * and red, what waits and what came of the last one. What the device is, the
 * app shows around it. [paste] opens PS, [files] the choice of files (DC8).
 */
@Composable
internal fun DeviceCard(screen: Screen, problem: AppModel.Note?, paste: () -> Unit, files: () -> Unit, press: Pressed) {
    val card = screen.device ?: return
    val palette = LocalPalette.current
    var asks by remember { mutableStateOf<Asks?>(null) }
    var renaming by remember { mutableStateOf(false) }
    val name = screen.about
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
        EngineAway(screen)
        Muted(screen, card, press)
        card.waits?.let { WaitsForIt(screen, it, name, press) }
        val done = when (card.done) {
            DC.paste -> R.string.pasted
            DC.action -> R.string.action_done
            DC.actionsOff -> R.string.actions_off_done
            else -> null
        }
        if (problem != null) {
            Problem(DC.name, problem)
        } else if (done != null) {
            Text("✓ " + stringResource(done), color = palette.accent, modifier = Modifier.testTag("DC.done"))
        }
        Icons(screen, card, paste, files, press) { asks = it }
        Rows(screen, rename = { renaming = true }) { asks = it }
        // Why some buttons cannot be pressed now; what waits says so itself.
        val why = listOfNotNull(
            if (card.grey.any { it.why == "offline" }) stringResource(R.string.offline_some_needs) else null,
            if (card.grey.any { it.why == "file_key" }) stringResource(R.string.cannot_admin_keys) else null,
        )
        if (why.isNotEmpty()) Hint(why.joinToString(" "), Modifier.testTag("DC.why"))
        if (!card.manages && card.device?.self != true) Hint(stringResource(R.string.device_admin_group))
    }
    if (renaming) {
        var typed by remember { mutableStateOf(name) }
        Question(
            stringResource(R.string.rename_title, name), stringResource(R.string.rename_body), stringResource(R.string.rename),
            dismiss = { renaming = false }, danger = false,
            field = { OutlinedTextField(typed, { typed = it }, Modifier.testTag("DC.name"), singleLine = true, label = { Text(stringResource(R.string.name)) }) },
        ) { press(DC.rename, ScreenPress(name = typed)) }
    }
    asks?.let { Asked(it, name, { asks = null }, press) }
}

/** A muted device: until when, and the way back. */
@Composable
private fun Muted(screen: Screen, card: DeviceScreen, press: Pressed) {
    val standing = card.device?.standing
    if (standing?.muted != true && !screen.has(DC.unmute)) return
    val until = MuteTime.until(LocalContext.current, standing?.muted_until_ms ?: 0)
    Row(
        Modifier.fillMaxWidth().card().padding(Tokens.spacingMedium),
        horizontalArrangement = Arrangement.spacedBy(Tokens.spacingSmall), verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            "🔇 " + if (until != null) stringResource(R.string.muted_until, until) else stringResource(R.string.muted),
            Modifier.weight(1f), color = LocalPalette.current.danger,
        )
        if (screen.has(DC.unmute)) {
            QuietButton(stringResource(R.string.unmute), { press(DC.unmute) }, Modifier.testTag(DC.unmute), screen.can(DC.unmute), fill = false)
        }
    }
}

/** Whom the action waits for, and Cancel where it has a way back. */
@Composable
private fun WaitsForIt(screen: Screen, waits: Pending, name: String, press: Pressed) {
    Row(horizontalArrangement = Arrangement.spacedBy(Tokens.spacingSmall), verticalAlignment = Alignment.CenterVertically) {
        CircularProgressIndicator(Modifier.size(20.dp), color = LocalPalette.current.accent, strokeWidth = 2.dp)
        Hint(
            if (waits.stage == Pending.Stage.CANCELLING) stringResource(R.string.cancelling) else stringResource(R.string.waiting_confirm, name),
            Modifier.weight(1f).testTag("DC.wait"),
        )
        if (screen.has(DC.cancel)) {
            TextButton({ press(DC.cancel) }, Modifier.testTag(DC.cancel), screen.can(DC.cancel)) { Text(stringResource(R.string.cancel)) }
        }
    }
}

@Composable
private fun Icons(screen: Screen, card: DeviceScreen, paste: () -> Unit, files: () -> Unit, press: Pressed, ask: (Asks) -> Unit) {
    val context = LocalContext.current
    val palette = LocalPalette.current
    val names = listOf(DC.paste, DC.sendFiles, DC.mute, DC.action).filter { screen.has(it) }
    if (names.isEmpty()) return
    val icon: @Composable RowScope.(String) -> Unit = { name ->
        when (name) {
            DC.paste -> Icon(screen, name, "⌨", stringResource(R.string.paste), paste)
            DC.sendFiles -> Icon(screen, name, "📎", stringResource(R.string.send_files), files)
            DC.mute -> IconMenu(screen, name, "🔇", stringResource(R.string.mute)) { close ->
                Hint(stringResource(R.string.mute_note), Modifier.padding(horizontal = 12.dp))
                for (t in MuteTime.entries) {
                    DropdownMenuItem({ Text(stringResource(t.title)) }, {
                        close()
                        press(DC.mute, ScreenPress(for_ms = t.ms()))
                    })
                }
            }
            else -> IconMenu(screen, name, "⚡", stringResource(R.string.quick_actions_2)) { close ->
                Hint(
                    stringResource(R.string.computer_runs_only),
                    Modifier.padding(horizontal = 12.dp),
                )
                for (a in card.actions) {
                    DropdownMenuItem({ Text(actionTitle(context, a.id)) }, {
                        close()
                        if (a.twice) ask(Asks.Action(a.id)) else press(DC.action, ScreenPress(action = a.id))
                    })
                }
                if (screen.has(DC.actionsOff)) {
                    DropdownMenuItem({ Text(stringResource(R.string.actions_off), color = palette.danger) }, {
                        close()
                        ask(Asks.ActionsOff)
                    }, Modifier.testTag(DC.actionsOff), enabled = screen.can(DC.actionsOff))
                }
            }
        }
    }
    // With large letters four words have no room side by side.
    val inRow = if (LocalDensity.current.fontScale > 1.3f) 2 else 4
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
        for (row in names.chunked(inRow)) {
            Row(Modifier.fillMaxWidth().height(IntrinsicSize.Max), horizontalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) { row.forEach { icon(it) } }
        }
    }
}

/** An icon over its name, a button of the card's row. */
@Composable
private fun RowScope.Icon(screen: Screen, name: String, symbol: String, title: String, press: () -> Unit) {
    val able = screen.can(name)
    Column(
        Modifier.weight(1f).fillMaxHeight().heightIn(min = 72.dp).card().focusRing().clickable(enabled = able, role = Role.Button, onClick = press).testTag(name)
            .padding(horizontal = 4.dp, vertical = Tokens.spacingSmall).alpha(if (able) 1f else 0.5f),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(4.dp, Alignment.CenterVertically),
    ) {
        Text(symbol, style = MaterialTheme.typography.titleLarge, color = LocalPalette.current.accent)
        Text(title, style = MaterialTheme.typography.labelMedium, color = LocalPalette.current.accent, textAlign = TextAlign.Center)
    }
}

/** An icon that opens a menu; its items come with a way to close it. */
@Composable
private fun RowScope.IconMenu(screen: Screen, name: String, symbol: String, title: String, items: @Composable (close: () -> Unit) -> Unit) {
    var open by remember { mutableStateOf(false) }
    Icon(screen, name, symbol, title) { open = true }
    Box { DropdownMenu(open, { open = false }) { items { open = false } } }
}

/** The actions that change the device in the group, a row each. */
@Composable
private fun Rows(screen: Screen, rename: () -> Unit, ask: (Asks) -> Unit) {
    val palette = LocalPalette.current
    val names = listOf(DC.rename, DC.makeAdmin, DC.askAgain, DC.takeAdmin, DC.remove).filter { screen.has(it) }
    if (names.isEmpty()) return
    Column(Modifier.fillMaxWidth().card()) {
        names.forEachIndexed { i, name ->
            if (i > 0) HorizontalDivider(color = palette.line)
            val title = when (name) {
                DC.rename -> R.string.rename
                DC.makeAdmin -> R.string.make_admin
                DC.askAgain -> R.string.ask_me_again
                DC.takeAdmin -> R.string.take_admin
                else -> R.string.remove
            }
            val able = screen.can(name)
            Text(
                stringResource(title),
                color = if (name == DC.takeAdmin || name == DC.remove) palette.danger else palette.accent,
                fontWeight = FontWeight.Medium,
                modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp).focusRing().clickable(enabled = able, role = Role.Button) {
                    when (name) {
                        DC.rename -> rename()
                        DC.makeAdmin -> ask(Asks.MakeAdmin)
                        DC.askAgain -> ask(Asks.AskAgain)
                        DC.takeAdmin -> ask(Asks.TakeAdmin)
                        else -> ask(Asks.Remove)
                    }
                }.testTag(name).padding(Tokens.spacingMedium).alpha(if (able) 1f else 0.5f),
            )
        }
    }
}

/** The question before a press that changes the device or the group. */
@Composable
private fun Asked(asks: Asks, name: String, dismiss: () -> Unit, press: Pressed) {
    val context = LocalContext.current
    when (asks) {
        Asks.MakeAdmin -> Question(
            stringResource(R.string.make_admin_title, name), stringResource(R.string.make_admin_phone_body),
            stringResource(R.string.make_admin), dismiss, "DC6.yes", danger = false,
        ) { press(DC.makeAdmin) }
        Asks.TakeAdmin -> Question(
            stringResource(R.string.take_admin_title, name), stringResource(R.string.take_admin_body),
            stringResource(R.string.take_admin), dismiss, "DC7.yes",
        ) { press(DC.takeAdmin) }
        Asks.AskAgain -> Question(
            stringResource(R.string.ask_again_about, name), stringResource(R.string.you_then_confirm),
            stringResource(R.string.ask_again), dismiss, "DC22.yes", danger = false,
        ) { press(DC.askAgain) }
        Asks.ActionsOff -> Question(
            stringResource(R.string.actions_off_title, name), stringResource(R.string.actions_off_body),
            stringResource(R.string.actions_off), dismiss, "DC5.off.yes",
        ) { press(DC.actionsOff) }
        is Asks.Action -> Question(
            stringResource(R.string.action_confirm_title, actionTitle(context, asks.id), name), stringResource(R.string.action_confirm_body),
            actionTitle(context, asks.id), dismiss, "DC5.yes",
        ) { press(DC.action, ScreenPress(action = asks.id)) }
        Asks.Remove -> Question(
            stringResource(R.string.remove_title, name), stringResource(R.string.will_no_longer_sync),
            stringResource(R.string.remove), dismiss, "DC12.yes",
        ) { press(DC.remove) }
    }
}
