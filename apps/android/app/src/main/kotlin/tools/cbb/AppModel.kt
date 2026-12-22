// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.annotation.StringRes
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import cbb.api.v1.Notice
import cbb.api.v1.ProcessState
import tools.cbb.kit.Engine
import tools.cbb.kit.RecoveryCard
import tools.cbb.kit.Arrangement
import tools.cbb.kit.BugReports
import tools.cbb.kit.Content
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import java.io.File
import java.time.Instant

/**
 * What the app shows and does; the screens only read it and call it. Its
 * state is Compose state, changed on the main thread.
 */
class AppModel(private val app: Context) {
    /** BEFORE_06: the app's folder holds a group made before 0.6, which the person leaves first (D-126). */
    enum class Phase { START, JOINING, HOME, BEFORE_06 }

    /** One line about the last action, in plain words, and the error underneath when details are on. */
    data class Note(@StringRes val text: Int, val detail: String? = null, val error: Boolean = false, val args: List<String> = emptyList())

    val settings = Settings(app)

    /** On a TV: it joins a phone's group, as a member without an admin key, and takes the D-pad (Tv). */
    val isTv = Tv.isTv(app)
    val notifier = Notifier(app).also { n ->
        // From the thread that saw the event: the watch hears of it on the main thread.
        n.onEvent = { Handler(Looper.getMainLooper()).post { WatchLink.update(app, this) } }
    }
    val group = LiveGroup(app).also { g ->
        g.onCopy = { text, kind, ttlMS -> Clipboard.write(app, text, kind, ttlMS) }
        g.onImage = { file, alt -> Clipboard.writeImage(app, file, alt) }
        g.onReceived = { Handler(Looper.getMainLooper()).post { received = g.lastReceived } }
        // In the background too: the service keeps the connections that bring the records.
        // Off the node's thread, which may hold its own lock while it hands records over.
        g.onRecords = { Thread({ notifier.observe(g.devices) }, "events").start() }
        // The Bluetooth keyboard, when its user turned it on.
        g.keyboard.apply()
    }

    /**
     * Bug reports (docs/core-api.md, "Bug reports"): in debug mode a break
     * shows whole in the message and the log, and nothing is asked; in
     * release mode [bug] holds the report to ask about ("Oops, something
     * broke"), which the user allows or cancels.
     */
    val bugs by lazy { BugReports(ToolsEngine.of(app), ::postBug) }
    var bug by mutableStateOf<BugReports.Offer?>(null)
        private set

    var phase by mutableStateOf(if (group.hasGroup) Phase.HOME else if (group.before06) Phase.BEFORE_06 else Phase.START)
        private set
    private var listed by mutableStateOf(group.devices)

    /**
     * The devices and collections, this phone among them, in the user's
     * order as the member keeps it (docs/apps.md, "What the member shows"),
     * and whether the user changed it.
     */
    var arranged by mutableStateOf<List<Arranged>>(emptyList())
        private set
    var customOrder by mutableStateOf(false)
        private set

    /** Every device of the group, this phone included, in the group's order. */
    var devices: List<LiveGroup.Device>
        get() = listed
        private set(v) {
            listed = v
            loadTiles()
        }

    init {
        loadTiles()
        group.onPanic = { details -> broke("panic", "panic", details) }
        // Reports that waited for the network go now, and one that waits for
        // the person's answer is asked about.
        Thread({
            runCatching { bugs.send() }.onFailure { Log.w(TAG, "sending the waiting bug reports", it) }
            val waiting = runCatching { bugs.waiting() }.getOrNull()
            if (waiting?.action == "ask" && !settings.showsErrorDetails) Handler(Looper.getMainLooper()).post { bug = waiting }
        }, "bugs").start()
        // A command from an admin changes this phone's mode on the node's thread.
        group.onModeChanged = {
            Handler(Looper.getMainLooper()).post { devices = group.devices }
            SyncTileService.changed(app)
        }
    }
    val computers: List<LiveGroup.Device> get() = devices.filter { !it.isSelf }
    private var shownMessage by mutableStateOf<Note?>(null)
    var message: Note?
        get() = shownMessage
        set(value) {
            shownMessage = value
            messageIn = null
        }

    /** How things stood at the first update after the message came, which already shows what its action changed (a new hub stays a hub): once they stand otherwise, as when the hub that refused is a hub no more, update takes it off the screen. */
    private var messageIn: String? = null

    /** What a message may depend on: sync from the internet here and which devices are hubs. */
    private fun situation(): String =
        "${away?.on}|${away?.status}|" + devices.filter { it.hub != null }.joinToString(",") { it.id }

    var busy by mutableStateOf(false)
        private set

    var isAdmin by mutableStateOf(group.isAdmin)
        private set

    /** Whether this phone holds the group's root, which ends conflicts. */
    var isRoot by mutableStateOf(false)
        private set

    /**
     * The group removed this phone. The app then leaves the group by itself
     * (D-141): it deletes the group's keys and files and goes back to Start,
     * ready to join again. The card on Home offers Leave only when that failed.
     */
    var removed by mutableStateOf(false)
        private set

    /**
     * How many refreshes in a row saw this phone removed: one is not enough
     * to delete its keys, as a list read in the middle of a change could lack it for a moment.
     */
    private var removedSeen = 0

    /** A leave of a removed phone is under way. */
    private var leavingRemoved = false

    /** The member's notices about the group (docs/apps.md, "Notices"), on Home. */
    var notices by mutableStateOf<List<Notice>>(emptyList())
        private set

    /** The group's root changed, until the person saw it (docs/apps.md, "Changing the main device"). */
    var rootChanged by mutableStateOf<LiveGroup.RootChange?>(null)
        private set

    var theme by mutableStateOf(settings.theme)
        private set
    var appearance by mutableStateOf(settings.appearance)
        private set

    /** Sync over the internet as Settings shows it: null without a group. */
    data class Away(val on: Boolean, val status: AwayFromHome.Status, val error: Note? = null)

    var away by mutableStateOf<Away?>(null)
        private set

    /** What turning it on or off said, when it failed. */
    var awayNote by mutableStateOf<Note?>(null)
        private set

    /** The group's key level, on the root phone; null elsewhere. */
    var keyLevel by mutableStateOf<String?>(null)
        private set

    /** What the last change to the key level said. */
    var keyLevelNote by mutableStateOf<Note?>(null)
        private set

    /** How long a copy and a secret live, in milliseconds, on an admin phone; null elsewhere (D-129). */
    var ttlMS by mutableStateOf<Pair<Long, Long>?>(null)
        private set

    /** What the last change to the lifetimes said. */
    var ttlNote by mutableStateOf<Note?>(null)
        private set

    /** What the last change to the recovery key said. */
    var recoveryNote by mutableStateOf<Note?>(null)

    /** What the screen asks while the phone waits for a YubiKey over NFC: a string, or null when it does not wait. */
    var cardPrompt by mutableStateOf<Int?>(null)
        private set

    /** What the last try to make the watch an admin said. */
    var watchNote by mutableStateOf<Note?>(null)
        private set

    /**
     * The phone at a blind relay as Settings shows it (docs/design.md,
     * "Blind relay"): where it stands, why the relay does not take it, the
     * relay, and the group's devices there and the connections through it.
     */
    data class BlindRelay(
        val status: RelayOnPhone.Status,
        val error: Note? = null,
        val relay: HubState.Forwarder? = null,
        val online: Int = 0,
        val through: Int = 0,
        /** Whether this phone sets the relay: on a group of 0.6 only the root does, for the whole group. */
        val editable: Boolean = true,
        /** On the root phone of a group of 0.6: the group's server credentials expired, so the relay and the hubs' forwarders take nobody until the root key renews them. */
        val periodOverdue: Boolean = false,
        /** The relay is the project's (cbb.tools), named rather than shown by its address. */
        val project: Boolean = false,
    )

    var blindRelay by mutableStateOf<BlindRelay?>(null)
        private set

    /** What the last change to the relay said, when it failed. */
    var relayNote by mutableStateOf<Note?>(null)
        private set

    /** The relay's last error, logged once. */
    private var relayError: String? = null

    /**
     * A remote invitation as Home's + shows it: its text for the QR code,
     * when it expires, the file to share as the fallback, and the device
     * waiting for the user's answer.
     */
    data class Invite(val text: String, val expires: Instant, val file: File, val request: LiveGroup.Asking? = null)

    // Set here only; internal for the unit tests that show its screen.
    var invite by mutableStateOf<Invite?>(null)
        internal set

    /** How the last invitation ended, or why it did not open. */
    var inviteNote by mutableStateOf<Note?>(null)
        private set

    /** The update of an APK installed from a release (ApkUpdate), and its state for Settings. */
    val apkUpdate = ApkUpdate(app)
    var apkState by mutableStateOf(apkUpdate.state)
        private set

    init {
        apkUpdate.onChange = { apkState = apkUpdate.state }
    }

    private var invitation: LiveGroup.Invitation? = null
    private var answer: CompletableDeferred<Boolean>? = null
    private val main = Handler(Looper.getMainLooper())

    fun choose(theme: String) {
        settings.theme = theme
        this.theme = theme
        WatchLink.update(app, this)
    }

    fun choose(appearance: Appearance) {
        settings.appearance = appearance
        this.appearance = appearance
    }

    /** At the first launch: makes this phone's own key, once. */
    suspend fun prepare() {
        if (phase != Phase.START || settings.prepared) return
        try {
            withContext(Dispatchers.IO) { group.prepare() }
            settings.prepared = true
        } catch (e: Exception) {
            message = describe(e)
        }
    }

    /**
     * Whether this device guards its keys as a phone does (Keys.guardsLikeAPhone):
     * null until checkKeys has asked, or when the Keystore cannot tell.
     */
    var guardsLikeAPhone by mutableStateOf<Boolean?>(null)
        private set

    suspend fun checkKeys() {
        guardsLikeAPhone = withContext(Dispatchers.IO) { Keys.guardsLikeAPhone(app) }
    }

    /** Opens the screen that joins another device's group, always as a member. */
    fun startJoining() {
        message = null
        joiningInvite = null
        phase = Phase.JOINING
    }

    /** A remote invitation the user scanned, opened or pasted, which waits to be accepted or declined (docs/apps.md, Start). */
    data class PendingInvite(val text: String)

    var pendingInvite by mutableStateOf<PendingInvite?>(null)
        private set

    /** The invitation the join screen joins by, once accepted. */
    var joiningInvite by mutableStateOf<PendingInvite?>(null)
        private set

    /** The fingerprint this phone shows while it joins by an invitation. */
    var inviteFingerprint by mutableStateOf<String?>(null)
        private set

    /**
     * Reads a remote invitation the user scanned, opened or pasted, for the
     * screen that accepts or declines it; false with a message when it is
     * none or the phone is in a group already.
     * It carries no expiry: the hub refuses one whose time is over.
     */
    fun readInvitation(text: String): Boolean {
        val t = text.trim()
        if (phase != Phase.START) {
            message = Note(R.string.invitation_has_group, error = true)
            return false
        }
        return try {
            group.readInvite(t)
            message = null
            pendingInvite = PendingInvite(t)
            true
        } catch (e: Engine.Failure) {
            if (e.code != "join/not_invite") throw e
            Log.i(TAG, "not an invitation: ${e.error.message}: ${e.error.details}")
            message = Note(R.string.invitation_not_one, if (settings.showsErrorDetails) e.toString() else null, error = true)
            false
        } catch (e: Exception) {
            message = describe(e)
            false
        }
    }

    /** The user declined the invitation: nothing is sent. */
    fun declineInvitation() {
        pendingInvite = null
    }

    /** The user accepted the invitation: the join screen joins by it. */
    fun acceptInvitation() {
        val p = pendingInvite ?: return
        pendingInvite = null
        message = null
        joiningInvite = p
        phase = Phase.JOINING
    }

    /**
     * Joins by the accepted invitation: shows the fingerprint for the
     * inviting admin to compare, then goes Home once admitted. The join
     * screen runs it as its effect, so leaving the screen cancels it.
     */
    suspend fun joinByInvite() {
        val p = joiningInvite ?: return
        try {
            group.joinByInvite(p.text) { fp -> main.post { inviteFingerprint = fp } }
            joiningInvite = null
            update()
            phase = Phase.HOME
            message = Note(R.string.invitation_joined)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            message = describe(e)
        } finally {
            inviteFingerprint = null
        }
    }

    // Pairing on 0.6: the window and the joiner

    /** The recovery sheet of the group of 0.6 this phone just made, shown once until the person says it is kept. */
    var newSheet by mutableStateOf<LiveGroup.RecoverySheet?>(null)
        private set

    /** The person kept the new group's recovery sheet, or chose to keep no copy: the group's creation ends. */
    fun sheetDone() {
        newSheet = null
        Thread({ group.sheetKept() }, "sheet").start()
    }

    /** The open window's QR code and its six digits, while "Add a device" shows them. */
    var windowQr by mutableStateOf<String?>(null)
        private set
    var windowDigits by mutableStateOf<String?>(null)
        private set

    /**
     * "Add a device" on 0.6: makes the group first on a phone without one
     * (its recovery sheet shows over the window), then opens the window
     * until a device joins. "Add a device" runs it as its effect, so leaving
     * it closes the window. Answers whether a device joined.
     *
     * A group made here takes the phone Home only once the window ends:
     * Start shows this window, and leaving Start while it is open would
     * close it the moment it opened.
     */
    suspend fun addByWindow(): Boolean {
        message = null
        var made = false
        try {
            if (!group.hasGroup) {
                busy = true
                newSheet = group.newGroup06()
                made = true
                busy = false
                update()
            }
            val name = group.openWindow { qr, digits ->
                main.post {
                    windowQr = qr
                    windowDigits = digits
                }
            }
            message = Note(R.string.window_joined)
            Log.i(TAG, "$name joined through this phone's window")
            update()
            return true
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            message = describe(e)
            return false
        } finally {
            busy = false
            windowQr = null
            windowDigits = null
            if (made && phase == Phase.START) phase = Phase.HOME
        }
    }

    /**
     * Joins a group of 0.6 by a window's scanned or pasted QR code, or by
     * the six digits the person typed from the window's screen (the window
     * is then found on the local network), then goes Home. The join screen
     * runs it, so leaving the screen cancels it.
     */
    suspend fun joinByWindow(text: String): Boolean {
        val t = text.trim()
        val digits = t.filter { !it.isWhitespace() }
        val typed = digits.length == 6 && digits.all { it in '0'..'9' }
        if (!typed && !t.startsWith(WINDOW_QR)) {
            message = Note(R.string.not_a_window_code, error = true)
            return false
        }
        message = null
        busy = true
        try {
            if (typed) group.joinByWindow("", digits) else group.joinByWindow(t)
            update()
            phase = Phase.HOME
            return true
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            message = describe(e)
            return false
        } finally {
            busy = false
        }
    }

    /** Leaves the join screen without joining. */
    fun cancelJoin() {
        joiningInvite = null
        inviteFingerprint = null
        message = null
        phase = Phase.START
    }

    /** The last copy that came from another device, which Home shows with Copy (D-128). */
    var received by mutableStateOf<LiveGroup.Received?>(null)
        private set

    /** The last received line's time ran out (D-129). */
    fun receivedExpired(id: String) {
        if (received?.id == id) group.dismissReceived()
    }

    /** Copy on Home's last received line: the copy goes into the clipboard and the line goes. */
    suspend fun copyReceived() {
        val r = received ?: return
        try {
            when (val got = withContext(Dispatchers.IO) { group.copyReceived(r.id) }) {
                is LiveGroup.Got.Text -> Clipboard.write(app, got.text, got.kind, got.ttlMS)
                is LiveGroup.Got.Image -> Clipboard.writeImage(app, got.file, got.alt)
                is LiveGroup.Got.Files, null -> {}
            }
            group.dismissReceived()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            message = describe(e)
        }
    }

    /** Counts the syncs started, so that only the newest one says how it went. */
    private var syncs = 0

    /**
     * The one big button, which swaps the clipboard with the group's copy;
     * opening, which swaps nothing (D-128); secret sends the clipboard's
     * text as a secret (Send as a secret).
     */
    suspend fun sync(opening: Boolean = false, secret: Boolean = false) {
        busy = true
        val mine = ++syncs
        try {
            val (result, fetched) = withContext(Dispatchers.IO) { group.sync(opening, secret) { Clipboard.readForSync(app) } }
            // A sync started meanwhile (the button pressed while the one as
            // the app opened was still going) says how it went, not this one.
            if (mine != syncs) return
            when (fetched) {
                is LiveGroup.Got.Text -> Clipboard.write(app, fetched.text, fetched.kind, fetched.ttlMS)
                is LiveGroup.Got.Image -> Clipboard.writeImage(app, fetched.file, fetched.alt)
                is LiveGroup.Got.Files -> {}
                null -> {}
            }
            sendFailed = false
            message = if (fetched is LiveGroup.Got.Files) Note(if (fetched.gallery) R.string.saved_to_gallery else R.string.files_saved) else Note(
                when (result) {
                    LiveGroup.SyncResult.SENT -> R.string.sent
                    LiveGroup.SyncResult.FETCHED -> R.string.fetched
                    LiveGroup.SyncResult.SWAPPED -> R.string.swapped
                    LiveGroup.SyncResult.NOTHING_NEW -> R.string.nothing_new
                },
            )
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            if (mine == syncs) message = describe(e)
        } finally {
            if (mine == syncs) busy = false
            update()
        }
    }

    /**
     * What the app does as it opens (docs/apps.md, Home; D-128): a
     * clipboard changed since the app last saw it goes out, otherwise the
     * phone takes the group's copy; it never swaps. It says something only
     * when a copy went one way or the other, or failed.
     */
    suspend fun opened() {
        if (!group.hasGroup || busy || syncOff != null || phase != Phase.HOME) return
        val before = message
        val started = syncs
        sync(opening = true)
        // The button pressed meanwhile: its sync says how it went.
        if (syncs != started + 1) return
        sendFailed = message?.error == true
        if (message?.text == R.string.nothing_new) message = before
    }

    /** Whether the app handled its opening since it came to the front; it outlives an activity made again as the screen turns. */
    var sentOnOpen = false

    /** Whether the last activity stopped only to be made again, as the screen turned. */
    var turning = false

    /** Whether sending as the app opened failed, so that Home offers a button for it. */
    var sendFailed by mutableStateOf(false)
        private set

    /**
     * The one button without the app: the tile, the notification, Share
     * and the selection menu. With the app perhaps just started for it, it
     * waits up to waitMS for a computer to connect; then it sends text, or
     * syncs by the button's rule; secret sends either as a secret. Returns
     * what it says.
     */
    suspend fun syncFromOutside(text: String?, secret: Boolean = false, waitMS: Long = 5_000): Note {
        val deadline = System.currentTimeMillis() + waitMS
        while (group.hasGroup && System.currentTimeMillis() < deadline && !withContext(Dispatchers.IO) { group.online }) delay(250)
        if (text == null) {
            sync(secret = secret)
            return message ?: Note(R.string.nothing_new)
        }
        message = try {
            Note(if (withContext(Dispatchers.IO) { group.send(text, secret) } == LiveGroup.SyncResult.SENT) R.string.sent else R.string.nothing_new)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        return message!!
    }

    /**
     * Sends the images or files another app shared, which the computers
     * fetch from this phone; with the app perhaps just started for it, it
     * waits up to waitMS for a computer to connect. Returns what it says.
     */
    suspend fun sendShared(uris: List<android.net.Uri>, waitMS: Long = 5_000): Note {
        val deadline = System.currentTimeMillis() + waitMS
        while (group.hasGroup && System.currentTimeMillis() < deadline && !withContext(Dispatchers.IO) { group.online }) delay(250)
        message = try {
            withContext(Dispatchers.IO) { group.sendShared(Files.read(app, uris)) }
            Note(R.string.files_sent)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        return message!!
    }

    /** Updates the devices and which of them are online. */
    suspend fun refresh() {
        if (showcasing) return
        update()
        leaveIfRemoved()
    }

    /**
     * Leaves the group once two refreshes in a row saw this phone removed
     * (D-141): the group's devices refuse it, so its keys are of no more use,
     * and the phone is ready to join a group again.
     */
    private suspend fun leaveIfRemoved() {
        removedSeen = if (removed) removedSeen + 1 else 0
        if (removedSeen < 2 || leavingRemoved || busy) return
        leavingRemoved = true
        try {
            Log.i(TAG, "this phone was removed from its group: it leaves the group")
            if (leave()) {
                removedSeen = 0
                message = Note(R.string.removed_self_left)
            }
        } finally {
            leavingRemoved = false
        }
    }

    /** Home shows a made-up group (showcase), and the live group is not read. */
    private var showcasing = false

    /**
     * Shows [devices] as the group, this phone the root and an admin (or, with
     * root false, an ordinary member, as a TV joins), for the
     * stores' screenshots (StoreScreenshotsTest; docs/testing.md, "The apps'
     * languages, accessibility and screenshots"): Robolectric has no
     * Keystore, so no live group. Nothing reaches the member.
     */
    internal fun showcase(devices: List<LiveGroup.Device>, root: Boolean = true) {
        showcasing = true
        isAdmin = root
        isRoot = root
        this.devices = devices
        phase = Phase.HOME
    }

    private suspend fun update() {
        val (d, admin) = withContext(Dispatchers.IO) { group.devices to group.isAdmin }
        devices = d
        isAdmin = admin
        val root = withContext(Dispatchers.IO) { group.isRoot }
        isRoot = root
        notices = withContext(Dispatchers.IO) { group.notices }
        rootChanged = group.rootChanged
        removed = withContext(Dispatchers.IO) { group.removed }
        keyLevel = withContext(Dispatchers.IO) { group.keyLevel }
        ttlMS = if (admin) withContext(Dispatchers.IO) { group.ttlMS } else null
        notifier.observe(d)
        // Push learns the devices as applied: a device gone or a new root draws a new push key.
        val tag = withContext(Dispatchers.IO) { group.groupTag }
        withContext(Dispatchers.IO) { PushSetup.group(app, tag, d, group.pushFace) }
        update06(root)
        if (shownMessage != null) {
            val now = situation()
            if (messageIn == null) messageIn = now else if (messageIn != now) message = null
        }
        WatchLink.update(app, this)
    }

    /**
     * Internet and the relay on a group of 0.6, as the Live
     * member runs them (AwayOn06), from where the member says they stand.
     * The relay is the group's, which the root sets.
     */
    private suspend fun update06(root: Boolean) {
        val a = withContext(Dispatchers.IO) { group.awayState06 }
        val awayStatus = withContext(Dispatchers.IO) { AwayOn06.awayStatus(a) { group.reaches(it) } }
        val awayError = a?.takeIf { awayStatus == AwayFromHome.Status.CONNECTING && it.error.isNotEmpty() }?.let { Exception(if (it.detail.isEmpty()) it.error else "${it.error} (${it.detail})") }
        notifier.away(awayError != null)
        if (awayError != null) Log.w(TAG, "sync over the internet: ${awayError.message}")
        away = Away(a != null && awayStatus != AwayFromHome.Status.OFF, awayStatus, awayError?.let { describe(it, R.string.away_error, log = false) })
        val (relayStatus, relayErr) = AwayOn06.relayStatus(a)
        if (relayErr != relayError) {
            relayError = relayErr
            if (relayErr != null) Log.w(TAG, "the relay: $relayErr")
        }
        blindRelay = BlindRelay(
            relayStatus,
            relayErr?.let { Note(R.string.relay_failed, if (settings.showsErrorDetails) it else null, error = true) },
            a?.relay?.endpoint?.takeIf { it.isNotEmpty() }?.let { HubState.Forwarder(it, "") },
            a?.relay?.online ?: 0,
            editable = root,
            periodOverdue = root && withContext(Dispatchers.IO) { group.periodOverdue06 },
            project = a?.relay?.project == true,
        )
    }

    /**
     * Meets the group at the blind relay at address with the key pin, as
     * cbb relay prints them, after the user read what it learns; both
     * empty leave it.
     */
    suspend fun setRelay(address: String, pin: String) {
        relayNote = try {
            val project = address == group.PROJECT && pin == group.PROJECT
            if (address.isBlank() != pin.isBlank()) throw IllegalArgumentException("both or neither")
            if (!project && pin.isNotBlank() && !HubState.validPin(pin.trim())) throw IllegalArgumentException("not a pin")
            group.setGroupRelay(address, pin)
            null
        } catch (e: CancellationException) {
            throw e
        } catch (e: IllegalArgumentException) {
            describe(e, R.string.relay_bad)
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /**
     * Opens a remote invitation for a device far away (docs/protocol.md,
     * section 12), valid for an hour: Settings shares its file, and asks
     * the user about the device that uses it.
     */
    suspend fun openInvite() {
        if (invite != null) return
        inviteNote = try {
            val inv = withContext(Dispatchers.IO) { group.invite(INVITE_SECONDS, ::ask) { r -> main.post { inviteEnded(r) } } }
            val file = withContext(Dispatchers.IO) { Invitations.write(app, inv.text) }
            invitation = inv
            invite = Invite(inv.text, inv.expires, file)
            null
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
    }

    /** Asks the user about a device that used the invitation, for up to 5 minutes. */
    private suspend fun ask(req: LiveGroup.Asking): Boolean = withContext(Dispatchers.Main) {
        val d = CompletableDeferred<Boolean>()
        answer = d
        invite = invite?.copy(request = req)
        val yes = withTimeoutOrNull(CONFIRM_MS) { d.await() } ?: false
        invite = invite?.copy(request = null)
        yes
    }

    /** The user's answer about the device that used the invitation. */
    fun answer(yes: Boolean) {
        answer?.complete(yes)
        answer = null
    }

    /** Cancels the open invitation. */
    fun cancelInvite() {
        invitation?.cancel?.invoke()
    }

    private fun inviteEnded(r: Result<String>) {
        invite?.file?.let(Invitations::delete)
        invite = null
        invitation = null
        answer?.complete(false)
        answer = null
        inviteNote = r.fold({ Note(R.string.invite_admitted) }, { e -> describe(e as? Exception ?: Exception(e)) })
    }

    /** Turns sync over the internet on or off; the hub's answer comes on the next connection on the local network. */
    suspend fun setAway(on: Boolean) {
        awayNote = try {
            withContext(Dispatchers.IO) { group.setAwayFromHome(on) }
            null
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** Removes a device from the group. */
    suspend fun remove(id: String) {
        message = try {
            group.remove(id)
            Note(R.string.removed)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /**
     * Takes this phone out of its group (D-83) and goes back to the Start
     * screen, with a new key of its own for the next group. True when it
     * left.
     */
    /** The other devices that the main device's leave removes first, as the engine named them when it refused a leave without removingAll; LeaveButton asks about them. */
    var leaveRemoves by mutableStateOf(emptyList<String>())

    /** True while the phone leaves: Root shows "Leaving the group…" over everything instead of the old screen. */
    var leavingNow by mutableStateOf(false)
        private set

    suspend fun leave(removingAll: Boolean = false): Boolean {
        leavingNow = true
        try {
            return leaveHere(removingAll)
        } finally {
            leavingNow = false
        }
    }

    private suspend fun leaveHere(removingAll: Boolean): Boolean {
        busy = true
        leaveRemoves = emptyList()
        // Push off in this group while the phone still reaches its members.
        withContext(Dispatchers.IO) { PushSetup.leaving(app) }
        val missed: List<String>
        try {
            missed = group.leave(removingAll)
        } catch (e: CancellationException) {
            throw e
        } catch (e: LiveGroup.RootLeaves) {
            leaveRemoves = e.others
            message = Note(R.string.error_root_leaves, error = true, args = listOf(e.others.joinToString(", ")))
            withContext(Dispatchers.IO) { PushSetup.stayed(app) }
            return false
        } catch (e: Exception) {
            message = describe(e)
            withContext(Dispatchers.IO) { PushSetup.stayed(app) }
            return false
        } finally {
            busy = false
        }
        SyncService.stop(app)
        notifier.forget()
        withContext(Dispatchers.IO) { PushSetup.left(app) }
        try {
            withContext(Dispatchers.IO) { group.prepare() }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            Log.e(TAG, "no new key after leaving", e)
        }
        phase = Phase.START
        message = when {
            !removingAll -> null
            missed.isEmpty() -> Note(R.string.left_removing_all)
            else -> Note(R.string.left_removing_missed, args = listOf(missed.joinToString(", ")))
        }
        update()
        WatchLink.update(app, this)
        return true
    }

    /** Gives a device another name. */
    suspend fun rename(id: String, name: String) = waitingOn(id) {
        message = try {
            group.rename(id, name)
            Note(R.string.renamed)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Engine.Failure) {
            if (e.code == LiveGroup.INVALID_NAME) Note(R.string.rename_invalid, error = true) else describe(e)
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** Runs a quick action on a computer; true when it did, else the reason shows under the message. */
    suspend fun runAction(id: String, name: String): Boolean = command(R.string.action_done, R.string.error_action_refused) { group.runAction(id, name) }

    /** Turns every quick action off on a computer. */
    suspend fun actionsOff(id: String): Boolean = command(R.string.actions_off_done, R.string.error_action_refused) { group.actionsOff(id) }

    private suspend fun command(done: Int, refused: Int, run: suspend () -> Unit): Boolean {
        var ok = false
        message = try {
            run()
            ok = true
            Note(done)
        } catch (e: CancellationException) {
            throw e
        } catch (e: LiveGroup.CommandRefused) {
            Log.e(TAG, app.getString(refused), e)
            refusal(e)
        } catch (e: LiveGroup.NotConnected) {
            describe(e, R.string.error_no_answer)
        } catch (e: Exception) {
            describe(e)
        }
        update()
        return ok
    }

    /** Puts text where a computer's focus is; true when it did, else the reason shows under the message. */
    suspend fun paste(id: String, text: String, method: String, enter: Boolean, secret: Boolean): Boolean {
        var done = false
        message = try {
            group.paste(id, text, method, enter, secret)
            done = true
            Note(R.string.pasted)
        } catch (e: CancellationException) {
            throw e
        } catch (e: LiveGroup.CommandRefused) {
            Log.e(TAG, app.getString(R.string.error_paste_refused), e)
            refusal(e)
        } catch (e: LiveGroup.NotConnected) {
            describe(e, R.string.error_no_answer)
        } catch (e: Exception) {
            describe(e)
        }
        return done
    }

    /** Pastes an image or files the user picked where a computer's focus is; true when it did, else the reason shows. */
    suspend fun pasteShared(id: String, uris: List<Uri>, enter: Boolean): Boolean {
        var done = false
        message = try {
            val shared = withContext(Dispatchers.IO) { Files.read(app, uris) }
            group.pasteShared(id, shared, enter)
            done = true
            Note(R.string.pasted)
        } catch (e: CancellationException) {
            throw e
        } catch (e: LiveGroup.CommandRefused) {
            Log.e(TAG, app.getString(R.string.error_paste_refused), e)
            refusal(e)
        } catch (e: LiveGroup.NotConnected) {
            describe(e, R.string.error_no_answer)
        } catch (e: Exception) {
            describe(e)
        }
        return done
    }

    /** Hides a notice that may be hidden. */
    suspend fun dismiss(notice: Notice) {
        try {
            withContext(Dispatchers.IO) { group.dismissNotice(notice.id) }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            message = describe(e)
        }
        update()
    }

    /** The person saw that the group's root changed. */
    fun rootChangeSeen() {
        group.rootChangeSeen()
        rootChanged = null
    }

    /**
     * Starts a change of root with the recovery key (a YubiKey's after its
     * PIN): the "who stays" list, every device staying; null after a
     * failure, which [message] says.
     */
    suspend fun changePreview(recovery: LiveGroup.RecoveryInput): ProcessState.Preview? = try {
        if (recovery is LiveGroup.RecoveryInput.Card) cardPrompt = R.string.yubikey_hold
        group.changePreview(recovery).also { if (recovery is LiveGroup.RecoveryInput.Card) message = Note(R.string.yubikey_opened) }
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        message = describe(e)
        null
    } finally {
        cardPrompt = null
    }

    /** The "who stays" list again with leaveOut unticked; null after a failure, which [message] says. */
    suspend fun changePreview(leaveOut: List<String>): ProcessState.Preview? = try {
        group.changePreview(leaveOut)
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        message = describe(e)
        null
    }

    /** The person left the change of root. */
    fun cancelChangeRoot() = group.cancelChangeRoot()

    /** Makes this phone the group's root as the last preview showed it, after the fingerprint or the screen lock; whether it did. */
    suspend fun changeRoot(): Boolean {
        var done = false
        message = try {
            group.changeRoot()
            done = true
            Note(R.string.root_changed_here)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
        return done
    }

    /** Unfreezes an admin that another admin froze. */
    suspend fun unfreeze(id: String) = waitingOn(id) {
        message = try {
            group.unfreeze(id)
            Note(R.string.unfrozen)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** Freezes a stolen admin: nothing it signs counts until an admin unfreezes it. */
    suspend fun freeze(id: String) = waitingOn(id) {
        message = try {
            group.freeze(id)
            Note(R.string.frozen_done)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /**
     * Makes a computer a hub with a hub command (D-134): through the project's
     * forwarder, or at addrs, the hub's addresses from the internet, on port.
     */
    suspend fun makeHub(id: String, addrs: List<String> = emptyList(), port: Int = 0) = waitingOn(id) {
        message = try {
            group.makeHub(id, addrs, port)
            Note(R.string.made_hub)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** Stops a computer being a hub with the hub command off. */
    suspend fun stopHub(id: String) = waitingOn(id) {
        message = try {
            group.stopHub(id)
            Note(R.string.stopped_hub)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** The mutes asked for and not yet answered, by device: the tile shows the new state at once and goes back only when it is refused. */
    /** The devices asked to change (hub, admin, freeze, name) that have not answered yet: their card says "Waiting for … to confirm" and sends nothing again meanwhile (docs/apps.md, "Waiting for a device"). */
    val waiting = mutableStateMapOf<String, Boolean>()

    private suspend fun waitingOn(id: String, change: suspend () -> Unit) {
        if (waiting.containsKey(id)) return
        waiting[id] = true
        try {
            change()
        } finally {
            waiting.remove(id)
        }
    }

    val pendingMute = mutableStateMapOf<String, Boolean>()

    /** Whether a device's tile shows it muted: the answer still awaited, else its mute; for this phone, its sync turned off. */
    fun shownMuted(d: LiveGroup.Device): Boolean =
        pendingMute[d.id] ?: if (d.isSelf) d.syncOff != null else d.muted != null

    /** Whether this phone may mute the device from its tile: its own sync always, another device only as an admin. */
    fun mayMute(d: LiveGroup.Device): Boolean = d.isSelf || isAdmin

    /** The button in a tile's corner: this phone's sync off or on, or another device muted for the group or unmuted. */
    suspend fun muteFromTile(d: LiveGroup.Device, on: Boolean, forMS: Long = 0) {
        pendingMute[d.id] = on
        try {
            if (d.isSelf) turnSync(!on, forMS) else setMuted(d.id, on, forMS)
        } finally {
            pendingMute.remove(d.id)
        }
    }

    /** Until when this phone's sync is off; null while it syncs. */
    val syncOff: LiveGroup.Hold? get() = devices.firstOrNull { it.isSelf }?.syncOff

    /**
     * The house: turns this phone's sync on, or off for forMS
     * milliseconds, 0 for until the user turns it on again.
     */
    suspend fun turnSync(on: Boolean, forMS: Long = 0) {
        message = try {
            withContext(Dispatchers.IO) { group.setSync(on, forMS) }
            Note(if (on) R.string.sync_turned_on else R.string.sync_turned_off)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** Mutes a device for the whole group for forMS milliseconds, 0 for until it is unmuted, or unmutes it. */
    suspend fun setMuted(id: String, on: Boolean, forMS: Long = 0) {
        message = try {
            group.setMuted(id, on, forMS)
            Note(if (on) R.string.mute_done else R.string.unmute_done)
        } catch (e: CancellationException) {
            throw e
        } catch (e: LiveGroup.CommandRefused) {
            Log.e(TAG, app.getString(R.string.error_command_refused), e)
            refusal(e)
        } catch (e: LiveGroup.NotConnected) {
            describe(e, R.string.error_no_answer)
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** An admin turns another device's sync on or off with a command; this phone's own is the house. The reason a device refused, if it does, shows under the message. */
    suspend fun setSync(id: String, on: Boolean) {
        if (devices.firstOrNull { it.id == id }?.isSelf == true) return turnSync(on)
        message = try {
            group.setMode(id, if (on) "shared" else "own")
            Note(if (on) R.string.sync_turned_on else R.string.sync_turned_off)
        } catch (e: CancellationException) {
            throw e
        } catch (e: LiveGroup.CommandRefused) {
            Log.e(TAG, app.getString(R.string.error_command_refused), e)
            refusal(e)
        } catch (e: LiveGroup.NotConnected) {
            describe(e, R.string.error_no_answer)
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /**
     * Makes the connected Wear OS watch an admin with a key of its own, for
     * the emergency actions (docs/protocol.md, section 10, "Watches"): the
     * watch makes the key, and the root signs after the user confirms.
     */
    suspend fun addWatch() {
        watchNote = try {
            val request = WatchLink.keyRequest(app)
            WatchLink.admit(app, group.addWatch(request))
            Note(R.string.watch_made_admin)
        } catch (e: CancellationException) {
            throw e
        } catch (e: WatchLink.NotReachable) {
            Note(R.string.watch_not_reachable, error = true)
        } catch (e: WatchLink.NotProtected) {
            Note(R.string.watch_not_protected, error = true)
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /**
     * Waits for a YubiKey plugged in or held to the phone, before its PIN is
     * asked: true when it is on USB, false over NFC, null after a failure,
     * which failed gets.
     */
    suspend fun findKey(failed: (Note) -> Unit): Boolean? = try {
        cardPrompt = R.string.yubikey_insert_or_hold
        group.findCard()
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        failed(describe(e))
        null
    } finally {
        cardPrompt = null
    }

    /**
     * Seals the new group's recovery key onto the YubiKey found, after its
     * PIN, into its first empty retired slot: on USB it says the key is
     * being written (sealing needs no touch), over NFC to hold it to the
     * phone again. It returns what to tell the person, and whether the key
     * is on the card.
     */
    suspend fun sealOnCard(pin: String, usb: Boolean): Pair<Note, Boolean> = try {
        cardPrompt = if (usb) R.string.yubikey_writing else R.string.yubikey_hold
        group.sealOnCard(pin) { cardPrompt = R.string.yubikey_writing }
        Log.i(TAG, "yubikey: the recovery key is sealed")
        Note(R.string.yubikey_sealed) to true
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        describe(e) to false
    } finally {
        cardPrompt = null
    }

    /** Sets which keys may be the group's admins and hubs. */
    suspend fun setKeyLevel(level: String) {
        keyLevelNote = try {
            group.setKeyLevel(level)
            Note(R.string.key_level_saved)
        } catch (e: CancellationException) {
            throw e
        } catch (e: LiveGroup.BelowKeyLevel) {
            Note(R.string.key_level_own_key)
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** Sets how long a copy (ttlMS) or a secret (secretTtlMS) lives, the other left as it is. */
    suspend fun setTtl(ttlMS: Long?, secretTtlMS: Long?) {
        ttlNote = try {
            group.setTtl(ttlMS, secretTtlMS)
            Note(R.string.ttl_saved)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** Makes a device an admin; never one whose key is in a file (D-151). */
    suspend fun makeAdmin(id: String) = waitingOn(id) {
        message = try {
            group.makeAdmin(id)
            Note(R.string.made_admin)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** A tile below this phone's: a device, or a collection with its devices as the group lists them. */
    sealed interface Arranged {
        val key: String
        val ref: Arrangement.Ref

        data class Device(val device: LiveGroup.Device) : Arranged {
            override val key get() = "d:" + device.id
            override val ref get() = Arrangement.Ref.Device(device.id)
        }

        data class Collection(val collection: Arrangement.Item.Collection, val devices: List<LiveGroup.Device>) : Arranged {
            override val key get() = "c:" + collection.id
            override val ref get() = Arrangement.Ref.Collection(collection.id)
        }
    }

    /** The collection with the ID, as Home shows it. */
    fun collection(id: String): Arranged.Collection? =
        arranged.firstNotNullOfOrNull { (it as? Arranged.Collection)?.takeIf { c -> c.collection.id == id } }

    /** The collections that a device can go into: every one but its own. */
    fun collections(apartFrom: String): List<Arrangement.Item.Collection> =
        arranged.mapNotNull { (it as? Arranged.Collection)?.collection?.takeIf { c -> apartFrom !in c.devices } }

    /** The collection a device is in, if any. */
    fun collectionHolding(device: String): Arrangement.Item.Collection? =
        arranged.firstNotNullOfOrNull { (it as? Arranged.Collection)?.collection?.takeIf { c -> device in c.devices } }

    /** Draws the member's tiles for the devices the group lists: the group's order, this phone first, while no member answers. */
    private fun loadTiles() {
        val v = if (group.hasGroup) runCatching { group.view() }.getOrNull() else null
        if (v == null) {
            arranged = devices.sortedByDescending { it.isSelf }.map { Arranged.Device(it) }
            customOrder = false
            return
        }
        show(v)
    }

    /** Shows the member's view: its tiles, each device as the group lists it. */
    private fun show(v: Arrangement.View) {
        val byId = devices.associateBy { it.id }
        arranged = v.tiles.mapNotNull { item ->
            when (item) {
                is Arrangement.Item.Device -> byId[item.id]?.let { Arranged.Device(it) }
                is Arrangement.Item.Collection -> Arranged.Collection(item, item.devices.mapNotNull { byId[it] })
            }
        }
        customOrder = v.custom
    }

    /** Makes a change to the tiles, which the member keeps; one that does not fit leaves them as they were and says so. */
    fun arrange(op: Arrangement.Op): Boolean {
        val v = try {
            group.view(op) ?: return false
        } catch (e: Exception) {
            message = describe(e, R.string.error_arrangement)
            return false
        }
        show(v)
        return true
    }

    /** Makes a collection of the devices and returns its ID; null when it does not fit (a name too long, too many collections). */
    fun newCollection(name: String, devices: List<String>): String? {
        val before = collectionIds()
        if (!arrange(Arrangement.Op.New(name, devices))) return null
        return collectionIds().firstOrNull { it !in before }
    }

    private fun collectionIds(): List<String> = arranged.mapNotNull { (it as? Arranged.Collection)?.collection?.id }


    /** The message for an error, with the error itself below it when details are on. The error is logged either way. */
    /**
     * What to do about a command a device refused, by the catalogue's word
     * (docs/reference/errors.md, "Refused commands"), with the device by
     * name; the device's own text goes to the log, and under the message
     * only with the error details on.
     */
    fun refusal(e: LiveGroup.CommandRefused): Note {
        val name = devices.firstOrNull { it.id == e.device }?.name ?: app.getString(R.string.refused_device)
        val text = when (e.why) {
            "paste_off" -> R.string.refused_paste_off
            "enter_off" -> R.string.refused_enter_off
            "console_off" -> R.string.refused_console_off
            "app_closed" -> R.string.refused_app_closed
            "no_target" -> R.string.refused_no_target
            "locked" -> R.string.refused_locked
            "busy" -> R.string.refused_busy
            "too_many" -> R.string.refused_too_many
            "secrets_stopped" -> R.string.refused_secrets_stopped
            "copy_missing" -> R.string.refused_copy_missing
            "action_off" -> R.string.refused_action_off
            "action_missing" -> R.string.refused_action_missing
            "action_not_for_you" -> R.string.refused_action_not_for_you
            "action_key_in_file" -> R.string.refused_action_key_in_file
            "hub_off" -> R.string.refused_hub_off
            "not_a_hub" -> R.string.refused_not_a_hub
            "no_command" -> R.string.refused_no_command
            else -> R.string.refused_other
        }
        return Note(text, if (settings.showsErrorDetails) e.message else null, error = true, args = listOf(name))
    }

    fun describe(e: Exception, @StringRes text: Int = summary(e), log: Boolean = true): Note {
        if (log) Log.e(TAG, app.getString(text), e)
        return Note(text, if (settings.showsErrorDetails) e.toString() + (e.cause?.let { "\n" + it } ?: "") else null, error = true)
    }

    companion object {
        private const val TAG = "cbb"

        /** How long an invitation from the phone is valid: an hour, as cbb invite's default. */
        const val INVITE_SECONDS = 3600

        /** How long the user may take to confirm a device that used an invitation (docs/protocol.md, section 12). */
        const val CONFIRM_MS = 5 * 60_000L

        /** How the QR code of a pairing window of 0.6 starts (docs/protocol.md, section 7, "The window's QR code"). */
        const val WINDOW_QR = "cbb://pair?"


        @StringRes
        fun summary(e: Exception): Int = when (e) {
            is LiveGroup.Failure -> when (e.kind) {
                LiveGroup.Failure.Kind.NOT_CONFIRMED -> R.string.error_not_confirmed
                LiveGroup.Failure.Kind.NO_NETWORK -> R.string.error_no_network
                LiveGroup.Failure.Kind.TIMED_OUT -> R.string.error_timed_out
                LiveGroup.Failure.Kind.TOO_MANY_WRONG_CODES -> R.string.error_too_many_codes
                LiveGroup.Failure.Kind.NOT_ADMIN -> R.string.error_not_admin
                LiveGroup.Failure.Kind.NO_COMPUTERS -> R.string.no_computers
                LiveGroup.Failure.Kind.UNREACHABLE -> R.string.error_unreachable
                LiveGroup.Failure.Kind.NO_SCREEN -> R.string.error_no_screen
                LiveGroup.Failure.Kind.NO_WINDOW -> R.string.error_no_window
                LiveGroup.Failure.Kind.TWO_WINDOWS -> R.string.error_two_windows
                LiveGroup.Failure.Kind.NO_GROUP -> R.string.error_nothing_to_leave
                LiveGroup.Failure.Kind.HUB_UNREACHABLE -> R.string.error_hub_unreachable
                LiveGroup.Failure.Kind.ONLY_ROOT -> R.string.error_not_admin
            }
            is RecoveryCard.Failure -> when (e.kind) {
                RecoveryCard.Kind.WRONG_PIN -> R.string.error_yubikey_wrong_pin
                RecoveryCard.Kind.BLOCKED -> R.string.error_yubikey_blocked
                RecoveryCard.Kind.OLD_FIRMWARE -> R.string.error_yubikey_old
                RecoveryCard.Kind.NO_KEY -> R.string.error_yubikey_no_key
                RecoveryCard.Kind.HOLDS_ONE -> R.string.error_yubikey_holds_one
                RecoveryCard.Kind.NO_FREE_SLOT -> R.string.error_yubikey_no_free_slot
                RecoveryCard.Kind.TWO_SLOTS -> R.string.error_yubikey_two_slots
                RecoveryCard.Kind.MANAGEMENT_KEY -> R.string.error_yubikey_management_key
                RecoveryCard.Kind.CARD -> R.string.error_yubikey
            }
            is YubiKeyNfc.Unavailable -> if (e.off) R.string.error_nfc_off else R.string.error_no_nfc
            is YubiKeys.Unavailable -> R.string.error_no_nfc
            is YubiKeys.NoCard -> R.string.error_yubikey_none
            is YubiKeyUsb.Denied -> R.string.error_yubikey_usb_denied
            is Clipboard.Unreadable -> R.string.error_clipboard_unreadable
            is Content.TooLarge -> R.string.error_image_too_large
            is Content.Unread -> R.string.error_copy_unread
            is LiveGroup.Muted -> R.string.error_muted
            is LiveGroup.Unavailable, is LiveGroup.NotConnected -> R.string.error_image_unavailable
            is Engine.Failure -> when {
                // The core tells this one in words only.
                e.error.message.contains("the device is not connected") -> R.string.error_device_not_connected
                e.code == "join/not_invite" -> R.string.invitation_not_one
                e.code.startsWith("rights/") -> R.string.error_not_admin
                e.code == "group/refused" -> R.string.error_group_refused
                // The engine cannot do it on this phone (engine/unavailable):
                // said as such, never as a network fault.
                e.error.kind == cbb.api.v1.Error.Kind.UNAVAILABLE -> R.string.error_unavailable_here
                e.error.kind == cbb.api.v1.Error.Kind.REFUSED -> R.string.error_refused
                else -> R.string.error_generic
            }
            is LiveGroup.FileKey -> R.string.error_file_key
            is LiveGroup.BelowKeyLevel -> R.string.key_level_own_key
            is LiveGroup.Rootless -> R.string.error_rootless
            is LiveGroup.Before06 -> R.string.before06_body
            is Keys.NoScreenLock -> R.string.error_no_screen_lock
            is Keys.NoBiometric -> R.string.error_no_biometric
            is Keys.OldKey -> R.string.error_old_key
            is Authenticator.Cancelled -> R.string.error_not_authenticated
            is java.io.IOException -> R.string.error_unreachable
            else -> R.string.error_generic
        }
    }

    /**
     * Something broke: in debug mode the message shows it whole; in
     * release mode the core's report is offered (asked, sent by itself
     * when the user allowed always, or not made again).
     */
    private fun broke(kind: String, name: String, details: String) {
        Log.e(TAG, "$kind: $details")
        Thread({
            val offer = runCatching {
                bugs.file(
                    BugReports.Input(
                        kind = kind, name = name,
                        message = "Something in CBB broke, and it started again.",
                        details = details,
                        model = Build.MODEL.orEmpty(), arch = Build.SUPPORTED_ABIS.firstOrNull().orEmpty(),
                        names = group.devices.map { it.name },
                    ),
                )
            }.onFailure { Log.w(TAG, "building a bug report", it) }.getOrNull()
            Handler(Looper.getMainLooper()).post {
                if (settings.showsErrorDetails) {
                    message = Note(R.string.bug_broke_restarted, details, error = true)
                    return@post
                }
                when (offer?.action) {
                    "ask" -> bug = offer
                    // Allowed always: the engine queued it.
                    "send" -> Thread({ runCatching { bugs.send() }.onFailure { Log.w(TAG, "sending the bug report", it) } }, "bugs").start()
                    else -> message = Note(R.string.bug_broke_restarted, error = true)
                }
            }
        }, "bugs").start()
    }

    /** The user allowed the report on screen, and maybe always; it goes in the background. */
    fun allowBug(always: Boolean) {
        bug ?: return
        bug = null
        Thread({
            runCatching {
                bugs.answer(allow = true, always = always)
                bugs.send()
            }.onFailure { Log.w(TAG, "sending the bug report", it) }
        }, "bugs").start()
    }

    /** The user cancelled the report: nothing goes. */
    fun cancelBug() {
        bug ?: return
        bug = null
        Thread({ runCatching { bugs.answer(allow = false) }.onFailure { Log.w(TAG, "declining the bug report", it) } }, "bugs").start()
    }

    /** Posts a report's body; the server's answer, or an exception when it did not go. */
    private fun postBug(url: String, body: ByteArray): String {
        val c = java.net.URL(url).openConnection() as java.net.HttpURLConnection
        c.connectTimeout = 20_000
        c.readTimeout = 20_000
        c.requestMethod = "POST"
        c.doOutput = true
        c.setRequestProperty("Content-Type", "application/json")
        try {
            c.outputStream.use { it.write(body) }
            if (c.responseCode != 200) error("$url: ${c.responseCode}")
            return c.inputStream.use { it.readBytes().take(4096).toByteArray().decodeToString() }
        } finally {
            c.disconnect()
        }
    }
}
