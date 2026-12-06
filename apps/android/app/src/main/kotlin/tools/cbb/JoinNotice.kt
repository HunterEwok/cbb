// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource

/**
 * What this phone allows once it joins (D-152), shown when Join a group or
 * Join with an invitation is tapped, before the code and the digits: a
 * notice, not a list of consents, with Don't show again (docs/apps.md,
 * "Before you join"). [go] runs at once when it was hidden.
 */
@Composable
internal fun rememberJoinNotice(go: (JoinWay) -> Unit): (JoinWay) -> Unit {
    val context = LocalContext.current
    val prefs = remember { context.getSharedPreferences("tips", Context.MODE_PRIVATE) }
    var waiting by rememberSaveable { mutableStateOf<JoinWay?>(null) }
    var hide by rememberSaveable { mutableStateOf(false) }
    val palette = LocalPalette.current
    waiting?.let { way ->
        val close = { waiting = null }
        AlertDialog(
            onDismissRequest = close,
            title = { Text(stringResource(R.string.join_notice_title)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
                    Text(stringResource(R.string.join_notice))
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Checkbox(checked = hide, onCheckedChange = { hide = it })
                        Text(stringResource(R.string.dont_show_again))
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = {
                    if (hide) prefs.edit().putBoolean(JOIN_NOTICE_HIDDEN, true).apply()
                    close()
                    go(way)
                }) { Text(stringResource(R.string.join_notice_go), color = palette.accent) }
            },
            dismissButton = { TextButton(onClick = close) { Text(stringResource(R.string.cancel)) } },
            containerColor = palette.surface,
            titleContentColor = palette.text,
            textContentColor = palette.textDim,
        )
    }
    return { way -> if (prefs.getBoolean(JOIN_NOTICE_HIDDEN, false)) go(way) else waiting = way }
}

/** The ways into a group that the notice comes before. */
internal enum class JoinWay { CODE, INVITATION }

private const val JOIN_NOTICE_HIDDEN = "joinNoticeHidden"
