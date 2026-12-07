// SPDX-License-Identifier: AGPL-3.0-only

package tools.cbb

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import tools.cbb.kit.Records as KitRecords
import kotlinx.coroutines.launch

/**
 * Settings' "Require attestation", on the root phone (docs/guide/keys.md;
 * D-151): an admin's key is always in hardware, and the group may require
 * its maker's proof of it too.
 */
@Composable
internal fun KeyLevelSection(model: AppModel, level: String) {
    val scope = rememberCoroutineScope()
    var busy by remember { mutableStateOf(false) }
    val on = level == KitRecords.PROVEN
    Section(stringResource(R.string.group)) {
        Row(
            Modifier.fillMaxWidth().toggleable(value = on, enabled = !busy, role = Role.Switch) { v ->
                busy = true
                scope.launch {
                    model.setKeyLevel(if (v) KitRecords.PROVEN else KitRecords.HARDWARE)
                    busy = false
                }
            }.padding(Tokens.spacingMedium),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Tokens.spacingMedium),
        ) {
            Text(stringResource(R.string.require_attestation), modifier = Modifier.weight(1f))
            Switch(checked = on, onCheckedChange = null, enabled = !busy)
        }
        model.keyLevelNote?.let { NoteText(it) }
        Tip(R.string.require_attestation_body, Modifier.padding(Tokens.spacingMedium))
    }
}
