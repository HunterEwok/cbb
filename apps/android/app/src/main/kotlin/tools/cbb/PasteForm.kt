// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.ClipboardManager
import android.content.Context
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import cbb.api.v1.Screen
import cbb.api.v1.ScreenOpen
import cbb.api.v1.ScreenPress
import kotlinx.coroutines.launch
import okio.ByteString.Companion.decodeHex
import tools.cbb.kit.Screens.PS
import tools.cbb.kit.can

/** The page of PS: what the person puts where they write on a computer (docs/design.md, "Remote paste"). */
@Composable
internal fun PastePage(model: AppModel, device: LiveGroup.Device, close: () -> Unit) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val open = remember(device.id) { ScreenOpen(screen = PS.name, device = device.id.decodeHex()) }
    Opens(model.screens, open)
    val screen = model.screens[PS.name] ?: Screen(name = PS.name)
    // Why what the person chose could not be read.
    var unread by remember { mutableStateOf<AppModel.Note?>(null) }
    // The app reads what the person chose, before the press.
    var reading by remember { mutableStateOf(false) }
    val done = screen.paste?.done == true
    LaunchedEffect(done) { if (done) close() }
    Over(stringResource(R.string.paste_on_title, device.name), stringResource(R.string.cancel), "PS.close", left = close, secure = true) {
        PasteForm(screen, device.name, unread ?: model.problem(screen), reading, paste = { given ->
            unread = null
            // An empty field sends what the phone's clipboard holds.
            val what = if (given.text.isEmpty()) given.copy(text = clipText(context).orEmpty()) else given
            model.screens.pressing(PS.paste, PS.name, ScreenPress(paste = what))
        }) { uris, enter ->
            unread = null
            reading = true
            scope.launch {
                unread = model.pasteFiles(uris, enter)
                reading = false
            }
        }
    }
}

/** What the clipboard holds as text; the app may read it while it is in front. */
private fun clipText(context: Context): String? =
    context.getSystemService(ClipboardManager::class.java)?.primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(context)?.toString()

/**
 * The screen PS (docs/scenario.md): a text, pictures or files for the place
 * where the person writes on a device, with Enter after it if asked.
 */
@Composable
internal fun PasteForm(
    screen: Screen,
    device: String,
    problem: AppModel.Note?,
    busy: Boolean,
    paste: (ScreenPress.Paste) -> Unit,
    files: (List<Uri>, enter: Boolean) -> Unit,
) {
    var text by remember { mutableStateOf("") }
    var enter by remember { mutableStateOf(false) }
    var secret by remember { mutableStateOf(false) }
    val waits = busy || screen.wait != null
    val photos = rememberLauncherForActivityResult(ActivityResultContracts.PickMultipleVisualMedia()) { if (it.isNotEmpty()) files(it, enter) }
    val any = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { if (it.isNotEmpty()) files(it, enter) }
    OutlinedTextField(
        value = text, onValueChange = { text = it }, minLines = 3, maxLines = 10,
        label = { Text(stringResource(R.string.paste_text)) },
        keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.None, autoCorrectEnabled = false),
        modifier = Modifier.fillMaxWidth().testTag("PS.text"),
    )
    // Why the computer did not take it, right under the text, where the
    // keyboard does not hide it.
    if (!waits) Problem(PS.name, problem)
    LogicButton(screen, PS.paste, stringResource(R.string.paste), Look.ACCENT, fits = !busy) { paste(ScreenPress.Paste(text = text, secret = secret, enter = enter)) }
    if (waits) Waiting(stringResource(waitText(screen.waits ?: Screen.Wait.What.MOMENT)), Modifier.testTag("PS.wait"))
    Hint(stringResource(R.string.goes_where_s, screen.about.ifEmpty { device }))
    SwitchRow(stringResource(R.string.paste_enter), enter) { enter = it }
    SwitchRow(stringResource(R.string.paste_secret), secret) { secret = it }
    Hint(stringResource(R.string.paste_note))
    val able = !waits && screen.can(PS.files)
    QuietButton(stringResource(R.string.paste_picture), { photos.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }, Modifier.testTag("PS.photo"), able)
    QuietButton(stringResource(R.string.paste_files), { any.launch(arrayOf("*/*")) }, Modifier.testTag(PS.files), able)
    Hint(stringResource(R.string.picture_files_go))
}

/** A switch with its name, one control for the whole row. */
@Composable
internal fun SwitchRow(title: String, on: Boolean, modifier: Modifier = Modifier, enabled: Boolean = true, change: (Boolean) -> Unit) {
    Row(
        modifier.fillMaxWidth().heightIn(min = 48.dp).focusRing().toggleable(value = on, enabled = enabled, role = Role.Switch, onValueChange = change),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(title, Modifier.weight(1f), color = LocalPalette.current.text)
        Switch(checked = on, onCheckedChange = null, enabled = enabled)
    }
}
