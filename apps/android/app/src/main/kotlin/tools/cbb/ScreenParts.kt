// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import cbb.api.v1.Screen
import cbb.api.v1.ScreenPress
import java.text.DateFormat
import java.util.Date
import kotlinx.coroutines.launch
import tools.cbb.kit.can

// What the screens of the shared logic (docs/screens.md) have in common. They
// draw what the logic says and decide nothing. Each control has the name of
// its button as its test tag.

/** A text of the app with what goes into it. */
internal data class Words(@StringRes val text: Int, val args: List<String> = emptyList()) {
    constructor(@StringRes text: Int, vararg args: String) : this(text, args.toList())

    fun say(context: Context): String = context.getString(text, *args.toTypedArray())
}

/** The press of a button, with what the person gave. */
internal typealias Pressed = (button: String, with: ScreenPress) -> Unit

internal operator fun Pressed.invoke(button: String) = this(button, ScreenPress())

/** What the screen waits for, if it does. */
internal val Screen.waits: Screen.Wait.What? get() = wait?.what

internal enum class Look { ACCENT, QUIET, DANGER }

/** A button of the logic. [fits]: what the person typed has the form. */
@Composable
internal fun LogicButton(screen: Screen, name: String, text: String, look: Look = Look.QUIET, fits: Boolean = true, press: () -> Unit) {
    val able = screen.can(name) && fits
    val modifier = Modifier.testTag(name)
    when (look) {
        Look.ACCENT -> AccentButton(text, press, modifier, able)
        Look.QUIET -> QuietButton(text, press, modifier, able)
        Look.DANGER -> QuietButton(text, press, modifier, able, danger = true)
    }
}

/** Why the last step of the screen did not work. */
@Composable
internal fun Problem(screen: String, note: AppModel.Note?) {
    if (note != null) Box(Modifier.testTag("$screen.problem")) { NoteText(note) }
}

/** A text beside a turning circle. */
@Composable
internal fun Waiting(text: String, modifier: Modifier = Modifier) {
    Row(
        modifier.fillMaxWidth().semantics(mergeDescendants = true) {},
        horizontalArrangement = Arrangement.spacedBy(Tokens.spacingMedium),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        CircularProgressIndicator(Modifier.size(24.dp), color = LocalPalette.current.accent)
        Text(text, modifier = Modifier.weight(1f))
    }
}

/** What the screen waits for, in words that fit every screen. */
@Composable
internal fun Waits(screen: Screen) {
    screen.waits?.let { Waiting(stringResource(waitText(it)), Modifier.testTag("${screen.name}.wait")) }
}

@StringRes
internal fun waitText(what: Screen.Wait.What): Int = when (what) {
    Screen.Wait.What.COPY -> R.string.looking_copy_group
    Screen.Wait.What.CARD -> R.string.keep_yubikey_plugged
    Screen.Wait.What.ENGINE -> R.string.cbb_does_not_answer
    Screen.Wait.What.MOVE -> R.string.making_device_main
    else -> R.string.one_moment
}

/** Why nothing can be pressed while the engine is out of reach. */
@Composable
internal fun EngineAway(screen: Screen?) {
    if (screen?.waits != Screen.Wait.What.ENGINE) return
    Text(stringResource(waitText(Screen.Wait.What.ENGINE)), color = LocalPalette.current.textDim, modifier = Modifier.testTag("${screen.name}.away"))
}

/** Small text under a control. */
@Composable
internal fun Hint(text: String, modifier: Modifier = Modifier, align: TextAlign? = null) {
    Text(text, modifier, color = LocalPalette.current.textDim, style = MaterialTheme.typography.bodyMedium, textAlign = align)
}

/** What a person should know before they go on, with a sign. */
@Composable
internal fun Remark(text: String, sign: String, modifier: Modifier = Modifier) {
    Row(modifier.fillMaxWidth().semantics(mergeDescendants = true) {}, horizontalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
        Text(sign)
        Text(text, Modifier.weight(1f))
    }
}

/** A card of a screen, under its title if it has one: its parts under one another. */
@Composable
internal fun Card(modifier: Modifier = Modifier, title: String? = null, content: @Composable ColumnScope.() -> Unit) {
    if (title != null) Text(title, style = MaterialTheme.typography.titleSmall, color = LocalPalette.current.textDim, modifier = Modifier.semantics { heading() })
    Column(modifier.fillMaxWidth().card().padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium), content = content)
}

/** A question with a yes, whose button has this tag. */
@Composable
internal fun Question(
    title: String,
    body: String,
    yes: String,
    dismiss: () -> Unit,
    tag: String = "",
    danger: Boolean = true,
    able: Boolean = true,
    no: String = stringResource(R.string.cancel),
    noTag: String = "",
    refuse: () -> Unit = dismiss,
    field: @Composable () -> Unit = {},
    confirm: () -> Unit,
) {
    val palette = LocalPalette.current
    AlertDialog(
        onDismissRequest = refuse,
        title = { Text(title) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
                Text(body)
                field()
            }
        },
        confirmButton = {
            TextButton(enabled = able, modifier = Modifier.testTag(tag), onClick = {
                dismiss()
                confirm()
            }) { Text(yes, color = if (danger) palette.danger else palette.accent) }
        },
        dismissButton = { TextButton(onClick = refuse, modifier = Modifier.testTag(noTag)) { Text(no) } },
        containerColor = palette.surface,
        titleContentColor = palette.text,
        textContentColor = palette.textDim,
    )
}

/**
 * Whether the screens may open the camera. The pictures of the screens do
 * without it: nobody holds a code up there.
 */
internal val LocalUsesCamera = staticCompositionLocalOf { true }

/** The time of now, which a picture of a screen with a code holds still. */
internal val LocalClock = staticCompositionLocalOf<() -> Long> { System::currentTimeMillis }

/** Whether the device has a camera that reads codes. A TV has none. */
internal fun hasCamera(context: Context): Boolean =
    !Tv.isTv(context) && context.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)

/**
 * The camera that looks for codes, once it is allowed: [found] gets each text
 * that it reads, again and again while it is in sight, on the main thread. A
 * struck-out camera stands in its place where the app may not use it, with
 * [denied] under it.
 */
@Composable
internal fun CodeCamera(model: AppModel?, denied: String? = null, found: (String) -> Unit) {
    val context = LocalContext.current
    val uses = LocalUsesCamera.current
    var allowed by remember { mutableStateOf(ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) }
    var asked by rememberSaveable { mutableStateOf(false) }
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        allowed = it
        asked = true
    }
    LaunchedEffect(uses) { if (uses && !allowed && !asked) launcher.launch(Manifest.permission.CAMERA) }
    var failed by remember { mutableStateOf<Exception?>(null) }
    val shape = RoundedCornerShape(LocalStyle.current.radiusCard)
    // In the middle of a wide page.
    val wide = Modifier.fillMaxWidth().wrapContentWidth().widthIn(max = 420.dp).fillMaxWidth()
    val why = failed
    if (uses && allowed && why == null) {
        val main = remember { ContextCompat.getMainExecutor(context) }
        QrScanner(onCode = { main.execute { found(it) } }, modifier = wide.aspectRatio(1f).clip(shape), onError = { failed = it })
        return
    }
    Box(wide.aspectRatio(2f).clip(shape).background(LocalPalette.current.soft), contentAlignment = Alignment.Center) {
        Text("📷", style = MaterialTheme.typography.displaySmall, modifier = Modifier.semantics {})
    }
    when {
        why != null && model != null -> NoteText(model.describe(why, R.string.camera_failed, log = false))
        uses && asked && denied != null -> Hint(denied, align = TextAlign.Center)
    }
}

/**
 * The code that the camera read last. It counts again only once it was out of
 * sight for two seconds, so that one of no use is not sent again and again.
 */
internal class SeenCode(private val now: () -> Long = android.os.SystemClock::elapsedRealtime) {
    private var code = ""
    private var last = Long.MIN_VALUE / 2

    /** Whether [text] is another code or one that came back. */
    fun takes(text: String): Boolean {
        val read = text.trim()
        val at = now()
        val takes = read != code || at - last > 2_000
        code = read
        last = at
        return takes
    }

    /** The camera opens again, maybe on the same code. */
    fun again() {
        last = now()
    }

    /** The person goes on: the same code counts at once. */
    fun forget() {
        code = ""
    }
}

/** A day and time as the phone writes them, short. */
internal fun dayAndTime(ms: Long): String = DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT).format(Date(ms))

/** The names, as a list in the words of the language. */
@Composable
internal fun listed(names: List<String>): String = listed(LocalContext.current, names)

internal fun listed(context: Context, names: List<String>): String =
    android.icu.text.ListFormatter.getInstance(context.resources.configuration.locales[0]).format(names)
