// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.content.Intent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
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
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect

/**
 * What the user reads before turning on "Clipboard sync" (CopyWatcher, an
 * accessibility service), and agrees to (docs/apps.md, "Android: the clipboard
 * without taps"): what the service reads, what it does with it, and what it
 * never does. Agree opens Android's Accessibility settings, where the user
 * turns the service on; Not now, Back or a tap outside closes it, and nothing
 * changes. Both ways to the settings go through it: Home's card and the
 * button in Settings.
 */
@Composable
internal fun AutoSendConsent(dismiss: () -> Unit) {
    val palette = LocalPalette.current
    val context = LocalContext.current
    AlertDialog(
        onDismissRequest = dismiss,
        title = { Text(stringResource(R.string.auto_send_consent_title)) },
        text = { Text(stringResource(R.string.auto_send_consent)) },
        confirmButton = {
            TextButton(onClick = {
                dismiss()
                openAccessibilitySettings(context)
            }) { Text(stringResource(R.string.agree), color = palette.accent) }
        },
        dismissButton = { TextButton(onClick = dismiss) { Text(stringResource(R.string.not_now)) } },
        containerColor = palette.surface,
        titleContentColor = palette.text,
        textContentColor = palette.textDim,
    )
}

/**
 * Home's card for "Clipboard sync" while it is off: the same words as
 * [AutoSendConsent], with Agree and Not now. Not now closes the card for
 * good; Settings still offers the service.
 */
@Composable
internal fun AutoSendCard(model: AppModel) {
    if (model.isTv) return
    val context = LocalContext.current
    val prefs = remember { context.getSharedPreferences("tips", Context.MODE_PRIVATE) }
    var closed by remember { mutableStateOf(prefs.getBoolean(CARD_CLOSED, false)) }
    var on by remember { mutableStateOf(CopyWatcher.isOn(context)) }
    LifecycleEventEffect(Lifecycle.Event.ON_RESUME) { on = CopyWatcher.isOn(context) }
    if (closed || on) return
    val palette = LocalPalette.current
    Column(Modifier.fillMaxWidth().card().padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
        Text(stringResource(R.string.auto_send_consent_title), style = MaterialTheme.typography.titleMedium)
        Text(stringResource(R.string.auto_send_consent), style = MaterialTheme.typography.bodyMedium, color = palette.textDim)
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(Tokens.spacingSmall, androidx.compose.ui.Alignment.End)) {
            TextButton(onClick = {
                closed = true
                prefs.edit().putBoolean(CARD_CLOSED, true).apply()
            }) { Text(stringResource(R.string.not_now)) }
            TextButton(onClick = { openAccessibilitySettings(context) }) {
                Text(stringResource(R.string.agree), color = palette.accent)
            }
        }
    }
}

private const val CARD_CLOSED = "autoSendCard"

private fun openAccessibilitySettings(context: Context) {
    context.startActivity(Intent(android.provider.Settings.ACTION_ACCESSIBILITY_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
}
