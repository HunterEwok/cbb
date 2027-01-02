// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.maxLengthTrim
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material3.Checkbox
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedSecureTextField
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import cbb.api.v1.MoveScreen
import cbb.api.v1.ProcessAnswer
import cbb.api.v1.Screen
import cbb.api.v1.ScreenPress
import tools.cbb.kit.Screens.MV
import tools.cbb.kit.can
import tools.cbb.kit.has

/**
 * The screen MV: the group moves to this device, or comes back on it
 * (docs/scenario.md). The new recovery key has a view of its own
 * (RecoverySheetDialog).
 */
@Composable
internal fun MoveView(model: AppModel?, screen: Screen, problem: AppModel.Note?, press: Pressed) {
    val move = screen.move ?: return
    // The person adds the key of an earlier move.
    var addsEarlier by remember(move.step, move.again) { mutableStateOf(false) }
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
        Problem(MV.name, problem)
        Waits(screen)
        when (move.step) {
            MoveScreen.Step.KEYS_IN_FILE -> KeysInFile(screen, MV.keysInFile, press)
            MoveScreen.Step.KEY -> RecoveryKeyForm(model, screen, MV.keySheet, MV.keyCard, press)
            MoveScreen.Step.DEVICES -> if (addsEarlier && screen.has(MV.earlierSheet)) {
                Text(stringResource(R.string.if_group_moved))
                RecoveryKeyForm(model, screen, MV.earlierSheet, MV.earlierCard, press)
                QuietButton(stringResource(R.string.back), { addsEarlier = false }, Modifier.testTag("MV.back"))
            } else {
                MovedDevices(screen, move, press) { addsEarlier = true }
            }
            else -> if (screen.can(MV.retry)) LogicButton(screen, MV.retry, stringResource(R.string.try_again), Look.ACCENT) { press(MV.retry) }
        }
    }
}

/** May the keys of the group lie in a file? CR and MV ask it. */
@Composable
internal fun KeysInFile(screen: Screen, name: String, press: Pressed) {
    Text(stringResource(R.string.keep_groups_keys), style = MaterialTheme.typography.titleMedium)
    Hint(stringResource(R.string.device_hardware_keeps))
    LogicButton(screen, name, stringResource(R.string.join_notice_go), Look.ACCENT) { press(name) }
}

/**
 * The recovery key: the sheet's QR code, its text, or a YubiKey. Nothing of
 * it stays in the fields once the logic has it, or the person leaves.
 */
@Composable
private fun RecoveryKeyForm(model: AppModel?, screen: Screen, sheet: String, card: String, press: Pressed) {
    val context = LocalContext.current
    val able = screen.can(sheet)
    val typed = rememberTextFieldState()
    val pin = rememberTextFieldState()
    var byCard by remember(sheet) { mutableStateOf(false) }
    // The camera read a code. It rests then, or it would read the same one
    // again and again.
    var scanned by remember(sheet) { mutableStateOf(false) }
    DisposableEffect(sheet) {
        onDispose {
            typed.clearText()
            pin.clearText()
        }
    }
    LaunchedEffect(byCard) { typed.clearText() }
    val camera = remember { hasCamera(context) }
    if (byCard) {
        OutlinedSecureTextField(
            state = pin,
            enabled = able,
            label = { Text(stringResource(R.string.yubikey_pin)) },
            inputTransformation = InputTransformation.maxLengthTrim(8),
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, autoCorrectEnabled = false),
            modifier = Modifier.fillMaxWidth().testTag("MV.pin"),
        )
        // Six to eight characters, not only digits.
        LogicButton(screen, card, stringResource(R.string.use_yubikey), Look.ACCENT, fits = pin.text.toString().toByteArray().size in 6..8) {
            val given = pin.text.toString()
            pin.clearText()
            press(card, ScreenPress(card = ProcessAnswer.Card(pin = given)))
        }
        Hint(stringResource(if (YubiKeyNfc.available(context)) R.string.yubikey_open_body else R.string.plug_yubikey_type))
    } else {
        if (camera && scanned) {
            QuietButton(stringResource(R.string.scan_again), { scanned = false }, Modifier.testTag("MV.scan"), able)
        } else if (camera && able) {
            CodeCamera(model) { text ->
                if (!scanned) {
                    scanned = true
                    press(sheet, ScreenPress(sheet = ProcessAnswer.Sheet(qr = text)))
                }
            }
        }
        OutlinedTextField(
            state = typed,
            enabled = able,
            label = { Text(stringResource(R.string.change_root_key_text)) },
            textStyle = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace),
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Characters, autoCorrectEnabled = false, keyboardType = KeyboardType.Ascii),
            lineLimits = androidx.compose.foundation.text.input.TextFieldLineLimits.MultiLine(4, 8),
            modifier = Modifier.fillMaxWidth().testTag("MV.field"),
        )
        LogicButton(screen, sheet, stringResource(R.string.join_notice_go), Look.ACCENT, fits = typed.text.isNotBlank()) {
            val given = typed.text.toString()
            typed.clearText()
            press(sheet, ScreenPress(sheet = ProcessAnswer.Sheet(text = given)))
        }
        Hint(
            stringResource(
                if (camera) R.string.change_root_key_hint
                else R.string.type_recovery_key,
            ),
        )
    }
    QuietButton(stringResource(if (byCard) R.string.use_sheet_instead else R.string.yubikey_open), { byCard = !byCard }, Modifier.testTag("MV.other"), able)
}

/** Who stays. This device is there without a choice. */
@Composable
private fun MovedDevices(screen: Screen, move: MoveScreen, press: Pressed, earlier: () -> Unit) {
    if (move.older) {
        Remark(stringResource(R.string.group_changed_since), "⚠️", Modifier.testTag("MV.older"))
    }
    if (move.alone) {
        Remark(stringResource(R.string.other_device_group), "⚠️", Modifier.testTag("MV.alone"))
    }
    if (move.again) {
        Remark(stringResource(R.string.devices_lost_main), "ℹ️", Modifier.testTag("MV.again"))
    }
    Section(stringResource(R.string.change_root_who_stays)) {
        move.devices.forEach { MovedDevice(screen, it, press) }
    }
    // The device that had the copy, and when the main device made it.
    val copy = listOfNotNull(move.from.ifEmpty { null }, if (move.made_ms > 0) dayAndTime(move.made_ms) else null)
    if (copy.isNotEmpty()) Hint(stringResource(R.string.copy_group_2, copy.joinToString(", ")), Modifier.testTag("MV.copy"))
    Hint(stringResource(R.string.unticked_device_removed))
    if (screen.has(MV.moveAgain)) {
        LogicButton(screen, MV.moveAgain, stringResource(R.string.change_root_confirm), Look.ACCENT) { press(MV.moveAgain) }
    } else {
        LogicButton(screen, MV.devicesNext, stringResource(R.string.join_notice_go), Look.ACCENT) { press(MV.devicesNext) }
    }
    if (screen.has(MV.earlierSheet)) {
        QuietButton(stringResource(R.string.add_earlier_key), earlier, Modifier.testTag("MV.earlier"), screen.can(MV.earlierSheet))
    }
}

@Composable
private fun MovedDevice(screen: Screen, row: MoveScreen.Row, press: Pressed) {
    val palette = LocalPalette.current
    val d = row.device ?: return
    val able = !row.me && screen.can(MV.device)
    Row(
        Modifier.fillMaxWidth().focusRing()
            .toggleable(row.stays, enabled = able, role = Role.Checkbox) {
                press(MV.device, ScreenPress(device = ScreenPress.DeviceChoice(device = d.id, stays = it)))
            }
            .testTag(MV.device + "." + d.id.hex())
            .padding(Tokens.spacingMedium),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(d.name.ifEmpty { d.id.hex() }, color = palette.text)
            if (row.main) Hint(stringResource(R.string.main_device_until))
            Hint(stringResource(if (row.me) R.string.device else if (row.stays) R.string.change_root_stays else R.string.change_root_out))
        }
        Checkbox(row.stays, onCheckedChange = null, enabled = able)
    }
}
