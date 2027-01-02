// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.core.content.edit
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import cbb.api.v1.HomeScreen
import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import tools.cbb.kit.Screens.AD
import tools.cbb.kit.Screens.GC
import tools.cbb.kit.Screens.JI
import tools.cbb.kit.Screens.JN
import tools.cbb.kit.Screens.MV
import tools.cbb.kit.Screens.SV

/** Picks the screen, and asks once for the local network, which finding the computers needs on Android 17. */
@Composable
fun Root(model: AppModel) {
    AppTheme(model.theme, model.appearance) {
        AppBackground {
            val locked = model.entry.locked
            LaunchedEffect(model.link, locked) {
                val link = model.link ?: return@LaunchedEffect
                if (locked) return@LaunchedEffect
                model.link = null
                model.open(link)
            }
            LocalNetworkPermission(model)
            Box(Modifier.safeDrawingPadding()) {
                when (model.phase) {
                    AppModel.Phase.START -> StartScreen(model)
                    AppModel.Phase.HOME -> HomeScreen(model)
                }
            }
            Overs(model)
            // While the phone leaves or closes the group, the old screen goes at once.
            model.covering?.let { CoverScreen(it) }
            // These come by themselves, so they wait for the person; whatever
            // was open stays as it was, under the lock.
            if (locked) {
                AppBackground {}
                LockOver(model.entry)
            } else {
                OwnOvers(model)
            }
        }
    }
}

/** What runs, as "Leaving the group…", with a spinner over the whole screen. */
@Composable
internal fun CoverScreen(text: Int) {
    val palette = LocalPalette.current
    Box(Modifier.fillMaxSize().background(palette.background).semantics(mergeDescendants = true) {}, contentAlignment = Alignment.Center) {
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
            CircularProgressIndicator(color = palette.accent)
            Text(stringResource(text), style = MaterialTheme.typography.titleMedium, color = palette.text)
        }
    }
}

/** The permission for devices on the local network: Android 17 asks for it before mDNS and the connections to the computers work. */
@Composable
private fun LocalNetworkPermission(model: AppModel) {
    if (Build.VERSION.SDK_INT < 37) return
    val context = LocalContext.current
    val permission = "android.permission.ACCESS_LOCAL_NETWORK"
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) model.group.reconnect()
    }
    LaunchedEffect(Unit) {
        if (ContextCompat.checkSelfPermission(context, permission) != PackageManager.PERMISSION_GRANTED) launcher.launch(permission)
    }
}

// Start

/**
 * No group yet (docs/scenario.md, ST): settings and the language at the
 * top, the logo, "Create a group", "Join a group", "Join with an
 * invitation", and small the way back with the recovery key.
 */
@Composable
private fun StartScreen(model: AppModel) {
    val palette = LocalPalette.current
    var settings by rememberSaveable { mutableStateOf(false) }
    val join = rememberJoinNotice { model.join(it) }
    LaunchedEffect(Unit) { model.prepare() }
    // A link opened in the app (AppModel.open): the code of a device that
    // joins adds it here, that of a main device and an invitation join.
    LaunchedEffect(model.linked) {
        val link = model.linked ?: return@LaunchedEffect
        model.linked = null
        if (link.screen == AD.name || model.joins != null) model.join(link) else join(link)
    }
    if (settings) {
        SettingsScreen(model) { settings = false }
        return
    }
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(Tokens.spacingLarge),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(Tokens.spacingLarge),
    ) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            StartLanguageMenu(model)
            Spacer(Modifier.weight(1f))
            IconText("⚙", stringResource(R.string.settings)) { settings = true }
        }
        Spacer(Modifier.heightIn(min = Tokens.spacingLarge))
        Text(
            stringResource(R.string.app_name),
            style = MaterialTheme.typography.headlineLarge,
            fontFamily = FontFamily.Monospace,
            fontWeight = FontWeight.Bold,
            color = palette.accent,
        )
        Text(stringResource(R.string.full_name), fontFamily = FontFamily.Monospace, color = palette.accent)
        Text(stringResource(R.string.tagline), textAlign = TextAlign.Center, color = palette.textDim)
        // Why the phone is here again.
        when (model.over) {
            "removed" -> R.string.start_removed
            "group_closed" -> R.string.start_group_closed
            else -> null
        }?.let { Text(stringResource(it), textAlign = TextAlign.Center, color = palette.textDim) }
        // Files that came before the phone left its group.
        HomeFiles(model)
        if (model.isTv) {
            // A TV has no camera to scan a code: it shows its own and eight
            // digits.
            Spacer(Modifier.heightIn(min = Tokens.spacingLarge))
            AccentButton(stringResource(R.string.join_tv), onClick = { join(AppModel.Joins(JN.name)) }, modifier = Modifier.widthIn(max = 480.dp))
            Text(stringResource(R.string.join_on_main), textAlign = TextAlign.Center, color = palette.textDim)
            model.message?.let { NoteText(it) }
            return@Column
        }
        Spacer(Modifier.heightIn(min = Tokens.spacingLarge))
        AccentButton(stringResource(R.string.create_group), onClick = { model.createGroup() }, enabled = !model.busy, modifier = Modifier.widthIn(max = 480.dp))
        MainKeyNote(model)
        QuietButton(stringResource(R.string.join_group), onClick = { join(AppModel.Joins(JN.name)) }, modifier = Modifier.widthIn(max = 480.dp))
        QuietButton(stringResource(R.string.invitation_join), onClick = { join(AppModel.Joins(JI.name)) }, modifier = Modifier.widthIn(max = 480.dp))
        // The group comes back on this phone without joining it first (ST9).
        TextButton(onClick = { model.openMove() }, modifier = Modifier.testTag(MV.name).focusRing(), enabled = !model.busy) {
            Text(stringResource(R.string.restore_group), color = palette.textDim)
        }
        model.message?.let { NoteText(it) }
    }
}

/**
 * Under Create a group (docs/apps.md, "Big screens"): the device that makes
 * the group holds its main key. One that guards its keys less well than a
 * phone says so; a tablet that guards them well says which device is best.
 */
@Composable
internal fun MainKeyNote(model: AppModel, hint: Boolean = true) {
    LaunchedEffect(Unit) { model.checkKeys() }
    val palette = LocalPalette.current
    val tablet = LocalConfiguration.current.smallestScreenWidthDp >= 600
    val text = when {
        model.guardsLikeAPhone == false -> R.string.key_guard_weak
        hint && tablet && model.guardsLikeAPhone == true -> R.string.create_group_main_hint
        else -> return
    }
    Text(
        stringResource(text),
        textAlign = TextAlign.Center,
        style = MaterialTheme.typography.bodySmall,
        color = if (text == R.string.key_guard_weak) palette.danger else palette.textDim,
        modifier = Modifier.widthIn(max = 480.dp),
    )
}

/** The language menu across from the gear: the system's language or one of the translations. */
@Composable
private fun StartLanguageMenu(model: AppModel) {
    val activity = LocalActivity.current
    var open by remember { mutableStateOf(false) }
    Box {
        IconText("🌐", stringResource(R.string.language)) { open = true }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            for (l in listOf(LanguageChoice.SYSTEM) + LanguageChoice.translations) {
                DropdownMenuItem(text = { Text(l.ownName ?: stringResource(R.string.language_system)) }, onClick = {
                    open = false
                    model.settings.language = l
                    activity?.recreate()
                })
            }
        }
    }
}

/** A QR code drawn module by module, black on the white behind it. */
@Composable
internal fun QrCode(text: String, modifier: Modifier) {
    val matrix = remember(text) {
        QRCodeWriter().encode(text, BarcodeFormat.QR_CODE, 0, 0, mapOf(EncodeHintType.ERROR_CORRECTION to ErrorCorrectionLevel.M, EncodeHintType.MARGIN to 0))
    }
    Canvas(modifier) {
        val n = matrix.width
        val cell = minOf(size.width, size.height) / n
        for (y in 0 until n) for (x in 0 until n) {
            if (matrix[x, y]) drawRect(Color.Black, Offset(x * cell, y * cell), Size(cell + 0.5f, cell + 0.5f))
        }
    }
}

// Dialogs (Home.kt and DeviceDetail.kt have the pages)

@Composable
internal fun Confirm(title: String, body: String, action: String, dismiss: () -> Unit, confirm: () -> Unit) {
    val palette = LocalPalette.current
    AlertDialog(
        onDismissRequest = dismiss,
        title = { Text(title) },
        text = { Text(body) },
        confirmButton = {
            TextButton(onClick = {
                dismiss()
                confirm()
            }) { Text(action, color = palette.danger) }
        },
        dismissButton = { TextButton(onClick = dismiss) { Text(stringResource(R.string.cancel)) } },
        containerColor = palette.surface,
        titleContentColor = palette.text,
        textContentColor = palette.textDim,
    )
}

// Settings

/**
 * Settings (docs/apps.md, Settings): the basic ones first (the look,
 * notifications, sending copies by themselves, the watch, the recovery key
 * on the root), then the switch for the advanced ones (the
 * group's rules for admins), leaving the group and about. No long text
 * under an item: a tip says it once, until it is closed.
 */
@Composable
internal fun SettingsScreen(model: AppModel, back: () -> Unit) {
    BackHandler { back() }
    Page(stringResource(R.string.settings), back) { SettingsContent(model, null) }
}

/**
 * Settings' sections: all of them on their page, or one part of them,
 * which a big screen opens beside its sidebar (docs/apps.md, "Big
 * screens"); a part shows its sections whether the advanced ones are on or
 * not.
 */
@Composable
internal fun ColumnScope.SettingsContent(model: AppModel, part: SettingsPart?) {
    val palette = LocalPalette.current
    val context = LocalContext.current
    val home = model.phase == AppModel.Phase.HOME
    var advanced by remember { mutableStateOf(model.settings.advanced) }
    fun shows(p: SettingsPart) = part == null || part == p
    // An advanced section: on the page while the switch is on, or in its part.
    fun more(p: SettingsPart) = if (part == null) home && advanced else part == p
    run {
        if (shows(SettingsPart.LOOK)) Section(stringResource(R.string.appearance)) { Appearance(model) }
        if (shows(SettingsPart.NOTIFICATIONS)) {
            if (home) Notifications(model.notifier)
            // A TV sends no copies of its own: the service there is only the paste target.
            if (home && !model.isTv) AutoSend()
        }
        // What the last change made here said, a refusal above all: Settings shows it, not only Home behind it.
        model.message?.let { note ->
            Row(Modifier.fillMaxWidth().card().padding(Tokens.spacingMedium), verticalAlignment = Alignment.Top) {
                Box(Modifier.weight(1f)) { NoteText(note) }
                IconText("✕", stringResource(R.string.close), small = true) { model.message = null }
            }
        }
        if (home && (part == null || part == SettingsPart.GROUP)) ServerRow(model)
        if (part == null && home) {
            Row(
                Modifier.fillMaxWidth().card().focusRing().clickable(role = Role.Switch) {
                    advanced = !advanced
                    model.settings.advanced = advanced
                }.padding(Tokens.spacingMedium),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(stringResource(R.string.advanced_settings), modifier = Modifier.weight(1f), fontWeight = FontWeight.SemiBold)
                Switch(checked = advanced, onCheckedChange = null)
            }
        }
        if (more(SettingsPart.WHY)) WhySection(model)
        if (more(SettingsPart.SHARE) && !model.isTv) ShareAsk(model)
        if (more(SettingsPart.GROUP)) {
            FileSizesSection(settings = { withContext(Dispatchers.IO) { model.group.settings(it) } }, describe = { model.describe(it) })
            model.ttlMS?.let { LifetimeSection(model, it) }
            if (model.isRoot) CopiesRow(model)
            model.keyLevel?.let { KeyLevelSection(model, it) }
            model.adminsAlone?.let { now -> AdminsAloneSection(now, model.adminsAloneNote) { model.setAdminsAlone(it) } }
        }
        // A rare step, for a lost main device (AV12).
        if (more(SettingsPart.RECOVERY) && home && !model.isRoot) MoveSection(model)
        // The lab: what works but is no promise of 1.0 (docs/apps.md,
        // "The lab"). A TV has nothing near it to type into.
        if (more(SettingsPart.SHARE) && !model.isTv) {
            Text(
                stringResource(R.string.lab),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.semantics { heading() }.testTag("lab"),
            )
            KeyboardSection(model.group.keyboard, model.settings.showsErrorDetails)
        }
        if (home && (part == null || part == SettingsPart.GROUP)) LeaveSection(model)
        if (!shows(SettingsPart.ABOUT)) return@run
        UpdateSection(model)
        Section(stringResource(R.string.about)) {
            val version = remember { runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }.getOrNull() ?: "" }
            // Seven taps on the version show the error details switch, as
            // the build number shows the developer options.
            var taps by remember { mutableIntStateOf(0) }
            var shown by remember { mutableStateOf(model.settings.errorDetailsSwitch) }
            var details by remember { mutableStateOf(model.settings.showsErrorDetails) }
            Row(
                Modifier.fillMaxWidth().focusRing().clickable {
                    taps++
                    if (taps >= 7 && !shown) {
                        shown = true
                        model.settings.errorDetailsSwitch = true
                    }
                }.padding(Tokens.spacingMedium),
            ) {
                Text(stringResource(R.string.version), modifier = Modifier.weight(1f))
                Text(version, fontFamily = FontFamily.Monospace, color = palette.textDim)
            }
            if (shown) {
                HorizontalDivider(color = palette.grid)
                Column(Modifier.padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
                    Row(
                        Modifier.fillMaxWidth().focusRing().clickable(role = Role.Switch) {
                            details = !details
                            model.settings.showsErrorDetails = details
                        },
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(stringResource(R.string.error_details_switch), modifier = Modifier.weight(1f), fontWeight = FontWeight.SemiBold)
                        Switch(checked = details, onCheckedChange = null)
                    }
                    Tip(R.string.error_details_body)
                }
            }
            HorizontalDivider(color = palette.grid)
            Text(
                stringResource(R.string.privacy_policy),
                color = palette.accent,
                modifier = Modifier.fillMaxWidth().focusRing().clickable(role = Role.Button) {
                    context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(privacyPolicy(context))))
                }.padding(Tokens.spacingMedium),
            )
            HorizontalDivider(color = palette.grid)
            Text(
                stringResource(R.string.source),
                color = palette.accent,
                modifier = Modifier.fillMaxWidth().focusRing().clickable(role = Role.Button) {
                    context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://github.com/HunterEwok/cbb")))
                }.padding(Tokens.spacingMedium),
            )
        }
    }
}

/**
 * The privacy policy on cbb.tools in the app's language, or in English where
 * the site has no translation (Google Play's and Apple's rules: a link within
 * the app).
 */
internal fun privacyPolicy(context: Context): String = sitePage(context, "privacy.html")

/** A page of cbb.tools in the app's language, or in English where the site has no translation. Android still calls Hebrew "iw". */
internal fun sitePage(context: Context, page: String): String {
    val app = context.resources.configuration.locales[0].language.let { if (it == "iw") "he" else it }
    val lang = if (app in listOf("en", "ar", "es", "he", "hi", "ru", "sw", "zh")) app else "en"
    return "https://cbb.tools/$lang/$page"
}

/** A row that opens a page: what it is, and how it stands now. */
@Composable
private fun LinkRow(title: String, value: String, tag: String, open: () -> Unit) {
    val palette = LocalPalette.current
    Row(
        Modifier.testTag(tag).fillMaxWidth().card().focusRing().clickable(role = Role.Button, onClick = open).padding(Tokens.spacingMedium),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.spacingMedium),
    ) {
        Text(title, color = palette.accent)
        Text(value, Modifier.weight(1f), color = palette.textDim, textAlign = TextAlign.End)
    }
}

/** The group's server, which opens SV. */
@Composable
private fun ServerRow(model: AppModel) {
    val server = model.serverTitle ?: return
    LinkRow(stringResource(R.string.kind_server), server, SV.name) { model.server = AppModel.ServerOpens() }
}

/** The devices that keep a copy of the group, which opens GC. */
@Composable
private fun CopiesRow(model: AppModel) {
    var open by rememberSaveable { mutableStateOf(false) }
    val names = model.devices.filter { it.groupCopy == true }.map { it.name }
    LinkRow(stringResource(R.string.copy_group), copiesText(LocalContext.current, names), GC.name) { open = true }
    if (open) CopiesPage(model) { open = false }
}

/** On a phone that is not the main device: the group moves to it with the recovery key (MV). */
@Composable
private fun MoveSection(model: AppModel) {
    Section(stringResource(R.string.change_root)) {
        Column(Modifier.padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
            QuietButton(stringResource(R.string.change_root), { model.openMove() }, Modifier.testTag(MV.name))
            Hint(stringResource(R.string.change_root_tip))
        }
    }
}

/**
 * The app's own update when it came from a release (ApkUpdate): what the
 * last check found, the button for the next step, and the switch for
 * automatic updates. A copy from a store, or a build without release
 * keys, shows nothing.
 */
@Composable
private fun UpdateSection(model: AppModel) {
    val palette = LocalPalette.current
    val context = LocalContext.current
    val state = model.apkState
    if (state is ApkUpdate.State.Store || state is ApkUpdate.State.NoKeys) return
    var auto by remember { mutableStateOf(model.apkUpdate.automatic) }
    Section(stringResource(R.string.update)) {
        Column(Modifier.padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
            val line = when (state) {
                is ApkUpdate.State.Checking -> stringResource(R.string.update_checking)
                is ApkUpdate.State.UpToDate -> stringResource(R.string.update_up_to_date, state.version)
                is ApkUpdate.State.Available -> stringResource(R.string.update_available, state.version)
                is ApkUpdate.State.Installing -> stringResource(R.string.update_installing, state.version)
                is ApkUpdate.State.TooOld -> stringResource(R.string.update_too_old, state.version, state.minFrom)
                is ApkUpdate.State.Failed -> stringResource(R.string.update_failed)
                else -> null
            }
            line?.let { Text(it, style = MaterialTheme.typography.bodyMedium, color = if (state is ApkUpdate.State.Failed) palette.danger else palette.text) }
            if (state is ApkUpdate.State.Failed && model.settings.showsErrorDetails) {
                Text(state.error.toString(), fontFamily = FontFamily.Monospace, style = MaterialTheme.typography.bodySmall, color = palette.textDim)
            }
            when (state) {
                is ApkUpdate.State.Available -> TextButton(onClick = { model.apkUpdate.install() }) { Text(stringResource(R.string.update_install, state.version)) }
                is ApkUpdate.State.TooOld -> TextButton(onClick = {
                    context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://github.com/HunterEwok/cbb/releases")))
                }) { Text(stringResource(R.string.update_releases)) }
                is ApkUpdate.State.Checking, is ApkUpdate.State.Installing -> {}
                else -> TextButton(onClick = { model.apkUpdate.start(install = false) }) { Text(stringResource(R.string.update_check)) }
            }
            HorizontalDivider(color = palette.grid)
            Row(
                Modifier.fillMaxWidth().focusRing().clickable(role = Role.Switch) {
                    auto = !auto
                    model.apkUpdate.automatic = auto
                },
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(stringResource(R.string.update_auto), modifier = Modifier.weight(1f), fontWeight = FontWeight.SemiBold)
                Switch(checked = auto, onCheckedChange = null)
            }
            Tip(R.string.update_auto_body)
        }
    }
}

/** The apps that send without asking ("Always for this app"), and the way to ask every app again. */
@Composable
private fun ShareAsk(model: AppModel) {
    val palette = LocalPalette.current
    val context = LocalContext.current
    var allowed by remember { mutableStateOf(model.settings.allowedApps) }
    Section(stringResource(R.string.send_share)) {
        Column(Modifier.padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
            Text(stringResource(R.string.share_ask_switch), fontWeight = FontWeight.SemiBold)
            val names = allowed.map { pkg ->
                runCatching { context.packageManager.getApplicationLabel(context.packageManager.getApplicationInfo(pkg, 0)).toString() }.getOrDefault(pkg)
            }.sorted()
            Text(if (names.isEmpty()) stringResource(R.string.share_allowed_none) else names.joinToString(", "), style = MaterialTheme.typography.bodyMedium)
            Tip(R.string.share_ask_body)
            if (allowed.isNotEmpty()) {
                TextButton(onClick = {
                    model.settings.allowedApps = emptySet()
                    allowed = emptySet()
                }) { Text(stringResource(R.string.share_forget)) }
            }
        }
    }
}

/** The setup of CopyWatcher: what it is for, whether it is on, and the way to the system's settings through AutoSendConsent. */
@Composable
private fun AutoSend() {
    val palette = LocalPalette.current
    val context = LocalContext.current
    var on by remember { mutableStateOf(CopyWatcher.isOn(context)) }
    var consent by remember { mutableStateOf(false) }
    LifecycleEventEffect(Lifecycle.Event.ON_RESUME) { on = CopyWatcher.isOn(context) }
    if (consent) AutoSendConsent { consent = false }
    Section(stringResource(R.string.accessibility_label)) {
        Column(Modifier.padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
            Text(
                stringResource(if (on) R.string.auto_send_on else R.string.auto_send_off),
                color = if (on) palette.accent else palette.textDim,
                fontWeight = FontWeight.SemiBold,
            )
            Tip(R.string.auto_send_body)
            if (!on) {
                // What the service reads comes first (AutoSendConsent), then the settings.
                TextButton(onClick = { consent = true }) { Text(stringResource(R.string.open_accessibility), color = palette.accent) }
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                    Text(stringResource(R.string.restricted_hint), style = MaterialTheme.typography.bodySmall, color = palette.textDim)
                    TextButton(onClick = {
                        context.startActivity(
                            Intent(android.provider.Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null))
                                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                        )
                    }) { Text(stringResource(R.string.app_info), color = palette.accent) }
                }
            }
        }
    }
}

@Composable
internal fun Section(title: String, content: @Composable ColumnScope.() -> Unit) {
    Text(title, style = MaterialTheme.typography.titleSmall, color = LocalPalette.current.textDim)
    Column(Modifier.fillMaxWidth().card(), content = content)
}

@Composable
internal fun Choice(title: String, selected: Boolean, select: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().focusRing().clickable(role = Role.RadioButton, onClick = select).padding(horizontal = Tokens.spacingMedium, vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(title, modifier = Modifier.weight(1f))
        RadioButton(selected = selected, onClick = null)
    }
}

// Parts

/** A page with a title and a way back. */
@Composable
internal fun Page(title: String, back: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(Tokens.spacingLarge), verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            // Back points the way the screen came from: right in Arabic and Hebrew.
            IconText(if (LocalLayoutDirection.current == LayoutDirection.Rtl) "→" else "←", stringResource(R.string.back)) { back() }
            Text(title, style = MaterialTheme.typography.titleLarge, modifier = Modifier.padding(start = Tokens.spacingMedium))
        }
        content()
    }
}

/** A round button with a symbol, and its name for TalkBack. */
@Composable
internal fun IconText(symbol: String, label: String, modifier: Modifier = Modifier, small: Boolean = false, enabled: Boolean = true, onClick: () -> Unit) {
    val palette = LocalPalette.current
    Box(
        modifier.size(if (small) 32.dp else 44.dp).clip(CircleShape).background(if (small) Color.Transparent else palette.surface)
            .focusRing(CircleShape).clickable(enabled, role = Role.Button, onClick = onClick).semantics { contentDescription = label }
            .alpha(if (enabled) 1f else 0.4f),
        contentAlignment = Alignment.Center,
    ) {
        Text(symbol, color = if (small) palette.textDim else palette.text, style = glyph(if (small) 16.dp else 18.dp))
    }
}

/**
 * A symbol's style in a round button of a fixed size: its size does not
 * follow the font scale, which would push it out of its circle, and the
 * button's name for TalkBack carries the meaning.
 */
@Composable
internal fun glyph(size: Dp): TextStyle {
    val sp = with(LocalDensity.current) { size.toSp() }
    return MaterialTheme.typography.titleMedium.copy(fontSize = sp, lineHeight = sp)
}

/**
 * A tip in place of a long text under a setting: said once, until the
 * user closes it (docs/apps.md, Settings).
 */
@Composable
internal fun Tip(@StringRes text: Int, modifier: Modifier = Modifier) {
    val context = LocalContext.current
    val key = remember(text) { "tip." + context.resources.getResourceEntryName(text) }
    val prefs = remember { context.getSharedPreferences("tips", Context.MODE_PRIVATE) }
    var closed by remember(key) { mutableStateOf(prefs.getBoolean(key, false)) }
    if (closed) return
    val palette = LocalPalette.current
    Row(
        modifier.fillMaxWidth().clip(RoundedCornerShape(LocalStyle.current.radiusCard)).background(palette.accent.copy(alpha = 0.10f)).padding(Tokens.spacingSmall),
        verticalAlignment = Alignment.Top,
        horizontalArrangement = Arrangement.spacedBy(Tokens.spacingSmall),
    ) {
        Text("💡", modifier = Modifier.semantics { contentDescription = "" })
        Text(stringResource(text), style = MaterialTheme.typography.bodySmall, color = palette.text, modifier = Modifier.weight(1f))
        IconText("✕", stringResource(R.string.close_tip), small = true) {
            closed = true
            prefs.edit().putBoolean(key, true).apply()
        }
    }
}

/** The look: light, dark or the system's as icons, the colour, and the language. */
@Composable
private fun Appearance(model: AppModel) {
    val palette = LocalPalette.current
    val activity = LocalActivity.current
    Column(Modifier.padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
        Row(horizontalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
            for (a in Appearance.entries) {
                val chosen = model.appearance == a
                val title = stringResource(a.title)
                Box(
                    Modifier.size(48.dp).clip(CircleShape).background(if (chosen) palette.accent else palette.surface)
                        .focusRing(CircleShape).clickable(role = Role.RadioButton) { model.choose(a) }
                        .semantics {
                            contentDescription = title
                            selected = chosen
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(a.symbol, style = MaterialTheme.typography.titleMedium, color = if (chosen) palette.onAccent else palette.text)
                }
            }
            Spacer(Modifier.weight(1f))
            var open by remember { mutableStateOf(false) }
            Box {
                val chosen = model.settings.language
                TextButton(onClick = { open = true }) {
                    Text("文A " + (chosen.ownName ?: stringResource(R.string.language_system)), color = palette.text)
                }
                DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
                    for (l in LanguageChoice.entries) {
                        DropdownMenuItem(text = { Text(l.ownName ?: stringResource(R.string.language_system)) }, onClick = {
                            open = false
                            if (model.settings.language != l) {
                                model.settings.language = l
                                activity?.recreate()
                            }
                        })
                    }
                }
            }
        }
        ThemeSwatches(model.theme) { model.choose(it) }
    }
}

/** A note: the line, and the error underneath when details are on. */
@Composable
internal fun NoteText(note: AppModel.Note, dim: Boolean = false) {
    val palette = LocalPalette.current
    val color = if (note.error && !dim) palette.danger else palette.textDim
    Column(Modifier.fillMaxWidth()) {
        Text(stringResource(note.text, *note.args.toTypedArray()), color = if (note.error) palette.danger else color)
        note.detail?.let { Text(it, style = MaterialTheme.typography.bodySmall, fontFamily = FontFamily.Monospace, color = palette.textDim) }
    }
}

/**
 * The themes as swatches, five a row: each its background and its accent,
 * the chosen one ringed and ticked; Material You as a swatch of the
 * themes' accents.
 */
@Composable
private fun ThemeSwatches(selection: String, choose: (String) -> Unit) {
    val palette = LocalPalette.current
    Column(Modifier.padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
        for (row in ThemeChoice.offered.chunked(5)) {
            Row(Modifier.fillMaxWidth()) {
                for (name in row) {
                    val chosen = name == selection
                    val theme = themeNamed(name)
                    val swatch = if (palette.dark) theme.dark else theme.light
                    val fill = if (name == ThemeChoice.MATERIAL) {
                        Brush.sweepGradient(Tokens.themes.map { (if (palette.dark) it.dark else it.light).accent })
                    } else {
                        Brush.linearGradient(0.5f to swatch.background, 0.5f to swatch.accent)
                    }
                    Column(
                        Modifier.weight(1f).focusRing().clickable(role = Role.RadioButton) { choose(name) }
                            .semantics(mergeDescendants = true) { selected = chosen },
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Box(
                            Modifier.size(42.dp).border(2.dp, if (chosen) palette.accent else palette.line, CircleShape).padding(3.dp)
                                .clip(CircleShape).background(fill),
                            contentAlignment = Alignment.Center,
                        ) {
                            if (chosen) Text("✓", color = if (name == ThemeChoice.MATERIAL) swatch.onAccent else swatch.text, fontWeight = FontWeight.Bold, style = glyph(16.dp))
                        }
                        // As many lines as it takes: "Material You", the longer names in Spanish and Swahili, and large text.
                        SwatchLabel(stringResource(ThemeChoice.title(name)), MaterialTheme.typography.labelSmall, palette.textDim)
                    }
                }
                repeat(5 - row.size) { Spacer(Modifier.weight(1f)) }
            }
        }
    }
}

/**
 * A swatch's name, broken only between its words: a word wider than the
 * swatch's room (as "Chalkboard") is set smaller to fit, down to
 * 70 percent, rather than broken inside.
 */
@Composable
private fun SwatchLabel(text: String, style: TextStyle, color: Color) {
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val measurer = rememberTextMeasurer()
        val widest = remember(text, style, measurer) {
            text.split(' ').maxOf { measurer.measure(it, style, softWrap = false, maxLines = 1).size.width }
        }
        val room = constraints.maxWidth
        val scale = if (widest > room) (room.toFloat() / widest).coerceAtLeast(0.7f) else 1f
        Text(text, Modifier.fillMaxWidth(), style = style.copy(fontSize = style.fontSize * scale), textAlign = TextAlign.Center, color = color)
    }
}

/** A switch for each kind of the group's events (GroupEvent.Kind). */
@Composable
private fun Notifications(notifier: Notifier) {
    val palette = LocalPalette.current
    Section(stringResource(R.string.notifications)) {
        GroupEvent.Kind.entries.forEachIndexed { i, kind ->
            if (i > 0) HorizontalDivider(color = palette.line)
            var on by remember { mutableStateOf(notifier.on(kind)) }
            Row(
                Modifier.fillMaxWidth().focusRing().clickable(role = Role.Switch) {
                    on = !on
                    notifier.set(kind, on)
                }.padding(horizontal = Tokens.spacingMedium, vertical = Tokens.spacingSmall),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(stringResource(kind.title), modifier = Modifier.weight(1f))
                Switch(checked = on, onCheckedChange = null)
            }
        }
        PushSwitch()
    }
    Tip(R.string.notifications_body)
}

/** Push while the app is closed (PushSetup), where this build can get it. */
@Composable
private fun PushSwitch() {
    val context = LocalContext.current
    if (!PushPlatform.available(context)) return
    val palette = LocalPalette.current
    // The system's permission may change on its own screen, over this one.
    val focused = LocalWindowInfo.current.isWindowFocused
    var on by remember(focused) { mutableStateOf(PushSetup.wanted(context)) }
    val turn = { to: Boolean ->
        PushSetup.set(context, to)
        on = PushSetup.wanted(context)
    }
    val activity = LocalActivity.current
    val mayAsk = { activity != null && ActivityCompat.shouldShowRequestPermissionRationale(activity, Manifest.permission.POST_NOTIFICATIONS) }
    var asks by remember { mutableStateOf(false) }
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        when {
            granted -> turn(true)
            // The system asked nothing, as the person refused it before.
            !asks && !mayAsk() -> PushSetup.openSettings(context)
        }
    }
    // What failed may work by now: the engine answers anew.
    LaunchedEffect(Unit) { if (PushSetup.problem != null) PushSetup.again(context) }
    HorizontalDivider(color = palette.line)
    Row(
        Modifier.fillMaxWidth().focusRing().clickable(role = Role.Switch) {
            when {
                on -> turn(false)
                PushSetup.allowed(context) -> turn(true)
                Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
                    ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED -> {
                    asks = mayAsk()
                    launcher.launch(Manifest.permission.POST_NOTIFICATIONS)
                }
                else -> PushSetup.openSettings(context)
            }
        }.padding(horizontal = Tokens.spacingMedium, vertical = Tokens.spacingSmall),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(stringResource(R.string.push_switch), modifier = Modifier.weight(1f))
        Switch(checked = on, onCheckedChange = null)
    }
    Text(
        stringResource(R.string.push_note),
        style = MaterialTheme.typography.bodySmall,
        color = palette.textDim,
        modifier = Modifier.padding(horizontal = Tokens.spacingMedium, vertical = Tokens.spacingSmall),
    )
    PushSetup.problem?.let {
        Text(it, style = MaterialTheme.typography.bodySmall, color = palette.danger, modifier = Modifier.padding(horizontal = Tokens.spacingMedium))
    }
}

/** Keeps the activity's window out of screenshots and the recent apps' preview while shown. */
@Composable
internal fun SecureWindow() {
    val context = LocalContext.current
    DisposableEffect(context) {
        var c = context
        while (c is android.content.ContextWrapper && c !is android.app.Activity) c = c.baseContext
        val window = (c as? android.app.Activity)?.window
        window?.addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE)
        onDispose { window?.clearFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE) }
    }
}
