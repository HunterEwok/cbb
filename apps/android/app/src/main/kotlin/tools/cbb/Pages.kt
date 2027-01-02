// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.ActivityNotFoundException
import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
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
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.SecureFlagPolicy
import cbb.api.v1.Copy
import cbb.api.v1.JoiningScreen
import cbb.api.v1.Screen
import cbb.api.v1.ScreenOpen
import cbb.api.v1.SendScreen
import java.time.Instant
import kotlinx.coroutines.launch
import tools.cbb.kit.Screens.CR
import tools.cbb.kit.Screens.FL
import tools.cbb.kit.Screens.GC
import tools.cbb.kit.Screens.HM
import tools.cbb.kit.Screens.IN
import tools.cbb.kit.Screens.MV
import tools.cbb.kit.Screens.SF
import tools.cbb.kit.Screens.SV
import tools.cbb.kit.Screens.WH
import tools.cbb.kit.can

/**
 * A page over the whole app, with its title and the button that leaves it,
 * which a back gesture presses too unless [backs] is false. One with [secure]
 * stays out of screenshots and the recent apps.
 */
@Composable
internal fun Over(
    title: String,
    leave: String,
    tag: String,
    left: () -> Unit,
    can: Boolean = true,
    backs: Boolean = can,
    danger: Boolean = false,
    secure: Boolean = false,
    content: @Composable ColumnScope.() -> Unit,
) {
    val back = { if (backs) left() }
    Dialog(
        onDismissRequest = back,
        properties = DialogProperties(
            dismissOnBackPress = false,
            dismissOnClickOutside = false,
            securePolicy = if (secure) SecureFlagPolicy.SecureOn else SecureFlagPolicy.Inherit,
            usePlatformDefaultWidth = false,
        ),
    ) {
        BackHandler { back() }
        OverPage(title, leave, tag, left, can, danger, content)
    }
}

/** What the page shows, without its window. */
@Composable
internal fun OverPage(title: String, leave: String, tag: String, left: () -> Unit, can: Boolean = true, danger: Boolean = false, content: @Composable ColumnScope.() -> Unit) {
    val palette = LocalPalette.current
    AppBackground {
        Column(
            Modifier.fillMaxSize().safeDrawingPadding().verticalScroll(rememberScrollState()).padding(Tokens.spacingLarge),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Column(Modifier.widthIn(max = READABLE).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
                // The title below the button: both are long in some languages.
                TextButton(left, Modifier.testTag(tag).focusRing(), enabled = can) {
                    Text(leave, color = (if (danger) palette.danger else palette.accent).copy(alpha = if (can) 1f else 0.4f))
                }
                Text(title, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold, modifier = Modifier.semantics { heading() })
                content()
            }
        }
    }
}

/** The widest a page's text stands, for lines a person reads at a glance. */
internal val READABLE = 640.dp

/** What the person opened over Start and Home, each while its state says so. */
@Composable
internal fun Overs(model: AppModel) {
    val joins = model.joins
    if (joins != null) JoiningPage(model, joins)
    // After it, as a device that joins a phone without a group makes the group first.
    if (model.creates) CreatePage(model)
    if (model.moves) MovePage(model)
    model.server?.let { ServerPage(model, it) }
    LeaveDialog(model)
}

/** What opens by itself, or by a press outside the app, such as on a notification. */
@Composable
internal fun OwnOvers(model: AppModel) {
    BugDialog(model)
    FilesPages(model)
    InternetQuestion(model.screens[HM.name]) { model.screens.pressing(it, HM.name) }
}

/**
 * A device that joins (docs/scenario.md, AD, IN, JN and JI). Whoever sees its
 * code or digits can join by them, so it stays out of screenshots.
 */
@Composable
private fun JoiningPage(model: AppModel, joins: AppModel.Joins) {
    val screen = model.screens[joins.screen] ?: Screen(name = joins.screen)
    val step = screen.joining?.step
    Over(
        stringResource(joiningTitle(joins.screen)), joiningLeaves(screen), "joining.close",
        left = { model.leaveJoining() },
        // A back gesture is no answer to a question, and ends no invitation.
        backs = step != JoiningScreen.Step.ASKS && !(joins.screen == IN.name && step == JoiningScreen.Step.SHOW),
        secure = true,
    ) {
        if (screen.joining == null) Waiting(stringResource(waitText(Screen.Wait.What.MOMENT)))
        JoiningView(model, screen, model.problem(screen), { model.describe(it) }) { button, with -> model.screens.pressing(button, joins.screen, with) }
    }
}

/** A group being made (CR), with its recovery key. */
@Composable
private fun CreatePage(model: AppModel) {
    val screen = model.screens[CR.name] ?: Screen(name = CR.name)
    val key = model.newSheet
    if (key != null) {
        RecoverySheetDialog(key, remember(key) { Instant.now() }, problem = model.problem(screen), waits = screen.waits, seal = model::sealNewKey, done = model::sheetKept)
        return
    }
    Over(
        stringResource(R.string.create_group), stringResource(R.string.cancel), CR.cancel, left = { model.createLeft() }, can = screen.can(CR.cancel), backs = false,
    ) {
        CreateView(screen, model.problem(screen)) { button, with -> model.screens.pressing(button, CR.name, with) }
    }
}

/** The group moves here, or comes back (MV), with the recovery key. */
@Composable
private fun MovePage(model: AppModel) {
    val screen = model.screens[MV.name] ?: Screen(name = MV.name)
    val can = screen.can(MV.cancel)
    val key = model.movedKey
    if (key != null) {
        RecoverySheetDialog(
            key, remember(key) { Instant.now() }, MV.name, moves = true, model.problem(screen), screen.waits,
            seal = model::sealMovedKey, cancel = if (can) ({ model.leaveMove() }) else null, done = model::movedKeyKept,
        )
        return
    }
    Over(
        stringResource(if (screen.move?.restores == true) R.string.restore_group else R.string.change_root), stringResource(R.string.cancel), MV.cancel,
        left = { model.leaveMove() }, can = can, secure = true,
    ) {
        MoveView(model, screen, model.problem(screen)) { button, with -> model.screens.pressing(button, MV.name, with) }
    }
}

/** The server of the group (SV). The link of a server of one's own may hold its secret path. */
@Composable
private fun ServerPage(model: AppModel, opens: AppModel.ServerOpens) {
    Opens(model.screens, remember(opens) { ScreenOpen(screen = SV.name, link = opens.link) })
    Over(stringResource(R.string.kind_server), stringResource(R.string.close), "SV.close", left = { model.server = null }, secure = true) {
        val screen = model.screens[SV.name]
        if (screen == null) Waiting(stringResource(waitText(Screen.Wait.What.MOMENT)))
        else ServerForm(model, screen, model.problem(screen)) { button, with -> model.screens.pressing(button, SV.name, with) }
    }
}

/** Which devices keep a copy of the group (GC). */
@Composable
internal fun CopiesPage(model: AppModel, close: () -> Unit) {
    Opens(model.screens, remember { ScreenOpen(screen = GC.name) })
    Over(stringResource(R.string.copy_group), stringResource(R.string.close), "GC.close", left = close) {
        val screen = model.screens[GC.name]
        if (screen == null) Waiting(stringResource(waitText(Screen.Wait.What.MOMENT)))
        else CopiesForm(screen, model.problem(screen)) { button, with -> model.screens.pressing(button, GC.name, with) }
    }
}

/** Why it does not sync (WH), with what to do. [over]: everything syncs again and the person pressed a button for it. */
@Composable
internal fun WhySection(model: AppModel, over: () -> Unit = {}) {
    Opens(model.screens, remember { ScreenOpen(screen = WH.name) })
    val screen = model.screens[WH.name]
    val state = model.apkState
    WhyForm(
        screen, screen?.let(model::problem), model.settings.showsErrorDetails,
        go = { button ->
            when (button) {
                WH.server -> model.server = AppModel.ServerOpens()
                WH.restore -> model.openMove()
                WH.update -> model.apkUpdate.start(install = true)
                else -> model.askToLeave()
            }
        },
        // A store updates its own copies.
        updates = state !is ApkUpdate.State.Store && state !is ApkUpdate.State.NoKeys,
    ) { button, with -> model.screens.pressing(button, WH.name, with) }
    val ended = screen?.why?.over == true
    LaunchedEffect(ended) { if (ended) over() }
}

/** The files that are open (FL1), and those that ask for their device (SF). */
@Composable
private fun FilesPages(model: AppModel) {
    val files = model.files
    val sends = model.screens[SF.name]
    if (sends?.send?.step == SendScreen.Step.CHOOSE) {
        // A back gesture would erase the files unasked.
        Over(stringResource(R.string.send_files), stringResource(R.string.do_send), "SF3", left = { model.leaveFiles() }, backs = false, danger = true) {
            Problem(SF.name, model.problem(sends))
            SendFilesView(sends) { button, with -> model.screens.pressing(button, SF.name, with) }
        }
    }
    val open = files.opened ?: return
    val screen = model.screens[FL.name] ?: return
    val id = screen.files?.opened?.id
    val from = screen.files?.came?.firstOrNull { it.id == id }?.origin?.name.orEmpty()
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    // Why Downloads, the gallery or the other app did not take them.
    var failed by remember(open) { mutableStateOf<AppModel.Note?>(null) }
    var saving by remember(open) { mutableStateOf(false) }
    val close = { if (!saving) model.filesDone(FL.close) }
    Over(stringResource(R.string.files, from), stringResource(R.string.close), FL.close, left = close, can = screen.can(FL.close) && !saving) {
        OpenedFilesView(screen, failed ?: model.problem(screen), saving) { button ->
            failed = null
            when (button) {
                FL.saved, FL.photos -> {
                    saving = true
                    scope.launch {
                        failed = model.saveFiles(open, button)
                        saving = false
                    }
                }
                FL.share -> try {
                    context.startActivity(Files.share(context, open.files))
                } catch (e: Exception) {
                    failed = model.describe(e)
                }
                else -> model.filesDone(button)
            }
        }
    }
}

/** What Home and Start show of files: those that came, those on their way, and those being read. */
@Composable
internal fun HomeFiles(model: AppModel) {
    if (model.files.copying > 0) Waiting(stringResource(R.string.reading_files))
    val screen = model.screens[FL.name] ?: return
    FilesCards(screen, model.problem(screen), model::problem, open = { model.openFiles(it.hex()) }) { button, with -> model.screens.pressing(button, FL.name, with) }
}

/** Asks what goes to the device with this ID in hex (FL10): photos and videos, files, or a folder. */
@Composable
internal fun SendFilesChoice(model: AppModel, device: String, dismiss: () -> Unit) {
    val context = LocalContext.current
    val send = { uris: List<Uri> ->
        dismiss()
        if (uris.isNotEmpty()) model.send(device) { PickedFile.files(context.applicationContext, uris) }
    }
    val photos = rememberLauncherForActivityResult(ActivityResultContracts.PickMultipleVisualMedia()) { send(it) }
    val files = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { send(it) }
    val folder = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        dismiss()
        if (uri != null) model.send(device) { listOf(PickedFile.folder(context.applicationContext, uri)) }
    }
    // A TV may have none of the system's pickers.
    val pick = { open: () -> Unit ->
        try {
            open()
        } catch (e: ActivityNotFoundException) {
            dismiss()
            model.message = model.describe(e)
        }
    }
    val palette = LocalPalette.current
    AlertDialog(
        onDismissRequest = dismiss,
        title = { Text(stringResource(R.string.send_files)) },
        text = {
            Column {
                ChoiceRow(stringResource(R.string.photos_videos)) { pick { photos.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageAndVideo)) } }
                ChoiceRow(stringResource(R.string.files_3)) { pick { files.launch(arrayOf("*/*")) } }
                ChoiceRow(stringResource(R.string.folder)) { pick { folder.launch(null) } }
            }
        },
        confirmButton = { TextButton(onClick = dismiss) { Text(stringResource(R.string.cancel)) } },
        containerColor = palette.surface,
        titleContentColor = palette.text,
        textContentColor = palette.textDim,
    )
}

/** A row of a dialog that is pressed whole. */
@Composable
private fun ChoiceRow(text: String, press: () -> Unit) {
    Text(
        text,
        color = LocalPalette.current.text,
        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp).focusRing().clickable(role = Role.Button, onClick = press).padding(vertical = Tokens.spacingMedium),
    )
}
