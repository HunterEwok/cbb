// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import kotlinx.coroutines.launch

/**
 * Leaving the group (docs/scenario.md, LV): the button and its question, in
 * Settings; what went wrong shows under it, and it may be pressed again. The
 * main device of a group with other devices closes the group instead: the
 * question names them. Once the group is closed, the question says what
 * leaving means for those that were off. One dialog asks in every case.
 */
@Composable
internal fun LeaveButton(model: AppModel) {
    val palette = LocalPalette.current
    val scope = rememberCoroutineScope()
    var asking by remember { mutableStateOf(false) }
    var failed by remember { mutableStateOf<AppModel.Note?>(null) }
    // The other devices for which the group ends: the main device names them
    // from its list, or the engine named them when it refused to leave.
    val names = model.closesFor.ifEmpty { if (model.closes) model.computers.map { it.name } else emptyList() }
    val closes = names.isNotEmpty()
    val action = stringResource(if (closes) R.string.close_group else R.string.leave_group)
    QuietButton(action, enabled = !model.busy, onClick = { asking = true }, modifier = Modifier.fillMaxWidth())
    failed?.let { NoteText(it) }
    if (asking || model.closesFor.isNotEmpty()) {
        val dismiss = {
            asking = false
            model.closesFor = emptyList()
        }
        AlertDialog(
            onDismissRequest = dismiss,
            title = { Text(stringResource(if (closes) R.string.close_group_question else R.string.leave_question)) },
            text = {
                Text(
                    when {
                        closes -> stringResource(R.string.close_group_text, names.joinToString(", "))
                        model.groupClosed -> stringResource(R.string.leave_closed_text)
                        else -> stringResource(R.string.leave_text)
                    },
                )
            },
            confirmButton = {
                TextButton(onClick = {
                    dismiss()
                    scope.launch {
                        failed = when {
                            model.leave(closing = closes) -> null
                            model.closesFor.isNotEmpty() -> null
                            else -> model.message
                        }
                    }
                }) { Text(action, color = palette.danger) }
            },
            dismissButton = { TextButton(onClick = dismiss) { Text(stringResource(R.string.back)) } },
            containerColor = palette.surface,
            titleContentColor = palette.text,
            textContentColor = palette.textDim,
        )
    }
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
