// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import cbb.api.v1.Copy
import cbb.api.v1.Endpoint
import cbb.api.v1.Error
import cbb.api.v1.Screen
import cbb.api.v1.ScreenPress
import cbb.api.v1.ServerScreen
import tools.cbb.kit.Screens.SV
import tools.cbb.kit.can
import tools.cbb.kit.has

/**
 * The screen SV (docs/scenario.md): the server through which the group syncs
 * over the internet, and on the main device its change, by the link that the
 * server printed.
 */
@Composable
internal fun ServerForm(model: AppModel?, screen: Screen, problem: AppModel.Note?, press: Pressed) {
    val at = screen.server ?: ServerScreen()
    EngineAway(screen)
    Now(at)
    Problem(SV.name, problem)
    val next = at.next
    if (next != null) Next(screen, next, press) else if (at.main) Change(model, screen, press)
}

/** The server of now, and how this device stands with it. */
@Composable
private fun Now(at: ServerScreen) {
    val palette = LocalPalette.current
    val server = at.server ?: Endpoint()
    Card {
        Fact(stringResource(R.string.kind_server), serverName(server))
        when {
            server.connected -> Fact(stringResource(R.string.state), stringResource(R.string.connected))
            server.error.isEmpty() -> Fact(stringResource(R.string.state), stringResource(R.string.connected_2))
            else -> Fact(stringResource(R.string.state), stringResource(R.string.does_not_answer), palette.danger)
        }
    }
    if (at.changed) {
        Text(
            "✓ " + stringResource(R.string.group_server_now),
            Modifier.testTag("SV.changed"), color = palette.accent,
        )
    }
    if (server.secret_path) {
        Hint(stringResource(R.string.link_server_secret), Modifier.testTag("SV.secret"))
    }
    if (!at.main) Hint(stringResource(R.string.server_changed_groups), Modifier.testTag("SV.main"))
}

/** The link of another server, and the way back to the project's. */
@Composable
private fun Change(model: AppModel?, screen: Screen, press: Pressed) {
    val context = LocalContext.current
    var typed by remember { mutableStateOf("") }
    var scans by remember { mutableStateOf(false) }
    val seen = remember { SeenCode() }
    val give = { text: String -> press(SV.link, ScreenPress(code = text)) }
    Card(title = stringResource(R.string.another_server)) {
        if (scans) {
            CodeCamera(model, stringResource(R.string.camera_denied)) { if (screen.can(SV.link) && seen.takes(it)) give(it) }
            LaunchedEffect(Unit) { seen.again() }
        } else if (hasCamera(context)) {
            QuietButton(stringResource(R.string.scan_qr), { scans = true }, Modifier.testTag("SV.scan"), screen.can(SV.link))
        }
        OutlinedTextField(
            typed, { typed = it }, Modifier.fillMaxWidth().testTag("SV.field"), maxLines = 4,
            label = { Text(stringResource(R.string.servers_link)) }, placeholder = { Text("cbb://server?…") },
            textStyle = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace),
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.None, autoCorrectEnabled = false, keyboardType = KeyboardType.Uri),
        )
        LogicButton(screen, SV.link, stringResource(R.string.join_notice_go), Look.ACCENT, fits = typed.isNotBlank()) {
            val link = typed
            typed = ""
            give(link)
        }
        if (screen.has(SV.project)) LogicButton(screen, SV.project, stringResource(R.string.back_cbbtools)) { press(SV.project) }
    }
    Hint(stringResource(R.string.server_own_prints))
}

/** What the change means, before the person says yes. */
@Composable
private fun Next(screen: Screen, next: ServerScreen.Next, press: Pressed) {
    Card(title = stringResource(R.string.change_groups_server_2)) {
        Fact(stringResource(R.string.new_server), if (next.project) PROJECT else next.address)
        Text(stringResource(R.string.every_device_group))
        val waits = screen.waits
        if (waits == Screen.Wait.What.SERVER) {
            Waiting(stringResource(R.string.away_connecting), Modifier.testTag("SV.wait"))
        } else if (waits != null && waits != Screen.Wait.What.ENGINE) {
            Waits(screen)
        }
        LogicButton(screen, SV.change, stringResource(R.string.change_server), Look.ACCENT) { press(SV.change) }
        LogicButton(screen, SV.stay, stringResource(R.string.cancel)) { press(SV.stay) }
    }
}

/** A name and what it is, in one line. */
@Composable
internal fun Fact(name: String, value: String, color: Color = LocalPalette.current.textDim) {
    Row(Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}, horizontalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
        Text(name)
        Text(value, Modifier.weight(1f), color = color, textAlign = TextAlign.End)
    }
}

private const val PROJECT = "cbb.tools"

/** The server as a person names it: the project's own by its site. */
internal fun serverName(server: Endpoint): String = if (server.project || server.endpoint.isEmpty()) PROJECT else server.endpoint

/** The link of a server, which Android opens in the app too (docs/scenario.md, ST7 and SV6). */
internal fun isServerLink(text: String): Boolean = text.startsWith("cbb://server?", ignoreCase = true)

/** Why the group stays on its server; null for another error. */
internal fun serverText(e: Error): Words? = when {
    e.code == "server_link/start" -> Words(R.string.link_server)
    e.code.startsWith("server_link/") -> Words(R.string.link_damaged_copy)
    else -> when (e.code) {
        "server/unreachable" -> Words(R.string.server_does_not_answer)
        "server/another" -> Words(R.string.another_server_answers)
        "server/old_http", "server/broken" -> Words(R.string.there_cbb_server)
        "server/full" -> Words(R.string.server_room_left)
        else -> null
    }
}
