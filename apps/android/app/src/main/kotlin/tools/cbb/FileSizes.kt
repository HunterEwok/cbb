// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.icu.text.MeasureFormat
import android.icu.util.Measure
import android.icu.util.MeasureUnit
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import cbb.api.v1.Settings as EngineSettings
import cbb.api.v1.SettingsSet
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/** What the person may choose, in bytes: 25 MB to 1 GB, the most that goes at once. */
private val SIZES = listOf(25L, 50L, 100L, 250L, 500L, 1024L).map { it shl 20 }

/**
 * How large the files may be that this device sends or takes at once, in
 * Settings. [settings] reads the engine's settings, after it took the change.
 */
@Composable
internal fun FileSizesSection(settings: suspend (SettingsSet?) -> EngineSettings, describe: (Exception) -> AppModel.Note) {
    val scope = rememberCoroutineScope()
    var now by remember { mutableStateOf<EngineSettings?>(null) }
    var problem by remember { mutableStateOf<AppModel.Note?>(null) }
    suspend fun ask(change: SettingsSet?) {
        try {
            now = settings(change)
            problem = null
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            problem = describe(e)
        }
    }
    LaunchedEffect(Unit) { ask(null) }
    Section(stringResource(R.string.size_files)) {
        Column(Modifier.padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
            SizeRow(stringResource(R.string.local_network), now?.max_copy, "max-copy") { scope.launch { ask(SettingsSet(max_copy = it)) } }
            SizeRow(stringResource(R.string.over_internet), now?.max_copy_away, "max-copy-away") { scope.launch { ask(SettingsSet(max_copy_away = it)) } }
            problem?.let { NoteText(it) }
            Hint(stringResource(R.string.most_device_sends))
        }
    }
}

/** One of the two, with the sizes in a menu. */
@Composable
private fun SizeRow(title: String, value: Long?, tag: String, set: (Long) -> Unit) {
    val context = LocalContext.current
    var open by remember { mutableStateOf(false) }
    Box {
        Row(
            Modifier.testTag(tag).fillMaxWidth().heightIn(min = 48.dp).focusRing().clickable(value != null, role = Role.DropdownList) { open = true },
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Tokens.spacingMedium),
        ) {
            Text(title, Modifier.weight(1f))
            Text(value?.let { sizeText(context, it) } ?: "…", color = LocalPalette.current.accent)
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            // One that the command line set may be none of these.
            for (n in (SIZES + listOfNotNull(value)).distinct().sorted()) {
                DropdownMenuItem(
                    text = { Text(sizeText(context, n), fontWeight = if (n == value) FontWeight.Bold else FontWeight.Normal) },
                    onClick = {
                        open = false
                        if (n != value) set(n)
                    },
                )
            }
        }
    }
}

/** In the units that the choices are whole in, which the system's own formatter does not count by. */
private fun sizeText(context: Context, bytes: Long): String {
    val mega = bytes.toDouble() / (1 shl 20)
    val size = if (mega >= 1024) Measure(mega / 1024, MeasureUnit.GIGABYTE) else Measure(mega, MeasureUnit.MEGABYTE)
    return MeasureFormat.getInstance(context.resources.configuration.locales[0], MeasureFormat.FormatWidth.SHORT).format(size)
}
