// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import cbb.api.v1.CopiesScreen
import cbb.api.v1.Screen
import cbb.api.v1.ScreenPress
import tools.cbb.kit.Screens.GC
import tools.cbb.kit.can

/**
 * The screen GC (docs/scenario.md), on the main device: which other devices
 * keep a copy of the group, from which the recovery key brings it back.
 */
@Composable
internal fun CopiesForm(screen: Screen, problem: AppModel.Note?, press: Pressed) {
    val palette = LocalPalette.current
    val copies = screen.copies ?: CopiesScreen()
    EngineAway(screen)
    Card {
        if (copies.devices.isEmpty()) Hint(stringResource(R.string.other_computer_phone))
        for (r in copies.devices) {
            val device = r.device ?: continue
            val name = if (r.keeps) GC.drop else GC.keep
            val enabled = r.can && screen.can(name)
            Row(
                Modifier.testTag(name).fillMaxWidth().heightIn(min = 48.dp).focusRing()
                    .toggleable(r.keeps, enabled = enabled, role = Role.Switch) { press(name, ScreenPress(device = ScreenPress.DeviceChoice(device = device.id))) },
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(Modifier.weight(1f)) {
                    Text(device.name)
                    Hint(stringResource(state(r)))
                }
                Switch(r.keeps, null, enabled = enabled)
            }
        }
    }
    Hint(stringResource(R.string.if_device_lost))
    if (!copies.recovery) {
        Text(stringResource(R.string.group_recovery_key), Modifier.testTag("GC.recovery"), color = palette.danger)
    } else if (copies.alone) {
        Text(stringResource(R.string.other_device_present), Modifier.testTag("GC.alone"), color = palette.danger)
    }
    Problem(GC.name, problem)
}

@StringRes
private fun state(r: CopiesScreen.Row): Int = when {
    r.state == CopiesScreen.State.PRESENT -> R.string.present_copy
    r.state == CopiesScreen.State.OLD -> R.string.old_copy
    r.keeps -> R.string.no_copy_yet
    else -> R.string.keeps_copy
}

/**
 * What the line of the settings that opens GC says: the devices with the
 * present copy of the group, by their names.
 */
internal fun copiesText(context: Context, names: List<String>): String =
    if (names.isEmpty()) context.getString(R.string.only_device) else listed(context, names)
