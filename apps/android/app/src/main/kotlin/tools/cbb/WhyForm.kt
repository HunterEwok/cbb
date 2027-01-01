// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import cbb.api.v1.Screen
import cbb.api.v1.Why
import cbb.api.v1.WhyScreen
import tools.cbb.kit.Screens.WH

/**
 * The screen WH (docs/scenario.md): why this device does not sync, the reason
 * that stops the most first, and the button that helps. The core decides the
 * reasons; the app only says each code in its words, with the code itself
 * and the engine's words where [details] are on. [go] opens the screen that a
 * reason leads to, by its button: WH3 SV, WH6 MV, WH12 LV, and WH7 updates
 * CBB, where the app does that itself ([updates]).
 */
@Composable
internal fun WhyForm(screen: Screen?, problem: AppModel.Note?, details: Boolean, go: (String) -> Unit, updates: Boolean, press: Pressed) {
    EngineAway(screen)
    val reasons = screen?.why?.reasons
    when {
        reasons == null -> if (screen?.waits != Screen.Wait.What.ENGINE) CircularProgressIndicator(color = LocalPalette.current.accent)
        reasons.isEmpty() -> Card { Text("✓ " + stringResource(R.string.why_ok), fontWeight = FontWeight.SemiBold) }
        else -> {
            Card { Reason(screen, reasons.first(), main = true, details, go, updates, press) }
            if (reasons.size > 1) Card(title = stringResource(R.string.why_also)) { reasons.drop(1).forEach { Reason(screen, it, main = false, details, go, updates, press) } }
        }
    }
    Problem(WH.name, problem)
}

@Composable
private fun Reason(screen: Screen, row: WhyScreen.Row, main: Boolean, details: Boolean, go: (String) -> Unit, updates: Boolean, press: Pressed) {
    val palette = LocalPalette.current
    val why = row.why ?: return
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
        Column(Modifier.testTag("why-" + why.code).semantics(mergeDescendants = true) {}) {
            Text(
                whyTitle(why),
                style = if (main) MaterialTheme.typography.titleMedium else MaterialTheme.typography.bodyLarge,
                color = if (why.level == Why.Level.STOP) palette.danger else palette.text,
            )
            // The main device brings its group back instead of leaving it.
            val action = if (row.button == WH.restore) R.string.restore_group_device else whyAction(why)
            if (action != null) Hint(stringResource(action))
            if (details) {
                Text(
                    listOf(why.code, why.detail).filter { it.isNotEmpty() }.joinToString(": "),
                    style = MaterialTheme.typography.bodySmall, fontFamily = FontFamily.Monospace, color = palette.textDim,
                )
            }
        }
        val button = row.button
        if (button.isNotEmpty() && (updates || button != WH.update)) {
            val title = when (button) {
                WH.on -> R.string.turn_on
                WH.internetOn -> R.string.turn_internet
                WH.server -> R.string.kind_server
                WH.trust -> R.string.trust_network
                WH.restore -> R.string.restore_group_2
                WH.update -> R.string.update_cbb
                else -> R.string.leave_group
            }
            LogicButton(screen, button, stringResource(title), if (button == WH.leave) Look.DANGER else Look.QUIET) {
                if (button in LEADS) go(button) else press(button)
            }
        }
    }
}

private val LEADS = setOf(WH.server, WH.restore, WH.update, WH.leave)

/** What is wrong, in the app's words. */
@Composable
internal fun whyTitle(r: Why): String {
    val names = listed(r.devices.map { it.name.ifEmpty { it.id.hex() } })
    val device = r.device?.let { it.name.ifEmpty { it.id.hex() } }.orEmpty()
    val until = r.until_ms.takeIf { it > 0 }?.let(::dayAndTime)
    return when (r.code) {
        "not_in_group" -> stringResource(R.string.why_not_in_group_t)
        "removed" -> stringResource(R.string.why_removed_t)
        "group_closed" -> stringResource(R.string.why_group_closed_t)
        "key_copied" -> stringResource(R.string.why_key_copied_t)
        "behind" -> stringResource(R.string.why_behind_t)
        "sync_off" -> if (until == null) stringResource(R.string.why_sync_off_t) else stringResource(R.string.why_sync_off_until_t, until)
        "away_off" -> stringResource(R.string.why_away_off_t)
        "new_network" -> stringResource(R.string.why_new_network_t)
        "clock_off" -> stringResource(R.string.why_clock_off_t)
        "no_proof" -> stringResource(R.string.why_no_proof_t, r.value_)
        "not_met" -> stringResource(R.string.why_not_met_t, r.value_)
        "host_silent" -> if (device.isEmpty()) stringResource(R.string.why_host_silent_unknown_t) else stringResource(R.string.why_host_silent_t, device)
        "broken" -> stringResource(R.string.why_broken_t)
        "key_lost" -> stringResource(R.string.why_key_lost_t)
        "damaged" -> stringResource(R.string.why_damaged_t)
        "disk_full" -> stringResource(R.string.why_disk_full_t)
        "alone" -> stringResource(R.string.why_alone_t)
        "muted" -> if (until == null) stringResource(R.string.why_muted_t) else stringResource(R.string.why_muted_until_t, until)
        "group_older" -> stringResource(R.string.why_group_older_t)
        "newer" -> stringResource(R.string.why_newer_t)
        "devices_offline" -> stringResource(R.string.why_devices_offline_t, names)
        "devices_sync_off" -> stringResource(R.string.why_devices_sync_off_t, names)
        "devices_muted" -> stringResource(R.string.why_devices_muted_t, names)
        "update" -> stringResource(R.string.update_available, r.value_)
        "nothing_here" -> stringResource(R.string.why_nothing_here_t)
        // Without an address it is the project's own.
        "server" -> if (r.value_.isEmpty()) stringResource(R.string.cbbtools_does_not_answer) else stringResource(R.string.groups_server_does, r.value_)
        else -> r.code
    }
}

/** What to do, null when there is nothing to do. */
internal fun whyAction(r: Why): Int? = when (r.code) {
    "not_in_group", "removed" -> R.string.why_not_in_group_d
    "group_closed" -> R.string.why_group_closed_d
    "key_copied", "behind" -> R.string.why_behind_d
    "sync_off" -> R.string.why_sync_off_d
    "away_off" -> R.string.turn_internet_switch
    "new_network" -> R.string.why_new_network_d
    "clock_off" -> R.string.why_clock_off_d
    "no_proof" -> R.string.why_no_proof_d
    "not_met" -> R.string.why_not_met_d
    "host_silent" -> R.string.why_host_silent_d
    "broken" -> R.string.why_broken_d
    "damaged", "key_lost" -> R.string.why_key_lost_d
    "disk_full" -> R.string.why_disk_full_d
    "alone" -> R.string.why_alone_d
    "muted" -> R.string.why_muted_d
    "group_older" -> R.string.why_group_older_d
    "newer" -> R.string.why_newer_d
    "nothing_here" -> R.string.why_nothing_here_d
    "server" -> R.string.local_network_devices
    else -> null
}
