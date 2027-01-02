// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import cbb.api.v1.Copy
import cbb.api.v1.ScreenOpen
import okio.ByteString.Companion.decodeHex
import tools.cbb.kit.Member
import tools.cbb.kit.Screens.DC

/**
 * The card of one device (docs/scenario.md, DC): what it is, then what the
 * shared logic says this phone may do with it, then the rest of what the group
 * knows of it. A page of its own on a phone; on a big screen a pane beside the
 * devices, which close hides.
 */
@Composable
internal fun DeviceDetail(model: AppModel, id: String, close: (() -> Unit)? = null, back: () -> Unit) {
    val d = model.devices.firstOrNull { it.id == id }
    // Removed here or by another admin: back to the devices.
    LaunchedEffect(d == null) { if (d == null) back() }
    if (d == null) return
    val open = remember(id) { ScreenOpen(screen = DC.name, device = id.decodeHex()) }
    Opens(model.screens, open)
    var pasting by rememberSaveable(id) { mutableStateOf(false) }
    var sending by remember(id) { mutableStateOf(false) }
    val content: @Composable ColumnScope.() -> Unit = {
        Header(d, close)
        // The screen of the device that the pane showed before is not this one's.
        val screen = model.screens[DC.name]?.takeIf { it.device?.device?.id == open.device }
        if (screen != null) {
            DeviceCard(screen, model.problem(screen), paste = { pasting = true }, files = { sending = true }) { button, with ->
                model.message = null
                model.screens.pressing(button, DC.name, with)
            }
        }
        model.message?.let { NoteText(it, dim = true) }
        More(d)
    }
    if (close == null) {
        Page(d.name, back, content)
    } else {
        Column(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(Tokens.spacingLarge),
            verticalArrangement = Arrangement.spacedBy(Tokens.spacingLarge),
            content = content,
        )
    }
    if (pasting) PastePage(model, d) { pasting = false }
    if (sending) SendFilesChoice(model, id) { sending = false }
}

/**
 * The card's head (docs/apps.md, Devices): the icon, the name, the online
 * dot and the badges (this device, main device, admin), and one line "system
 * · CBB version · where its keys are".
 */
@Composable
private fun Header(d: LiveGroup.Device, close: (() -> Unit)?) {
    val palette = LocalPalette.current
    Row(verticalAlignment = Alignment.Top) {
        DeviceIcon(d, 64.dp)
        Column(
            Modifier.weight(1f).padding(horizontal = Tokens.spacingMedium).semantics(mergeDescendants = true) {},
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Text(d.name, style = MaterialTheme.typography.titleLarge, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, maxLines = 2)
            FlowRow(itemVerticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                OnlineDot(d.online)
                Text(
                    stringResource(if (d.online) R.string.online else R.string.offline),
                    color = if (d.online) palette.accent else palette.textDim,
                )
                for (b in d.marks) Badge(stringResource(b))
            }
            val keys = stringResource(
                when (d.keys) {
                    "file" -> R.string.device_keys_file
                    "hardware" -> R.string.device_keys_hardware
                    "proven" -> R.string.device_keys_proven
                    else -> R.string.device_keys_unknown
                },
            )
            val line = listOfNotNull(d.systemWithVersion, d.device?.version?.let { "CBB $it" }, keys).joinToString(" · ")
            Text(line, style = MaterialTheme.typography.bodySmall, color = palette.textDim)
        }
        if (close != null) IconText("✕", stringResource(R.string.close), onClick = close)
    }
}

@Composable
private fun Badge(text: String) {
    val palette = LocalPalette.current
    Text(
        text,
        style = MaterialTheme.typography.labelSmall,
        color = palette.accent,
        modifier = Modifier.border(1.dp, palette.accent, RoundedCornerShape(50)).padding(horizontal = 6.dp, vertical = 1.dp),
    )
}

/** More: the rest of what the group knows of it, the MAC address and the ID among it. */
@Composable
private fun More(d: LiveGroup.Device) {
    // Open at first.
    var open by rememberSaveable { mutableStateOf(true) }
    val palette = LocalPalette.current
    Text(
        (if (open) "▾ " else "▸ ") + stringResource(R.string.more),
        color = palette.accent,
        modifier = Modifier.fillMaxWidth().heightIn(min = 44.dp).focusRing().toggleable(value = open, role = Role.Button) { open = it }
            .padding(vertical = Tokens.spacingSmall),
    )
    if (open) Summary(d)
}

/** A row of the summary: what it is, and its value. */
private data class Line(val label: String, val value: String, val mono: Boolean = false, val dim: Boolean = false)

/** What the group knows of it, a row each. */
@Composable
private fun Summary(d: LiveGroup.Device) {
    val palette = LocalPalette.current
    val lines = buildList {
        add(Line(stringResource(R.string.type), stringResource(d.kind.title)))
        add(Line(stringResource(R.string.role), stringResource(if (d.isRoot) R.string.root else if (d.admin) R.string.admin else R.string.role_member)))
        d.groupCopy?.let { add(Line(stringResource(R.string.copy_group), stringResource(if (it) R.string.up_date else R.string.out_date))) }
        val mac = d.device?.mac
        if (mac != null) {
            add(Line(stringResource(R.string.mac_address), mac, mono = true))
        } else if (d.kind == DeviceKind.PHONE || d.kind == DeviceKind.TABLET) {
            add(Line(stringResource(R.string.mac_address), stringResource(R.string.hidden_by_system), dim = true))
        }
        add(Line(stringResource(R.string.device_id), d.id, mono = true))
    }
    Column(Modifier.fillMaxWidth().card()) {
        lines.forEachIndexed { i, line ->
            if (i > 0) HorizontalDivider(color = palette.line)
            Row(
                Modifier.fillMaxWidth().heightIn(min = 44.dp).padding(horizontal = Tokens.spacingMedium).semantics(mergeDescendants = true) {},
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(line.label, color = palette.textDim, modifier = Modifier.padding(end = Tokens.spacingMedium))
                Text(
                    line.value,
                    fontFamily = if (line.mono) FontFamily.Monospace else null,
                    color = if (line.dim) palette.textDim else Color.Unspecified,
                    textAlign = TextAlign.End,
                    modifier = Modifier.weight(1f),
                )
            }
        }
    }
}
