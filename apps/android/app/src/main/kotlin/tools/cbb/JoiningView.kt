// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.text.format.DateFormat
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import cbb.api.v1.DeviceKind
import cbb.api.v1.JoiningScreen
import cbb.api.v1.KeyLevel
import cbb.api.v1.Screen
import cbb.api.v1.ScreenPress
import java.security.Key
import java.util.Date
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import tools.cbb.kit.Screens.AD
import tools.cbb.kit.Screens.IN
import tools.cbb.kit.Screens.JI
import tools.cbb.kit.Screens.JN
import tools.cbb.kit.can
import tools.cbb.kit.has

/** The button that takes a code on a screen of a device that joins. */
internal fun codeButton(screen: String): String = when (screen) {
    AD.name -> AD.code
    JI.name -> JI.code
    else -> JN.code
}

/** The title of such a screen. */
@StringRes
internal fun joiningTitle(screen: String): Int = when (screen) {
    AD.name -> R.string.add_device
    IN.name -> R.string.invite_send
    JI.name -> R.string.invitation_join
    else -> R.string.join_group
}

/** The links that the system opens in the app (docs/scenario.md, ST7 and SV6). */
internal object JoiningLink {
    /**
     * The screen that takes the code of the link: that of a new device AD,
     * that of a main device JN, an invitation JI. Null for another link.
     */
    fun screen(link: String): String? {
        val text = link.lowercase()
        return when {
            text.startsWith("cbb://joiner?") || text.startsWith("cbb://watch?") -> AD.name
            text.startsWith("cbb://pair?") -> JN.name
            text.startsWith("cbb://join#") -> JI.name
            else -> null
        }
    }
}

/**
 * The screens of a device that joins (docs/scenario.md): AD and IN on the
 * device that lets it in, JN and JI on the new one.
 */
@Composable
internal fun JoiningView(model: AppModel?, screen: Screen, problem: AppModel.Note?, describe: (Exception) -> AppModel.Note, press: Pressed) {
    val at = screen.joining ?: return
    val context = LocalContext.current
    val invites = screen.name == IN.name
    val seen = remember { SeenCode() }
    // Why a file with an invitation does not read.
    var unread by remember(screen.version) { mutableStateOf<AppModel.Note?>(null) }
    val code = codeButton(screen.name)
    val give = { text: String -> press(code, ScreenPress(code = text)) }
    // The person goes on: the camera may read the same code again.
    val go = { name: String ->
        seen.forget()
        press(name)
    }
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) {
            try {
                give(InvitationFile.read(context, uri))
            } catch (e: Exception) {
                unread = describe(e)
            }
        }
    }
    Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(Tokens.spacingLarge)) {
        when (at.step) {
            JoiningScreen.Step.TAKE -> {
                if (at.camera) {
                    DisposableEffect(Unit) {
                        seen.again()
                        onDispose {}
                    }
                    CodeCamera(model, stringResource(R.string.camera_denied)) { if (screen.can(code) && seen.takes(it)) give(it) }
                }
                Hint(stringResource(takeHint(screen.name, at.camera)), align = TextAlign.Center)
                if (at.admin) GoesToMain(screen.name, at)
                Others(screen, go)
            }
            JoiningScreen.Step.SHOW -> if (invites) Invitation(at) else OwnCode(screen, at, go)
            JoiningScreen.Step.INVITATION -> {
                Heading(stringResource(R.string.invitation_title))
                Hint(stringResource(R.string.join_only_if), align = TextAlign.Center)
                Hint(stringResource(R.string.device_syncs_through), align = TextAlign.Center)
                LogicButton(screen, JI.join, stringResource(R.string.invitation_accept), Look.ACCENT) { go(JI.join) }
                LogicButton(screen, JI.decline, stringResource(R.string.invitation_decline)) { go(JI.decline) }
            }
            JoiningScreen.Step.SEND -> {
                GoesToMain(screen.name, at)
                LogicButton(screen, AD.send, stringResource(R.string.send_code), Look.ACCENT) { go(AD.send) }
            }
            JoiningScreen.Step.ASKS -> Asks(screen, at, go)
            JoiningScreen.Step.FINGERPRINT -> {
                Heading(stringResource(R.string.key_fingerprint))
                Compared(screen.name, at.fingerprint)
                Hint(stringResource(R.string.whoever_invited_you), align = TextAlign.Center)
            }
            else -> {}
        }
        Problem(screen.name, unread ?: problem)
        screen.waits?.let { Waiting(waiting(screen, at, it), Modifier.testTag("${screen.name}.wait")) }
        if (at.strange) StrangeNetwork(screen, at, go)
        // The button of a screen that is over.
        listOf(AD.again, IN.again, JN.again, JI.again).firstOrNull { screen.has(it) }?.let {
            LogicButton(screen, it, stringResource(if (invites) R.string.new_invitation else R.string.try_again), Look.ACCENT) { go(it) }
        }
        if (screen.has(JN.newDigits)) LogicButton(screen, JN.newDigits, stringResource(R.string.join_new_digits), Look.ACCENT) { go(JN.newDigits) }
        // Before a code is sent only a link may bring another.
        if ((at.step == JoiningScreen.Step.TAKE || at.step == JoiningScreen.Step.SHOW) && screen.has(code)) {
            CodeField(screen, code, give)
            if (screen.name == JI.name) {
                QuietButton(stringResource(R.string.invitation_open_file), { picker.launch(arrayOf("*/*")) }, Modifier.testTag("JI.file"), screen.can(code))
            }
        }
    }
}

@StringRes
private fun takeHint(screen: String, camera: Boolean): Int = when (screen) {
    JI.name -> if (camera) R.string.invitation_scan_hint else R.string.paste_invitations_text
    AD.name -> if (camera) R.string.add_scan_hint else R.string.new_device_choose
    else -> R.string.join_on_main
}

@Composable
private fun GoesToMain(screen: String, at: JoiningScreen) {
    Text(stringResource(R.string.code_goes_confirm, at.main), textAlign = TextAlign.Center, modifier = Modifier.testTag("$screen.main"))
}

/** The camera and this device's own code, where the other one shows. */
@Composable
private fun Others(screen: Screen, go: (String) -> Unit) {
    val context = LocalContext.current
    for (own in listOf(AD.ownCode, JN.ownCode)) {
        if (screen.has(own)) LogicButton(screen, own, stringResource(R.string.show_qr)) { go(own) }
    }
    for (scan in listOf(AD.scan, JN.scan, JI.scan)) {
        if (screen.has(scan) && hasCamera(context)) LogicButton(screen, scan, stringResource(R.string.scan_qr)) { go(scan) }
    }
}

/** This device's own code; a new one's digits too, unless they are of no use any more. */
@Composable
private fun OwnCode(screen: Screen, at: JoiningScreen, go: (String) -> Unit) {
    val code = at.code ?: return
    Code(screen.name, code.qr, stringResource(R.string.join_qr_label))
    if (code.digits.isNotEmpty()) {
        val spoken = code.digits.toList().joinToString(" ")
        SelectionContainer {
            Text(
                grouped(code.digits),
                style = MaterialTheme.typography.headlineLarge,
                fontFamily = FontFamily.Monospace,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.testTag("${screen.name}.digits").semantics { contentDescription = spoken },
            )
        }
    }
    Hint(
        stringResource(
            if (screen.name == AD.name) R.string.add_code_hint
            else R.string.join_code_hint,
        ),
        align = TextAlign.Center,
    )
    if (code.expires_ms > 0) {
        val clock = LocalClock.current
        var now by remember { mutableLongStateOf(clock()) }
        LaunchedEffect(code.expires_ms) {
            while (true) {
                now = clock()
                delay(1_000)
            }
        }
        val minutes = ((code.expires_ms - now + 59_999) / 60_000).coerceAtLeast(0)
        Hint(stringResource(R.string.code_valid_more, minutes))
    }
    Others(screen, go)
}

/** Eight digits in two groups. */
internal fun grouped(digits: String): String = if (digits.length == 8) digits.take(4) + " " + digits.takeLast(4) else digits

/** The invitation that this device sends. */
@Composable
private fun Invitation(at: JoiningScreen) {
    val context = LocalContext.current
    val code = at.code ?: return
    Code(IN.name, code.invite, stringResource(R.string.invite_qr_label))
    Hint(stringResource(R.string.new_device_open), align = TextAlign.Center)
    if (code.expires_ms > 0) {
        Hint(stringResource(R.string.works_once_until, DateFormat.getTimeFormat(context).format(Date(code.expires_ms))), align = TextAlign.Center)
    }
    if (at.secret_path) {
        Text(
            stringResource(R.string.invite_own_server),
            textAlign = TextAlign.Center,
            modifier = Modifier.testTag("IN.secret"),
        )
    }
    DisposableEffect(code.invite) { onDispose { InvitationFile.remove(context) } }
    AccentButton(stringResource(R.string.invite_share), { InvitationFile.share(context, code.invite) }, Modifier.testTag("IN.share"))
}

/** Who wants to join: what the admin and the device itself say stands over the buttons. */
@Composable
private fun Asks(screen: Screen, at: JoiningScreen, go: (String) -> Unit) {
    val asks = at.asks ?: return
    val invites = screen.name == IN.name
    val by = asks.accepted_by
    Heading(stringResource(if (invites) R.string.accept else R.string.join_add_name, asks.name))
    if (by != null) Text(stringResource(R.string.forwarded, by.name), textAlign = TextAlign.Center, modifier = Modifier.testTag("AD.by"))
    Hint(stringResource(R.string.join_says, stringResource(saidKind(asks.kind)), stringResource(saidKey(asks.key))), align = TextAlign.Center)
    if (asks.fingerprint.isNotEmpty()) {
        Hint(stringResource(R.string.used_invitation_accept), align = TextAlign.Center)
        Compared(screen.name, asks.fingerprint)
    }
    if (asks.then_alone && by != null) {
        Text(stringResource(R.string.next_devices_come, by.name), textAlign = TextAlign.Center, modifier = Modifier.testTag("AD.alone"))
    }
    if (invites) {
        LogicButton(screen, IN.accept, stringResource(R.string.accept_2), Look.ACCENT) { go(IN.accept) }
        LogicButton(screen, IN.decline, stringResource(R.string.invitation_decline)) { go(IN.decline) }
    } else {
        LogicButton(screen, AD.add, stringResource(R.string.add), Look.ACCENT) { go(AD.add) }
        LogicButton(screen, AD.refuse, stringResource(if (by != null) R.string.dont_add else R.string.cancel)) { go(AD.refuse) }
    }
}

@StringRes
internal fun saidKind(kind: DeviceKind): Int = when (kind) {
    DeviceKind.COMPUTER -> R.string.kind_desktop
    DeviceKind.PHONE -> R.string.kind_phone
    DeviceKind.WATCH -> R.string.kind_watch
    DeviceKind.SMALL -> R.string.kind_board
    else -> R.string.kind_unknown
}

@StringRes
private fun saidKey(key: KeyLevel): Int = when (key) {
    KeyLevel.KEY_FILES -> R.string.device_keys_file
    KeyLevel.KEY_HARDWARE -> R.string.device_keys_hardware
    else -> R.string.device_keys_unknown
}

/** New devices on a network of this computer do not find it; the person may trust that network. */
@Composable
private fun StrangeNetwork(screen: Screen, at: JoiningScreen, go: (String) -> Unit) {
    Column(Modifier.testTag("AD.strange"), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
        // As a failure, it says so already.
        if (at.step == JoiningScreen.Step.SHOW) {
            Text(stringResource(R.string.computer_network_none), textAlign = TextAlign.Center)
        }
        Hint(stringResource(R.string.why_new_network_d), align = TextAlign.Center)
        LogicButton(screen, AD.trust, stringResource(R.string.trust_network)) { go(AD.trust) }
    }
}

/** The code of the other device, typed or pasted. */
@Composable
private fun CodeField(screen: Screen, button: String, give: (String) -> Unit) {
    var typed by remember { mutableStateOf("") }
    val adds = screen.name == AD.name
    val byInvitation = screen.name == JI.name
    val able = screen.can(button) && typed.isNotBlank()
    val go = {
        val text = typed
        typed = ""
        give(text)
    }
    OutlinedTextField(
        value = typed,
        onValueChange = { typed = it },
        label = { Text(stringResource(if (adds) R.string.add_code_field else if (byInvitation) R.string.invitation_text else R.string.join_code_field)) },
        placeholder = { Text(if (byInvitation) "cbb://join#…" else if (adds) "cbb://joiner?…" else "cbb://pair?…") },
        textStyle = MaterialTheme.typography.bodyLarge.copy(fontFamily = FontFamily.Monospace),
        keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.None, autoCorrectEnabled = false, imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = { if (able) go() }),
        maxLines = 4,
        modifier = Modifier.fillMaxWidth().testTag("${screen.name}.field"),
    )
    LogicButton(screen, button, stringResource(if (adds) R.string.add else if (byInvitation) R.string.join_notice_go else R.string.invitation_accept), Look.ACCENT, fits = typed.isNotBlank(), press = go)
}

/** What the screen waits for. */
@Composable
private fun waiting(screen: Screen, at: JoiningScreen, what: Screen.Wait.What): String = when (what) {
    Screen.Wait.What.LOOKS -> stringResource(R.string.join_looking)
    Screen.Wait.What.ADDS -> stringResource(R.string.join_waiting, at.name)
    Screen.Wait.What.SERVER -> stringResource(R.string.invitation_connecting)
    Screen.Wait.What.MAIN_AWAY -> stringResource(R.string.open_cbb, at.main)
    Screen.Wait.What.MAIN_LOOKS -> stringResource(R.string.looking_new_device, at.main)
    Screen.Wait.What.MAIN_ASKS ->
        if (at.admin && at.name.isNotEmpty()) stringResource(R.string.confirm, at.name, at.main) else stringResource(R.string.join_confirm)
    else -> stringResource(
        if (what == Screen.Wait.What.MOMENT && screen.name == IN.name && at.step == JoiningScreen.Step.WAITS) R.string.opening_invitation_groups else waitText(what),
    )
}

@Composable
private fun Heading(text: String) {
    Text(text, style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center)
}

/** A fingerprint of a key, which two people compare. */
@Composable
private fun Compared(screen: String, fingerprint: String) {
    SelectionContainer {
        Text(
            fingerprint,
            style = MaterialTheme.typography.titleLarge,
            fontFamily = FontFamily.Monospace,
            fontWeight = FontWeight.Bold,
            textAlign = TextAlign.Center,
            modifier = Modifier.testTag("$screen.fingerprint"),
        )
    }
}

@Composable
private fun Code(screen: String, text: String, label: String) {
    if (text.isEmpty()) return
    QrCode(
        text,
        Modifier.widthIn(max = 280.dp).fillMaxWidth().aspectRatio(1f)
            .clip(RoundedCornerShape(LocalStyle.current.radiusCard)).background(Color.White).padding(Tokens.spacingMedium)
            .testTag("$screen.qr").semantics { contentDescription = label },
    )
}

/** What the button that leaves a joining screen says: "Close" once the other side goes on without it, "Cancel" before. */
@Composable
internal fun joiningLeaves(screen: Screen): String {
    val done = screen.name == IN.name || screen.joining?.admin == true || screen.joining?.asks?.accepted_by != null
    return stringResource(if (done) R.string.close else R.string.cancel)
}
