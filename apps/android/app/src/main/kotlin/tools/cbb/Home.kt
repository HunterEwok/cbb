// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.util.Log
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.core.content.edit
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import tools.cbb.kit.Arrangement as Tiles
import tools.cbb.kit.Screens.AD
import tools.cbb.kit.Screens.HM
import tools.cbb.kit.Screens.IN
import tools.cbb.kit.Screens.NT
import tools.cbb.kit.can

private const val TAG = "cbb"

/** Tiles or a list, as the toolbar sets it; on a big screen also the orbit. */
enum class DeviceLayout(val key: String, val symbol: String, @StringRes val title: Int) {
    TILES("tiles", "▦", R.string.layout_tiles),
    LIST("list", "☰", R.string.layout_list),
    ORBIT("orbit", "◎", R.string.layout_orbit),
    ;

    companion object {
        fun of(key: String?, default: DeviceLayout): DeviceLayout = entries.firstOrNull { it.key == key } ?: default
    }
}

internal enum class HomePage { MAIN, DEVICE, SETTINGS, WHY, COLLECTION }

/**
 * The one page (docs/apps.md, Home): the house and the globe beside how
 * many devices are online, an alert only when there is one, and every
 * device of the group as tiles or a list; a device opens its details. On a big
 * screen (a tablet, a foldable's inner screen, a wide window) the sidebar
 * and the devices with the details beside them (TabletHome).
 */
@Composable
internal fun HomeScreen(model: AppModel) {
    var page by rememberSaveable { mutableStateOf(HomePage.MAIN) }
    var selected by rememberSaveable { mutableStateOf<String?>(null) }
    // The collection whose page is open, which a device's details go back to.
    var collection by rememberSaveable { mutableStateOf<String?>(null) }
    val arrange = remember { ArrangeState() }
    // The live dots come with each revision of the app's state; Home reads it once as it opens.
    LaunchedEffect(Unit) { model.refresh() }
    // The code of a new device that a link opened (AppModel.open).
    LaunchedEffect(model.linked) {
        val link = model.linked ?: return@LaunchedEffect
        model.linked = null
        model.join(link)
    }
    BackgroundSync()
    // The window's width decides, as Material's medium and expanded
    // classes do: a tablet's half of a split screen gets the phone's page.
    val wide = LocalConfiguration.current.screenWidthDp >= 600
    val main = { page = if (collection != null) HomePage.COLLECTION else HomePage.MAIN }
    CompositionLocalProvider(LocalArrange provides arrange, LocalModel provides model) {
        when (page) {
            HomePage.DEVICE -> {
                val id = selected
                BackHandler { main() }
                if (id == null || wide) {
                    // A big screen shows the details beside the devices.
                    LaunchedEffect(Unit) { main() }
                } else {
                    DeviceDetail(model, id, back = main)
                }
            }
            HomePage.SETTINGS -> SettingsScreen(model) { page = HomePage.MAIN }
            HomePage.WHY -> {
                val back = { page = HomePage.MAIN }
                BackHandler { back() }
                Page(stringResource(R.string.why_screen), back) { WhySection(model, over = back) }
            }
            HomePage.COLLECTION -> {
                val id = collection
                val leave = {
                    arrange.on = false
                    collection = null
                    page = HomePage.MAIN
                }
                BackHandler { leave() }
                if (id == null || wide) {
                    // A big screen opens a collection from its sidebar.
                    LaunchedEffect(Unit) { leave() }
                } else {
                    CollectionPage(model, id, leave) {
                        selected = it
                        page = HomePage.DEVICE
                    }
                }
            }
            HomePage.MAIN -> {
                val openCollection = { id: String ->
                    arrange.on = false
                    collection = id
                    page = HomePage.COLLECTION
                }
                if (wide) {
                    TabletHome(model, open = { page = it })
                } else {
                    HomeMain(model, open = { page = it }, openCollection) {
                        selected = it
                        page = HomePage.DEVICE
                    }
                }
            }
        }
        ArrangePrompt(model)
        arrange.pasting?.let { id ->
            val close = { arrange.pasting = null }
            val d = model.devices.firstOrNull { it.id == id }
            if (d != null) PastePage(model, d, close) else LaunchedEffect(id) { close() }
        }
    }
}

/** The phone's page. */
@Composable
private fun HomeMain(model: AppModel, open: (HomePage) -> Unit, openCollection: (String) -> Unit, select: (String) -> Unit) {
    var layout by remember { mutableStateOf(model.settings.layout.takeIf { it != DeviceLayout.ORBIT } ?: DeviceLayout.TILES) }
    val search = rememberDeviceSearch(model)
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(Tokens.spacingLarge), verticalArrangement = Arrangement.spacedBy(Tokens.spacingLarge)) {
        TopBar(model, layout, listOf(DeviceLayout.TILES, DeviceLayout.LIST), open) {
            layout = it
            model.settings.layout = it
        }
        Summary(model)
        Alerts(model, select)
        HomeFiles(model)
        AutoSendCard(model)
        model.message?.let { NoteText(it, dim = true) }
        FallbackSend(model)
        LastReceived(model)
        Devices(model, search, layout, select, openCollection)
        LostPhoneCard(model)
        HomeFooter(model, open)
    }
}

/** Home's search and filters, offered once there are more devices than fit a screen. */
@Stable
internal class DeviceSearch {
    var query by mutableStateOf("")
    var filter by mutableStateOf<DeviceFilter?>(null)

    /** The search field's focus, which Ctrl+F asks for on a big screen. */
    val field = FocusRequester()
    fun focus() {
        runCatching { field.requestFocus() }.onFailure { Log.w(TAG, "focusing the text field", it) }
    }

    /** Whether Home offers them: more than 12 devices. */
    var offered = false
    val active: Boolean get() = offered && (query.isNotBlank() || filter != null)

    /** The devices the search and the filter leave, flat. */
    fun found(devices: List<LiveGroup.Device>): List<LiveGroup.Device> {
        val q = query.trim()
        return devices.filter { d ->
            (q.isEmpty() || d.name.contains(q, ignoreCase = true) || d.system?.contains(q, ignoreCase = true) == true) &&
                (filter != DeviceFilter.ONLINE || d.online)
        }
    }
}

internal enum class DeviceFilter { ONLINE }

@Composable
internal fun rememberDeviceSearch(model: AppModel): DeviceSearch {
    val search = remember { DeviceSearch() }
    search.offered = model.devices.size > 12
    // Arrange mode is off while a search or a filter is on.
    val arrange = LocalArrange.current
    LaunchedEffect(search.active) { if (search.active) arrange.on = false }
    return search
}

/**
 * The devices: in the user's order with the collections, or flat while a
 * search or a filter is on.
 */
@Composable
internal fun Devices(model: AppModel, search: DeviceSearch, layout: DeviceLayout, select: (String) -> Unit, openCollection: (String) -> Unit) {
    if (LocalArrange.current.on) ArrangeBar()
    if (search.offered) SearchBar(search)
    if (search.active) {
        val found = search.found(model.devices)
        if (found.isEmpty()) {
            Text(stringResource(R.string.no_devices_match), color = LocalPalette.current.textDim)
        } else {
            DeviceCollection(found, layout, select)
        }
    } else {
        ArrangedDevices(model, layout, select, openCollection)
    }
}

/** The search field and the filter Online; a second tap turns it off. */
@Composable
private fun SearchBar(search: DeviceSearch) {
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
        OutlinedTextField(
            value = search.query,
            onValueChange = { search.query = it },
            singleLine = true,
            label = { Text(stringResource(R.string.search_devices)) },
            modifier = Modifier.fillMaxWidth().focusRequester(search.field),
        )
        FilterChip(
            selected = search.filter == DeviceFilter.ONLINE,
            onClick = { search.filter = if (search.filter == null) DeviceFilter.ONLINE else null },
            label = { Text(stringResource(R.string.filter_online)) },
        )
    }
}

/**
 * The name, then + on an admin phone (add a device or, on the main one, send
 * an invitation) and ⋯ (the view, arranging the devices and Settings).
 */
@Composable
private fun TopBar(model: AppModel, layout: DeviceLayout, layouts: List<DeviceLayout>, open: (HomePage) -> Unit, choose: (DeviceLayout) -> Unit) {
    val arrange = LocalArrange.current
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text(
            stringResource(R.string.cbb_name),
            style = MaterialTheme.typography.titleLarge,
            fontWeight = FontWeight.Bold,
            modifier = Modifier.weight(1f),
        )
        if (model.isAdmin) {
            AddButton(model)
            Spacer(Modifier.width(Tokens.spacingSmall))
        }
        var more by remember { mutableStateOf(false) }
        Box {
            IconText("⋯", stringResource(R.string.more)) { more = true }
            DropdownMenu(expanded = more, onDismissRequest = { more = false }) {
                // The view: each choice shows the next one.
                val next = layouts[(layouts.indexOf(layout) + 1) % layouts.size]
                DropdownMenuItem(
                    text = { Text(stringResource(R.string.view_next, stringResource(next.title))) },
                    leadingIcon = { Text(next.symbol) },
                    onClick = {
                        more = false
                        choose(next)
                    },
                )
                if (model.group.hasGroup) {
                    DropdownMenuItem(text = { Text(stringResource(if (arrange.on) R.string.arrange_done_long else R.string.arrange_devices)) }, leadingIcon = { Text("⇅") }, onClick = {
                        more = false
                        arrange.on = !arrange.on
                    })
                    if (model.customOrder) {
                        DropdownMenuItem(text = { Text(stringResource(R.string.arrange_reset)) }, onClick = {
                            more = false
                            model.arrange(Tiles.Op.Reset)
                        })
                    }
                }
                DropdownMenuItem(text = { Text(stringResource(R.string.settings)) }, leadingIcon = { Text("⚙") }, onClick = {
                    more = false
                    open(HomePage.SETTINGS)
                })
            }
        }
    }
}

/**
 * "+" of an admin: a new device (AD), or on the main device also an
 * invitation (IN). Right after the group was made here it stands in the
 * accent colour (CR6), until its first press.
 */
@Composable
internal fun AddButton(model: AppModel) {
    var adding by remember { mutableStateOf(false) }
    val add = { model.join(AppModel.Joins(AD.name)) }
    val palette = LocalPalette.current
    val mark = if (model.highlightAdd) Modifier.border(3.dp, palette.accent, CircleShape) else Modifier
    Box {
        IconText("+", stringResource(R.string.add_device), mark.testTag("add")) { if (model.isRoot) adding = true else add() }
        DropdownMenu(expanded = adding, onDismissRequest = { adding = false }) {
            DropdownMenuItem(text = { Text(stringResource(R.string.add_device)) }, onClick = {
                adding = false
                add()
            })
            DropdownMenuItem(text = { Text(stringResource(R.string.invite_send)) }, onClick = {
                adding = false
                model.join(AppModel.Joins(IN.name))
            })
        }
    }
}

/**
 * How many devices are online, of how many, beside the two switches; under
 * them what holds now: CBB off and until when, an admin's mute, and why the
 * last press of Home's buttons did not work.
 */
@Composable
internal fun Summary(model: AppModel) {
    val screen = model.screens[HM.name]
    val palette = LocalPalette.current
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text(
            stringResource(R.string.online_count, model.devices.count { it.online }, model.devices.size),
            style = MaterialTheme.typography.bodyMedium,
            color = palette.textDim,
            modifier = Modifier.weight(1f),
        )
        if (screen != null) {
            SyncSwitches(screen) {
                model.message = null
                model.screens.pressing(it, HM.name)
            }
        }
    }
    model.syncOff?.let { off ->
        Text(offTitle(LocalContext.current, off.until ?: 0), style = MaterialTheme.typography.bodySmall, color = palette.danger)
    }
    screen?.let(model::problem)?.let { Problem(HM.name, it) }
    // Another device muted this phone; any device ends the mute, this one too.
    val me = model.devices.firstOrNull { it.isSelf } ?: return
    val muted = me.muted ?: return
    val scope = rememberCoroutineScope()
    Text(
        muted.until?.let { stringResource(R.string.why_muted_until_t, dayAndTime(it)) }
            ?: stringResource(R.string.why_muted_t),
        style = MaterialTheme.typography.bodySmall,
        color = palette.danger,
    )
    if ("unmute" in me.may) {
        QuietButton(stringResource(R.string.unmute), { scope.launch { model.mute(me, false) } }, enabled = screen?.can(HM.mute) == true, fill = false)
    }
}

/**
 * How this phone's exchange stands, always at the bottom of Home. While CBB
 * is off or something is wrong, a tap opens why, with what to do
 * (docs/apps.md, "Why it does not sync").
 */
@Composable
internal fun HomeFooter(model: AppModel, open: (HomePage) -> Unit) {
    val mark = model.screens[HM.name]?.home?.mark ?: return
    val explained = mark == cbb.api.v1.HomeScreen.Mark.OFF || mark == cbb.api.v1.HomeScreen.Mark.TROUBLE
    Row(
        (if (explained) Modifier.focusRing().clickable(role = Role.Button, onClickLabel = stringResource(R.string.why_screen)) { open(HomePage.WHY) } else Modifier)
            .testTag(if (explained) "why" else "connection").fillMaxWidth().heightIn(min = 48.dp).semantics(mergeDescendants = true) {},
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.spacingSmall),
    ) {
        ConnectionMark(mark, Modifier.clearAndSetSemantics {})
        Text(stringResource(markTitle(mark)), style = MaterialTheme.typography.bodySmall, color = LocalPalette.current.textDim, modifier = Modifier.weight(1f))
        if (explained) Text("›", color = LocalPalette.current.textDim, modifier = Modifier.clearAndSetSemantics {})
    }
}

/**
 * What the person should know about the group: that it is closed, and the
 * notices of NT. [select] opens the card of a device.
 */
@Composable
internal fun Alerts(model: AppModel, select: (String) -> Unit) {
    ClosedCard(model)
    val screen = model.screens[NT.name] ?: return
    NoticesCard(
        screen, model.problem(screen), model.devices.associate { it.id to it.name },
        go = { way ->
            when (way) {
                is NoticesWay.Answer -> model.join(AppModel.Joins(AD.name, request = way.request))
                NoticesWay.Leave -> model.leaveAtOnce()
                NoticesWay.Move -> model.openMove()
                is NoticesWay.Device -> select(way.id)
            }
        },
    ) { button, with -> model.screens.pressing(button, NT.name, with) }
}

/**
 * "Lost a phone?" on the main phone: only the recovery key moves the group to
 * another device. Closed once, it stays closed.
 */
@Composable
internal fun LostPhoneCard(model: AppModel) {
    if (!model.isRoot) return
    val context = LocalContext.current
    val prefs = remember { context.getSharedPreferences("tips", android.content.Context.MODE_PRIVATE) }
    var closed by remember { mutableStateOf(prefs.getBoolean("lostPhoneCard", false)) }
    if (closed) return
    val palette = LocalPalette.current
    Column(Modifier.fillMaxWidth().card().padding(Tokens.spacingMedium), verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(stringResource(R.string.lost_phone), style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
            IconText("✕", stringResource(R.string.close), small = true) {
                closed = true
                prefs.edit().putBoolean("lostPhoneCard", true).apply()
            }
        }
        Text(stringResource(R.string.lost_phone_note), style = MaterialTheme.typography.bodyMedium, color = palette.textDim)
        // The guide on cbb.tools, in the app's language (NT7).
        Text(
            stringResource(R.string.if_device_lost_stolen),
            color = palette.accent,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.heightIn(min = 48.dp).focusRing().clickable(role = Role.Button) {
                context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(sitePage(context, "docs/guide/lost-device.html"))))
            }.padding(vertical = Tokens.spacingMedium),
        )
    }
}

/**
 * When the app could not read what was copied as it opened (Android lets
 * only the app in front read it, and the user's own settings may stop it),
 * one small button sends it.
 */
@Composable
internal fun FallbackSend(model: AppModel) {
    if (!model.sendFailed) return
    val scope = rememberCoroutineScope()
    QuietButton(stringResource(R.string.send_copy), enabled = !model.busy, onClick = { scope.launch { model.sync() } })
}

/**
 * The last copy that came from another device: from which device
 * and its text, a secret without it, with Copy, which puts it in the
 * clipboard. Copy, or a newer copy, takes the line away.
 */
@Composable
internal fun LastReceived(model: AppModel) {
    val r = model.received ?: return
    val scope = rememberCoroutineScope()
    // The line goes when the copy's own lifetime ends.
    LaunchedEffect(r.id, r.untilMS) {
        kotlinx.coroutines.delay(maxOf(0L, r.untilMS - System.currentTimeMillis()))
        model.receivedExpired(r.id)
    }
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) {
            Text(stringResource(R.string.last_received, r.from), style = MaterialTheme.typography.bodySmall, color = LocalPalette.current.textDim)
            if (r.text.isNotEmpty()) Text(r.text, maxLines = 2, overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis)
        }
        Spacer(Modifier.width(Tokens.spacingSmall))
        // Beside the text the button takes only its own width, so the text keeps the rest.
        QuietButton(stringResource(R.string.push_copy), enabled = !model.busy, fill = false, onClick = { scope.launch { model.copyReceived() } })
    }
}

/** The devices as tiles or as a list; each one opens its details. */
@Composable
internal fun DeviceCollection(devices: List<LiveGroup.Device>, layout: DeviceLayout, select: (String) -> Unit) {
    if (devices.isEmpty()) {
        Text(stringResource(R.string.no_computers), color = LocalPalette.current.textDim)
        return
    }
    if (layout == DeviceLayout.LIST) {
        Column(verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall)) {
            for (d in devices) DeviceRow(d, open = { select(d.id) })
        }
        return
    }
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val columns = maxOf(2, (maxWidth / 160.dp).toInt())
        Column(verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
            for (row in devices.chunked(columns)) {
                Row(Modifier.height(IntrinsicSize.Max), horizontalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
                    for (d in row) DeviceTile(d, Modifier.weight(1f).fillMaxHeight(), open = { select(d.id) })
                    repeat(columns - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
        }
    }
}

/** A device as a tile: its icon and live dot, its name, its system and where it stands. */
@Composable
internal fun DeviceTile(d: LiveGroup.Device, modifier: Modifier, open: (() -> Unit)?, menu: (() -> Unit)? = null) {
    val model = LocalModel.current
    val muted = model?.shownMuted(d) == true
    val corner = model?.mayMute(d) == true
    Box(modifier.chosen(d).pasteDrop(d)) {
        Column(
            // As high as its row, which ends where the highest of its tiles does.
            Modifier.fillMaxWidth().fillMaxHeight().glassTile()
                .then(if (muted) Modifier.dashedOutline(LocalPalette.current.danger, LocalStyle.current.radiusTile) else Modifier)
                .focusRing().tap(open, menu).padding(Tokens.spacingMedium).liveState(d),
            verticalArrangement = Arrangement.spacedBy(Tokens.spacingSmall),
        ) {
            Row(verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                DeviceIcon(d)
                OnlineDot(d.online)
                Spacer(Modifier.weight(1f))
                if (corner) Spacer(Modifier.width(28.dp))
            }
            Text(d.name, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
            DeviceSubtitle(d)
        }
        if (model != null && corner) MuteCorner(model, d, muted, Modifier.align(Alignment.TopEnd))
    }
}

/** The app's model for the tiles, which reach it through the composition. */
internal val LocalModel = staticCompositionLocalOf<AppModel?> { null }

/**
 * The small button in another device's tile corner (docs/apps.md, "Muting
 * from the tile"): mutes it for the group or unmutes it. A tap holds until
 * undone; a long press picks a time. The tile shows the new state at once.
 */
@Composable
private fun MuteCorner(model: AppModel, d: LiveGroup.Device, muted: Boolean, modifier: Modifier) {
    val palette = LocalPalette.current
    val style = LocalStyle.current
    val scope = rememberCoroutineScope()
    val haptics = LocalHapticFeedback.current
    var times by remember { mutableStateOf(false) }
    val label = stringResource(if (muted) R.string.unmute else R.string.mute)
    val shape = RoundedCornerShape(style.radiusChip)
    Box(modifier) {
        Box(
            Modifier.size(44.dp)
                .combinedClickable(
                    role = Role.Switch,
                    onClickLabel = label,
                    onClick = {
                        haptics.performHapticFeedback(HapticFeedbackType.ToggleOn)
                        scope.launch { model.mute(d, !muted) }
                    },
                    onLongClickLabel = if (muted) null else stringResource(R.string.pause_for_a_time),
                    onLongClick = if (muted) null else ({ times = true }),
                )
                .semantics {
                    contentDescription = "$label, ${d.name}"
                    stateDescription = label
                },
            contentAlignment = Alignment.Center,
        ) {
            Box(
                Modifier.size(28.dp).clip(shape).background(if (muted) palette.danger else Color.Transparent)
                    .border(maxOf(style.stroke, 1.dp), if (muted) palette.danger else palette.line, shape),
                contentAlignment = Alignment.Center,
            ) {
                SwitchGlyph(if (muted) "speaker-off" else "speaker", if (muted) palette.onAccent else palette.textDim, 16.dp)
            }
        }
        DropdownMenu(expanded = times, onDismissRequest = { times = false }) {
            for (t in MuteTime.entries) {
                DropdownMenuItem(text = { Text(stringResource(t.title)) }, onClick = {
                    times = false
                    scope.launch { model.mute(d, true, t.ms()) }
                })
            }
        }
    }
}

/** A device as a row of the list. */
@Composable
internal fun DeviceRow(d: LiveGroup.Device, modifier: Modifier = Modifier, open: (() -> Unit)?, menu: (() -> Unit)? = null) {
    val palette = LocalPalette.current
    Row(
        modifier.fillMaxWidth().heightIn(min = 60.dp).chosen(d).pasteDrop(d).card().focusRing().tap(open, menu)
            .padding(horizontal = Tokens.spacingMedium, vertical = Tokens.spacingSmall).liveState(d),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DeviceIcon(d, 36.dp)
        Column(Modifier.weight(1f).padding(horizontal = Tokens.spacingMedium)) {
            Text(d.name, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
            DeviceSubtitle(d)
        }
        OnlineDot(d.online)
        if (open != null) Text("›", color = palette.textDim, modifier = Modifier.padding(start = Tokens.spacingSmall))
    }
}

/** The system (or kind) of a device, then where it stands, on two lines when one is too narrow. */
@Composable
internal fun DeviceSubtitle(d: LiveGroup.Device) {
    val first = d.system ?: stringResource(d.kind.title)
    val text = (listOf(first) + d.marks.map { stringResource(it) }).joinToString(" · ")
    val palette = LocalPalette.current
    val off = d.syncOff?.takeIf { d.isSelf }
    val mark = when {
        d.muted != null -> stringResource(R.string.muted_mark)
        off != null -> offTitle(LocalContext.current, off.until ?: 0)
        else -> null
    }
    if (mark != null) {
        // Muted, or this phone's sync off, shows in the danger colour, after where it stands.
        Text(
            buildAnnotatedString {
                append("$text · ")
                withStyle(SpanStyle(color = palette.danger)) { append(mark) }
            },
            style = MaterialTheme.typography.bodySmall, color = palette.textDim, maxLines = 3, overflow = TextOverflow.Ellipsis,
        )
        return
    }
    Text(text, style = MaterialTheme.typography.bodySmall, color = palette.textDim, maxLines = 3, overflow = TextOverflow.Ellipsis)
}

/** One element for TalkBack, which says whether it is online. */
@Composable
private fun Modifier.liveState(d: LiveGroup.Device): Modifier {
    val state = stringResource(if (d.online) R.string.online else R.string.offline)
    return semantics(mergeDescendants = true) { stateDescription = state }
}

/**
 * Keeps syncing in the background: the service, and on Android 13 and later
 * the permission for its notification, asked once.
 */
@Composable
private fun BackgroundSync() {
    val context = LocalContext.current
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { SyncService.start(context) }
    LaunchedEffect(Unit) {
        val permission = Manifest.permission.POST_NOTIFICATIONS
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(context, permission) != PackageManager.PERMISSION_GRANTED
        ) {
            launcher.launch(permission)
        } else {
            SyncService.start(context)
        }
    }
}
