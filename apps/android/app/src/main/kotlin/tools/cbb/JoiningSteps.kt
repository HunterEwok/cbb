// SPDX-License-Identifier: AGPL-3.0-only

package tools.cbb

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import cbb.api.v1.KeyLevel
import cbb.api.v1.ProcessOpen
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import tools.cbb.kit.Engine

/**
 * "Add a device" (docs/scenario.md, AD), a page on the group's main device;
 * leaving it leaves the joining.
 */
@Composable
internal fun AddDeviceScreen(model: AppModel, close: () -> Unit) {
    BackHandler { close() }
    Page(stringResource(R.string.add_device), close) { JoiningSteps(model, adds = true, done = close) }
}

/** What a new device says it is. */
@StringRes
internal fun saidKind(kind: cbb.api.v1.DeviceKind): Int = when (kind) {
    cbb.api.v1.DeviceKind.COMPUTER -> R.string.kind_desktop
    cbb.api.v1.DeviceKind.PHONE -> R.string.kind_phone
    cbb.api.v1.DeviceKind.WATCH -> R.string.kind_watch
    cbb.api.v1.DeviceKind.SMALL -> R.string.kind_board
    else -> R.string.kind_unknown
}

/** What the device that asks says of itself: nothing here proves it. */
@Composable
private fun says(d: Joining.Step.Asks): String {
    val kind = saidKind(d.kind)
    val key = when (d.key) {
        KeyLevel.KEY_FILES -> R.string.device_keys_file
        KeyLevel.KEY_HARDWARE -> R.string.device_keys_hardware
        else -> R.string.device_keys_unknown
    }
    return stringResource(R.string.join_says, stringResource(kind), stringResource(key))
}

/** Joining a group by a code (docs/scenario.md, JN), this phone's or the main device's. */
@Composable
internal fun JoinByCodeScreen(model: AppModel) {
    BackHandler { model.cancelJoin() }
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(Tokens.spacingLarge),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(Tokens.spacingLarge),
    ) {
        Spacer(Modifier.heightIn(min = Tokens.spacingLarge))
        Text(
            stringResource(R.string.join_title),
            style = MaterialTheme.typography.headlineMedium,
            fontFamily = FontFamily.Monospace,
            fontWeight = FontWeight.Bold,
            color = LocalPalette.current.accent,
        )
        // The model takes the phone Home once it joined.
        JoiningSteps(model, adds = false) {}
        QuietButton(stringResource(R.string.cancel), onClick = { model.cancelJoin() })
    }
}

/**
 * The steps of a device that joins (AppModel.join): the camera reads the other
 * device's code, "Show QR Code" shows this phone's own, and the field takes
 * what the other one shows; a phone without a camera begins with its own code.
 * Before the person did one of them nobody finds this phone.
 */
@Composable
private fun ColumnScope.JoiningSteps(model: AppModel, adds: Boolean, done: () -> Unit) {
    val palette = LocalPalette.current
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    val hasCamera = remember { context.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY) }
    var camera by rememberSaveable { mutableStateOf(hasCamera) }
    // The joining, from the first code to the end.
    var run by remember { mutableStateOf<Job?>(null) }
    // The code the camera read last, taken once, and why it is of no use.
    var seen by remember { mutableStateOf("") }
    var passed by remember { mutableStateOf<AppModel.Note?>(null) }
    val step = if (run == null) Joining.Step.Begins else model.joining.step
    val why = passed ?: if (run == null) null else model.joiningWhy
    val own = { if (adds) Joining.add() else Joining.join() }
    val begin = { kind: ProcessOpen ->
        passed = null
        val at = model.joiningRun
        if (run != null && at != null) at.go(kind) else run = scope.launch { if (model.join(kind)) done() }
    }
    // Leaves the joining; the camera reads anew.
    val stop = {
        run?.cancel()
        run = null
        seen = ""
        passed = null
    }
    LaunchedEffect(Unit) {
        // A message from before the screen opened is not about it.
        model.message = null
        if (!camera) begin(own())
    }
    // The code and the digits let whoever sees them join.
    SecureWindow()
    when (step) {
        is Joining.Step.Asks -> {
            Text(stringResource(R.string.join_add_name, step.name), style = MaterialTheme.typography.titleLarge, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth())
            Text(says(step), color = LocalPalette.current.textDim, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth())
            AccentButton(stringResource(R.string.add), onClick = { model.joiningRun?.answer(true) })
            QuietButton(stringResource(R.string.cancel), onClick = {
                stop()
                if (!camera) begin(own())
            })
        }
        is Joining.Step.Adds -> Waiting(stringResource(R.string.join_waiting, step.name))
        Joining.Step.Looks -> Waiting(stringResource(R.string.join_looking))
        Joining.Step.Waits -> Waiting(stringResource(R.string.join_confirm))
        Joining.Step.Over, is Joining.Step.Done -> {}
        else -> if (step == Joining.Step.Begins && run != null) {
            Waiting("")
        } else {
            if (camera) {
                Camera(model) { text ->
                    val code = text.trim()
                    if (code != seen) {
                        seen = code
                        try {
                            begin(Joining.scanned(code, adds))
                        } catch (e: Engine.Failure) {
                            passed = model.describe(e)
                        }
                    }
                }
                Text(stringResource(if (adds) R.string.add_scan_hint else R.string.join_on_main), textAlign = TextAlign.Center, color = palette.textDim, modifier = Modifier.fillMaxWidth())
            } else if (step == Joining.Step.Shows) {
                Code(model.joining, adds, digits = why == null)
            }
            if (camera || step == Joining.Step.Failed) {
                QuietButton(stringResource(R.string.show_qr), onClick = {
                    camera = false
                    begin(own())
                })
            }
            if (!camera && hasCamera) {
                QuietButton(stringResource(R.string.scan_qr), onClick = {
                    stop()
                    camera = true
                })
            }
            Field(adds) { begin(if (adds) Joining.add(it) else Joining.join(it)) }
        }
    }
    why?.let { NoteText(it) }
    if (step == Joining.Step.Over) {
        AccentButton(stringResource(R.string.try_again), onClick = { if (camera) stop() else begin(own()) })
    }
    if (step == Joining.Step.Shows && !adds && why != null) {
        AccentButton(stringResource(R.string.join_new_digits), onClick = { model.joiningRun?.newDigits() })
    }
}

/** This phone's own code; a new one's digits too, unless they are of no use any more. */
@Composable
private fun ColumnScope.Code(at: Joining, adds: Boolean, digits: Boolean) {
    val label = stringResource(R.string.join_qr_label)
    QrCode(
        at.qr,
        Modifier.widthIn(max = 280.dp).fillMaxWidth().aspectRatio(1f).align(Alignment.CenterHorizontally)
            .clip(RoundedCornerShape(LocalStyle.current.radiusCard)).background(Color.White).padding(Tokens.spacingMedium)
            .semantics { contentDescription = label },
    )
    if (digits && at.digits.isNotEmpty()) {
        Text(
            Joining.shown(at.digits),
            style = MaterialTheme.typography.headlineLarge,
            fontFamily = FontFamily.Monospace,
            fontWeight = FontWeight.Bold,
            textAlign = TextAlign.Center,
            // Read out one by one.
            modifier = Modifier.fillMaxWidth().semantics { contentDescription = at.digits.toList().joinToString(" ") },
        )
    }
    Text(
        stringResource(if (adds) R.string.add_code_hint else R.string.join_code_hint),
        textAlign = TextAlign.Center, color = LocalPalette.current.textDim, modifier = Modifier.fillMaxWidth(),
    )
}

/** What the other device shows, typed or pasted. */
@Composable
private fun Field(adds: Boolean, take: (String) -> Unit) {
    var typed by rememberSaveable { mutableStateOf("") }
    OutlinedTextField(
        value = typed,
        onValueChange = { typed = it },
        label = { Text(stringResource(if (adds) R.string.add_code_field else R.string.join_code_field)) },
        textStyle = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace),
        keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.None, autoCorrectEnabled = false),
        modifier = Modifier.fillMaxWidth(),
    )
    AccentButton(stringResource(if (adds) R.string.add else R.string.join_go), enabled = typed.isNotBlank(), onClick = {
        take(typed)
        typed = ""
    })
}

@Composable
private fun Waiting(text: String) {
    val palette = LocalPalette.current
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
        CircularProgressIndicator(Modifier.size(20.dp), color = palette.accent, strokeWidth = 2.dp)
        Text(text)
    }
}

/** The camera, once it is allowed. */
@Composable
private fun Camera(model: AppModel, found: (String) -> Unit) {
    val context = LocalContext.current
    var allowed by remember {
        mutableStateOf(ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED)
    }
    var asked by rememberSaveable { mutableStateOf(false) }
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        allowed = it
        asked = true
    }
    LaunchedEffect(Unit) { if (!allowed && !asked) launcher.launch(Manifest.permission.CAMERA) }
    var cameraError by remember { mutableStateOf<Exception?>(null) }
    if (allowed && cameraError == null) {
        QrScanner(
            onCode = found,
            modifier = Modifier.fillMaxWidth().aspectRatio(1f).clip(RoundedCornerShape(LocalStyle.current.radiusCard)),
            onError = { cameraError = it },
        )
    } else if (cameraError != null) {
        NoteText(model.describe(cameraError!!, R.string.camera_failed, log = false))
    } else {
        Text(stringResource(R.string.camera_denied), textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth())
    }
}
