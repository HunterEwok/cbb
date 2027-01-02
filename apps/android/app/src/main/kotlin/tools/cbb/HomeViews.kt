// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.content.SharedPreferences
import androidx.annotation.StringRes
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.core.content.edit
import cbb.api.v1.HomeScreen.Mark
import cbb.api.v1.Screen
import cbb.api.v1.ScreenOpen
import cbb.api.v1.ScreenPress
import kotlin.math.asin
import kotlin.math.sqrt
import okio.ByteString.Companion.decodeHex
import tools.cbb.kit.Screens.HM
import tools.cbb.kit.Screens.NT
import tools.cbb.kit.can
import tools.cbb.kit.has

/**
 * The two switches of Home (docs/scenario.md, HM): the globe for sync over
 * the internet, the power symbol for CBB on this device. While CBB is off the
 * globe waits, pale, and keeps its position.
 */
@Composable
internal fun SyncSwitches(screen: Screen, press: (String) -> Unit) {
    val home = screen.home
    val (internet, on) = (home?.internet == true) to (home?.on == true)
    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        RoundSwitch(
            Path::globe, stringResource(R.string.internet), internet, screen.can(HM.internetOn) || screen.can(HM.internetOff),
            Modifier.testTag(if (internet) HM.internetOff else HM.internetOn),
        ) { press(if (it) HM.internetOn else HM.internetOff) }
        RoundSwitch(
            Path::power, stringResource(R.string.cbb_name), on, screen.can(HM.on) || screen.can(HM.off),
            Modifier.testTag(if (screen.has(HM.on)) HM.on else HM.off),
        ) { press(if (it) HM.on else HM.off) }
    }
}

/** CBB is off here, and until when. */
internal fun offTitle(context: Context, untilMs: Long): String =
    MuteTime.until(context, untilMs)?.let { context.getString(R.string.sync_off_until_2, it) } ?: context.getString(R.string.sync_off_2)

/**
 * The question before this device syncs over the internet for the first time
 * (HM8), over whatever screen asked for it.
 */
@Composable
internal fun InternetQuestion(screen: Screen?, press: (String) -> Unit) {
    if (screen?.home?.asks != true) return
    // The answer is given once, and the question goes at once with it.
    var answered by remember { mutableStateOf(false) }
    if (answered) return
    Question(
        stringResource(R.string.turn_sync_over),
        stringResource(R.string.away_body),
        stringResource(R.string.turn_on),
        dismiss = { answered = true }, tag = HM.agree, danger = false, able = screen.can(HM.agree), noTag = HM.decline,
        refuse = {
            answered = true
            press(HM.decline)
        },
    ) { press(HM.agree) }
}

/**
 * One of the two switches as a round button. Off, its symbol is struck
 * through and the colours stay. TalkBack reads a switch.
 */
@Composable
private fun RoundSwitch(draw: Path.() -> Unit, title: String, on: Boolean, enabled: Boolean, modifier: Modifier, set: (Boolean) -> Unit) {
    val palette = LocalPalette.current
    Box(
        modifier.size(48.dp).focusRing(CircleShape).clip(CircleShape).background(palette.soft)
            .toggleable(on, enabled = enabled, role = Role.Switch, onValueChange = set)
            .semantics { contentDescription = title }
            .alpha(if (enabled) 1f else 0.4f),
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.size(22.dp)) {
            withTransform({ scale(size.width / 24, size.height / 24, Offset.Zero) }) {
                drawPath(Path().apply(draw), palette.accent, style = Stroke(2f, cap = StrokeCap.Round))
                if (!on) drawLine(palette.accent, Offset(4f, 4f), Offset(20f, 20f), 2.4f, StrokeCap.Round)
            }
        }
    }
}

private fun Path.power() {
    moveTo(12f, 3f)
    lineTo(12f, 12f)
    // A circle of 8 around (12, 12.3), open at the top.
    val gap = degrees(asin(5.6f / 8))
    arcTo(Rect(Offset(12f, 12.31f), 8f), -90 + gap, 360 - 2 * gap, forceMoveTo = true)
}

private fun Path.globe() {
    addOval(Rect(3f, 3f, 21f, 21f))
    addOval(Rect(8f, 3f, 16f, 21f))
    moveTo(3f, 12f)
    lineTo(21f, 12f)
}

private fun degrees(radians: Float): Float = Math.toDegrees(radians.toDouble()).toFloat()

/**
 * How the exchange stands, as one symbol on a circle: green signal bars, a
 * yellow house while only the local network is on, Wi-Fi in a red prohibition
 * sign while CBB is off, Wi-Fi with a red "!" while something is wrong. The
 * colours are the same in every theme, and in the Apple apps.
 */
@Composable
internal fun ConnectionMark(mark: Mark, modifier: Modifier = Modifier, size: Dp = 34.dp) {
    val title = stringResource(markTitle(mark))
    val ground = when (mark) {
        Mark.LOCAL -> Color(0xFFFFF1C7)
        Mark.OFF, Mark.TROUBLE -> Color(0xFFFDE3E1)
        else -> Color(0xFFDDF3E6)
    }
    Canvas(
        modifier.size(size).clip(CircleShape).background(ground).semantics {
            contentDescription = title
            role = Role.Image
        },
    ) {
        // The signs draw in a box of 37, which the prohibition sign fills; the
        // bars and the house in a box of 24 inside it.
        val unit = this.size.width / (if (mark == Mark.OFF || mark == Mark.TROUBLE) 37f else 40.8f)
        withTransform({
            translate(this@Canvas.size.width / 2 - 12 * unit, this@Canvas.size.height / 2 - 12 * unit)
            scale(unit, unit, Offset.Zero)
        }) {
            when (mark) {
                Mark.LOCAL -> line(Path().apply(Path::house), Color(0xFF7A5200), 2.2f)
                Mark.OFF -> {
                    wifi()
                    drawCircle(RED, 16.6f, Offset(12f, 12f), style = Stroke(2.6f))
                    drawLine(RED, Offset(0.3f, 23.7f), Offset(23.7f, 0.3f), 2.6f, StrokeCap.Round)
                }
                Mark.TROUBLE -> {
                    wifi()
                    drawCircle(RED, 6f, Offset(12f, 5f))
                    drawLine(Color.White, Offset(12f, 1.9f), Offset(12f, 5.8f), 2f, StrokeCap.Round)
                    drawCircle(Color.White, 1.05f, Offset(12f, 8.2f))
                }
                else -> for ((x, top) in BARS) drawLine(Color(0xFF0B6B3A), Offset(x, 20f), Offset(x, top), 2.2f, StrokeCap.Round)
            }
        }
    }
}

private val RED = Color(0xFFD92D20)
private val DARK = Color(0xFF2B2F36)
private val BARS = listOf(4f to 17f, 9f to 13f, 14f to 9f, 19f to 5f)

/** The mark in words, for TalkBack. */
@StringRes
internal fun markTitle(mark: Mark): Int = when (mark) {
    Mark.LOCAL -> R.string.local_network_only
    Mark.OFF -> R.string.cbb_off
    Mark.TROUBLE -> R.string.connection_problem
    else -> R.string.connected
}

private fun DrawScope.line(path: Path, color: Color, width: Float) =
    drawPath(path, color, style = Stroke(width, cap = StrokeCap.Round, join = StrokeJoin.Round))

private fun Path.house() {
    moveTo(3f, 11f)
    lineTo(12f, 4f)
    lineTo(21f, 11f)
    moveTo(5f, 10f)
    lineTo(5f, 20f)
    lineTo(19f, 20f)
    lineTo(19f, 10f)
}

private fun DrawScope.wifi() {
    for ((x, y, r) in listOf(Triple(3f, 10f, 13f), Triple(6.5f, 13.5f, 8f), Triple(9.5f, 16.8f, 3.5f))) {
        // The arc of radius r over the middle, from x to its mirror at 24 - x, both ends at y.
        val centre = Offset(12f, y + sqrt(r * r - (12 - x) * (12 - x)))
        val half = degrees(asin((12 - x) / r))
        drawArc(DARK, -90 - half, 2 * half, false, centre - Offset(r, r), Size(2 * r, 2 * r), style = Stroke(2.2f, cap = StrokeCap.Round))
    }
    drawCircle(DARK, 1.3f, Offset(12f, 19.8f))
}

// HM and NT are open for as long as this device is in a group. What the person
// said in them once the app keeps, since the logic has no disk.

private const val AGREED = "internetAgreed"
private const val CLOSED = "closedNotices"

/** Opens those of the two that are not, or closes both. */
internal suspend fun ScreenStore.stay(inGroup: Boolean, kept: SharedPreferences) {
    for (name in listOf(HM.name, NT.name)) {
        if (!inGroup) {
            if (this[name] != null) close(name)
            continue
        }
        // A defect that comes back each time leaves it closed.
        if (this[name] != null || opens(name) || defects >= 10) continue
        open(ScreenOpen(screen = name, agreed = kept.getBoolean(AGREED, false), closed = kept.getString(CLOSED, null)?.lines()?.filter { it.isNotEmpty() }.orEmpty()))
    }
}

/** Keeps what the person said once. */
internal fun SharedPreferences.keep(screen: Screen) {
    if (screen.home?.agreed == true) edit { putBoolean(AGREED, true) }
    screen.notices?.let { n -> edit { putString(CLOSED, n.closed.joinToString("\n")) } }
}

/**
 * Mutes the device with this ID in hex from its tile, for [forMs]
 * milliseconds, 0 for until it is unmuted, or unmutes it (HM11).
 */
internal suspend fun ScreenStore.mute(id: String, on: Boolean, forMs: Long = 0) =
    press(HM.mute, HM.name, ScreenPress(mute = ScreenPress.Mute(device = id.decodeHex(), on = on, for_ms = maxOf(0, forMs))))
