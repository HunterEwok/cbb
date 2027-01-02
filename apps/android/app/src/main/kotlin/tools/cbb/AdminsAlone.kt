// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import cbb.api.v1.GroupSnapshotResult
import kotlinx.coroutines.launch

/**
 * Whether the devices that admins bring come in without the question on the
 * group's main device, which alone sets it.
 */
internal enum class AdminsAlone {
    ASKS,
    ALONE,

    /** The owner key is in this device's chip, which opens it for nobody else. */
    NEVER,
    ;

    companion object {
        fun of(group: GroupSnapshotResult): AdminsAlone = if (group.owner_key == "chip") NEVER else if (group.admins_alone) ALONE else ASKS
    }
}

/** Its switch in Settings. */
@Composable
internal fun AdminsAloneSection(now: AdminsAlone, problem: AppModel.Note?, set: suspend (Boolean) -> Unit) {
    val scope = rememberCoroutineScope()
    var busy by remember { mutableStateOf(false) }
    Section(stringResource(R.string.admins)) {
        Column(Modifier.padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
            SwitchRow(stringResource(R.string.add_without_asking), now == AdminsAlone.ALONE, Modifier.testTag("admins-alone"), enabled = now != AdminsAlone.NEVER && !busy) { on ->
                busy = true
                scope.launch {
                    try {
                        set(on)
                    } finally {
                        busy = false
                    }
                }
            }
            problem?.let { NoteText(it) }
            Hint(
                stringResource(
                    if (now == AdminsAlone.NEVER) R.string.available_groups_key
                    else R.string.cbb_asks_you,
                ),
            )
        }
    }
}
