// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource

/**
 * Leaving the group (docs/scenario.md, LV): the button, whose questions
 * [LeaveDialog] asks over every screen. The main device of a group with other
 * devices closes the group instead.
 */
@Composable
internal fun LeaveButton(model: AppModel) {
    QuietButton(stringResource(if (model.closes) R.string.close_group else R.string.leave_group), { model.askToLeave() }, Modifier.testTag("leave"), !model.busy, danger = true)
}

/** The group is closed and this phone still in it: what that means, and the button to leave (LV3). */
@Composable
internal fun ClosedCard(model: AppModel) {
    if (!model.groupClosed) return
    val palette = LocalPalette.current
    Column(Modifier.fillMaxWidth().card().padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
        Text(stringResource(R.string.why_group_closed_t), style = MaterialTheme.typography.titleMedium, color = palette.text)
        Text(stringResource(R.string.why_group_closed_d), style = MaterialTheme.typography.bodyMedium, color = palette.textDim)
        LeaveButton(model)
    }
}

/** Settings' section with the button, and what leaving does. */
@Composable
internal fun LeaveSection(model: AppModel) {
    Section(stringResource(R.string.leave_group)) {
        Column(Modifier.padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
            Text(
                stringResource(
                    when {
                        model.closes -> R.string.leave_footer_root
                        model.groupClosed -> R.string.why_group_closed_d
                        else -> R.string.leave_footer
                    },
                ),
                style = MaterialTheme.typography.bodyMedium,
                color = LocalPalette.current.textDim,
            )
            LeaveButton(model)
        }
    }
}
