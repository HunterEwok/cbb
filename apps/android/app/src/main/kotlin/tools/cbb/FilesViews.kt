// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.graphics.Bitmap
import android.media.ThumbnailUtils
import android.text.format.Formatter
import android.util.Log
import android.util.Size
import androidx.compose.foundation.Image
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import cbb.api.v1.Error
import cbb.api.v1.FilesScreen
import cbb.api.v1.Screen
import cbb.api.v1.ScreenPress
import cbb.api.v1.SendScreen
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import okio.ByteString
import tools.cbb.kit.Screens.FL
import tools.cbb.kit.Screens.SF
import tools.cbb.kit.can
import tools.cbb.kit.has

/**
 * The cards of the screen FL (docs/scenario.md): the files that came for the
 * person, those on their way, and those that did not go. They stand over the
 * devices, each only while there is something to say. [why] says why the
 * device with this name did not get files; [open] opens those with this ID
 * (FL1).
 */
@Composable
internal fun FilesCards(screen: Screen, problem: AppModel.Note?, why: (Error, device: String) -> AppModel.Note, open: (ByteString) -> Unit, press: Pressed) {
    val files = screen.files ?: return
    if (files.opened == null) Problem(FL.name, problem)
    for (f in files.came) Came(screen, f) { open(f.id) }
    for (m in files.coming) Moving(stringResource(R.string.way, m.device?.name.orEmpty()), null, m.done, m.total)
    for (g in files.going) {
        val failed = g.problem
        if (failed != null) {
            Failed(screen, g, why(failed, g.device?.name.orEmpty()), press)
        } else {
            Moving(stringResource(R.string.way_2, g.device?.name.orEmpty()), g.sum, g.done, g.total)
        }
    }
}

@Composable
private fun Came(screen: Screen, f: FilesScreen.Came, open: () -> Unit) {
    val able = screen.can(FL.open)
    Row(
        Modifier.testTag(FL.open).fillMaxWidth().heightIn(min = 48.dp).card().focusRing().clickable(able, role = Role.Button, onClick = open).padding(Tokens.spacingMedium),
        horizontalArrangement = Arrangement.spacedBy(Tokens.spacingMedium), verticalAlignment = Alignment.CenterVertically,
    ) {
        Text("📥")
        Column(Modifier.weight(1f)) {
            Text(stringResource(R.string.files, f.origin?.name.orEmpty()), fontWeight = FontWeight.SemiBold)
            FilesSum(f.sum)
        }
        if (!able && screen.waits == Screen.Wait.What.MOMENT) CircularProgressIndicator(Modifier.size(20.dp), color = LocalPalette.current.accent)
        Text("›", color = LocalPalette.current.textDim)
    }
}

@Composable
private fun Moving(title: String, sum: FilesScreen.Sum?, done: Long, total: Long) {
    val palette = LocalPalette.current
    Card(Modifier.testTag("FL8").semantics(mergeDescendants = true) {}) {
        Text(title, fontWeight = FontWeight.SemiBold)
        sum?.let { FilesSum(it) }
        if (total > 0) {
            val context = LocalContext.current
            val here = minOf(done, total)
            LinearProgressIndicator({ here.toFloat() / total }, Modifier.fillMaxWidth(), color = palette.accent, trackColor = palette.line)
            Hint(stringResource(R.string.of, Formatter.formatFileSize(context, here), Formatter.formatFileSize(context, total)))
        } else {
            // The first bytes are not there yet.
            LinearProgressIndicator(Modifier.fillMaxWidth(), color = palette.accent, trackColor = palette.line)
        }
    }
}

@Composable
private fun Failed(screen: Screen, g: FilesScreen.Going, why: AppModel.Note, press: Pressed) {
    Card {
        Text(stringResource(R.string.sent_2, g.device?.name.orEmpty()), fontWeight = FontWeight.SemiBold)
        FilesSum(g.sum)
        Box(Modifier.testTag("FL9.problem")) { NoteText(why) }
        LogicButton(screen, FL.sendAgain, stringResource(R.string.send_again)) { press(FL.sendAgain, ScreenPress(going = g.number)) }
        LogicButton(screen, FL.drop, stringResource(R.string.do_send), Look.DANGER) { press(FL.drop, ScreenPress(going = g.number)) }
    }
}

/** What a person reads of some files: their names, how many and how large. */
@Composable
internal fun FilesSum(sum: FilesScreen.Sum?) {
    if (sum == null) return
    val palette = LocalPalette.current
    Column {
        // Of thousands the first few are enough for one line.
        Text(
            sum.names.take(5).joinToString(", "), color = palette.textDim, style = MaterialTheme.typography.bodyMedium,
            maxLines = if (LocalDensity.current.fontScale > 1.5f) 3 else 1, overflow = TextOverflow.Ellipsis,
        )
        Hint(stringResource(R.string.files_count, sum.files) + " · " + Formatter.formatFileSize(LocalContext.current, sum.size))
    }
}

/**
 * Files that are open (FL1): what they are, and the ways to have them. The
 * app saves and shares them, and hands a press of those on only once they are
 * there.
 */
@Composable
internal fun OpenedFilesView(screen: Screen, problem: AppModel.Note?, busy: Boolean, press: (String) -> Unit) {
    val parts = screen.files?.opened?.parts.orEmpty().filter { !it.dir }
    val palette = LocalPalette.current
    var deletes by remember { mutableStateOf(false) }
    for ((name, title) in listOf(FL.saved to R.string.save_downloads, FL.photos to R.string.save_gallery, FL.share to R.string.share)) {
        if (screen.has(name)) LogicButton(screen, name, stringResource(title), if (name == FL.saved) Look.ACCENT else Look.QUIET, fits = !busy) { press(name) }
    }
    if (screen.has(FL.delete)) LogicButton(screen, FL.delete, stringResource(R.string.delete), Look.DANGER, fits = !busy) { deletes = true }
    if (busy) Waiting(stringResource(waitText(Screen.Wait.What.MOMENT)))
    Problem(FL.name, problem)
    Hint(stringResource(R.string.cbb_keeps_them))
    Card {
        for (p in parts) {
            Row(Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}, horizontalArrangement = Arrangement.spacedBy(Tokens.spacingMedium), verticalAlignment = Alignment.CenterVertically) {
                FilePicture(p.file_)
                Column(Modifier.weight(1f)) {
                    Text(p.path, maxLines = 2, overflow = TextOverflow.Ellipsis)
                    Text(Formatter.formatFileSize(LocalContext.current, p.size), style = MaterialTheme.typography.bodySmall, color = palette.textDim)
                }
            }
        }
    }
    if (deletes) {
        Question(
            stringResource(R.string.delete_these_files), stringResource(R.string.they_go_device), stringResource(R.string.delete),
            dismiss = { deletes = false },
        ) { press(FL.delete) }
    }
}

/** A small picture of an image or a video, as Android draws it; a sheet of paper for any other file. */
@Composable
private fun FilePicture(path: String) {
    val side = with(LocalDensity.current) { 44.dp.roundToPx() }
    val picture by produceState<Bitmap?>(null, path) { value = withContext(Dispatchers.IO) { thumbnail(File(path), side) } }
    Box(Modifier.size(44.dp), contentAlignment = Alignment.Center) {
        val drawn = picture
        if (drawn != null) Image(drawn.asImageBitmap(), null) else Text("📄", Modifier.alpha(0.8f))
    }
}

private fun thumbnail(file: File, side: Int): Bitmap? {
    val type = Files.typeOf(file.name) ?: return null
    val size = Size(side, side)
    return try {
        when {
            type.startsWith("image/") -> ThumbnailUtils.createImageThumbnail(file, size, null)
            type.startsWith("video/") -> ThumbnailUtils.createVideoThumbnail(file, size, null)
            else -> null
        }
    } catch (e: Exception) {
        Log.i("cbb", "no picture of a file", e)
        null
    }
}

/** SF: the device for files that another app shared. */
@Composable
internal fun SendFilesView(screen: Screen, press: Pressed) {
    val send = screen.send ?: SendScreen()
    Card { FilesSum(send.sum) }
    if (send.step == SendScreen.Step.CHOOSE) {
        Card(title = stringResource(R.string.which_device_gets)) {
            for (r in send.devices) {
                val device = r.device ?: continue
                val able = r.can && screen.can(SF.device)
                Row(
                    Modifier.testTag(SF.device).fillMaxWidth().heightIn(min = 48.dp).focusRing()
                        .clickable(able, role = Role.Button) { press(SF.device, ScreenPress(device = ScreenPress.DeviceChoice(device = device.id))) }
                        .alpha(if (able) 1f else 0.5f),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(device.name, Modifier.weight(1f))
                    when (r.why) {
                        "offline" -> Hint(stringResource(R.string.offline))
                        "waiting" -> Hint(stringResource(R.string.busy))
                    }
                }
            }
            if (send.devices.isEmpty()) Hint(stringResource(R.string.device_group_takes))
        }
    }
    EngineAway(screen)
}

/**
 * The app's words for the errors of files; null for any other. The engine has
 * one code for files that it cannot read and for those that it cannot save:
 * FL only saves ([saves]).
 */
internal fun filesText(e: Error, saves: Boolean = false): Words? = when (if (saves && e.code == "clip/files") "clip/save" else e.code) {
    "clip/away" -> Words(R.string.other_device_went)
    "clip/muted" -> Words(R.string.why_muted_t)
    "clip/save" -> Words(R.string.files_not_opened)
    else -> null
}
