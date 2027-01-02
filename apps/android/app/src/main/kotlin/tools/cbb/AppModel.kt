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
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.getOrNull
import cbb.api.v1.CreateScreen
import cbb.api.v1.Error
import cbb.api.v1.JoiningScreen
import cbb.api.v1.LeaveScreen
import cbb.api.v1.MoveScreen
import cbb.api.v1.ProcessAnswer
import cbb.api.v1.Screen
import cbb.api.v1.ScreenOpen
import cbb.api.v1.ScreenPress
import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import okio.ByteString.Companion.decodeHex
import tools.cbb.kit.Arrangement
import tools.cbb.kit.BugReports
import tools.cbb.kit.Content
import tools.cbb.kit.Engine
import tools.cbb.kit.OpenedFiles
import tools.cbb.kit.Outbox
import tools.cbb.kit.RecoveryCard
import tools.cbb.kit.Screens.AD
import tools.cbb.kit.Screens.CR
import tools.cbb.kit.Screens.FL
import tools.cbb.kit.Screens.HM
import tools.cbb.kit.Screens.IN
import tools.cbb.kit.Screens.JI
import tools.cbb.kit.Screens.JN
import tools.cbb.kit.Screens.LV
import tools.cbb.kit.Screens.MV
import tools.cbb.kit.Screens.PS

/**
 * What the app shows and does; the screens only read it and call it. Its
 * state is Compose state, changed on the main thread.
 */
class AppModel(private val app: Context) {
    enum class Phase { START, HOME }

    /** One line about the last action, in plain words, and the error underneath when details are on. */
    data class Note(@StringRes val text: Int, val detail: String? = null, val error: Boolean = false, val args: List<String> = emptyList()) {
        internal constructor(words: Words, detail: String? = null, error: Boolean = false) : this(words.text, detail, error, words.args)
    }

    val settings = Settings(app)

    /** On a TV: it joins a phone's group, as an ordinary member, and takes the D-pad (Tv). */
    val isTv = Tv.isTv(app)
    val notifier = Notifier(app).also { n ->
        // From the thread that saw the event: the watch hears of it on the main thread.
        n.onEvent = { Handler(Looper.getMainLooper()).post { WatchLink.update(app, this) } }
    }
    val group = LiveGroup(app).also { g ->
        g.onCopy = { text, kind, ttlMS -> Clipboard.write(app, text, kind, ttlMS) }
        g.onImage = { file, alt -> Clipboard.writeImage(app, file, alt) }
        g.onReceived = { Handler(Looper.getMainLooper()).post { received = g.lastReceived } }
        // Each revision of the app's state reaches the screens, and in the background the
        // notifications too; nothing asks on a timer (docs/api.md, "The app's state").
        g.onState = { Handler(Looper.getMainLooper()).post { scope.launch { pull() } } }
        g.onFiles = { notifier.filesArrived(it) }
        // With the app in the background too.
        g.onOver = { Handler(Looper.getMainLooper()).post { groupOver() } }
        // A group that was over while the app was not here.
        if (g.over != null) notifier.forget()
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

    var phase by mutableStateOf(if (group.hasGroup) Phase.HOME else Phase.START)
        private set
    private var listed by mutableStateOf(group.devices)
    private val scope: CoroutineScope get() = group.scope

    /** What the person said once, which the screens of the shared logic open with. */
    private val kept = app.getSharedPreferences("screens", Context.MODE_PRIVATE)

    /** The screens of the shared logic (docs/screens.md). */
    internal val screens: ScreenStore by lazy {
        ScreenStore(group.logic, scope, group::confirming).also {
            it.changed = ::changed
            it.refused = { screen, why -> if (screen == CR.name) createEnded(why) }
            it.broke = ::screensBroke
        }
    }

    /** The files that came and those that go (docs/scenario.md, FL and SF). */
    internal val files by lazy {
        FileDesk(screens, scope, Outbox(File(app.noBackupFilesDir, "outbox")), File(app.cacheDir, "opened"), { message = describe(it, R.string.files_not_opened) }) { notifier.filesWait(it) }
    }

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
            if (listed != v) listed = v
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

    /** How things stood at the first update after the message came, which already shows what its action changed: once they stand otherwise, update takes it off the screen. */
    private var messageIn: String? = null

    /** What a message may depend on: sync over the internet here. */
    private fun situation(): String = "${away?.on}|${away?.status}"

    var busy by mutableStateOf(false)
        private set

    var isAdmin by mutableStateOf(group.isAdmin)
        private set

    /** Whether this phone holds the group's root, which ends conflicts. */
    var isRoot by mutableStateOf(false)
        private set

    /**
     * Why the last group is over for this phone ([LiveGroup.over]): Start says
     * it, also after a restart, until the phone is in a group.
     */
    var over by mutableStateOf(group.over)
        internal set

    /** The devices with an action that waits for them, by their IDs: their card says so (docs/apps.md, "Waiting for a device"). */
    var waiting by mutableStateOf<Set<String>>(emptySet())
        private set

    /** The server of the group, as a person names it; null without a group. */
    var serverTitle by mutableStateOf<String?>(null)
        private set

    var theme by mutableStateOf(settings.theme)
        private set
    var appearance by mutableStateOf(settings.appearance)
        private set

    /** Sync over the internet as Settings shows it: null without a group. */
    data class Away(val on: Boolean, val status: ServerLink.Status, val error: Note? = null)

    var away by mutableStateOf<Away?>(null)
        private set

    /** What turning it on or off said, when it failed. */
    var awayNote by mutableStateOf<Note?>(null)
        private set

    /** The group's key level, on the root phone; null elsewhere. */
    var keyLevel by mutableStateOf<String?>(null)
        private set

    /** Whether the devices of admins come in without a question here; null where this phone is not the main device. */
    internal var adminsAlone by mutableStateOf<AdminsAlone?>(null)
        private set

    /** What the last change to it said. */
    internal var adminsAloneNote by mutableStateOf<Note?>(null)
        private set

    /** What the last change to the key level said. */
    var keyLevelNote by mutableStateOf<Note?>(null)
        private set

    /** How long a copy and a secret live, in milliseconds, on the main phone; null elsewhere. */
    var ttlMS by mutableStateOf<Pair<Long, Long>?>(null)
        private set

    /** What the last change to the lifetimes said. */
    var ttlNote by mutableStateOf<Note?>(null)
        private set

    /** The update of an APK installed from a release (ApkUpdate), and its state for Settings. */
    val apkUpdate = ApkUpdate(app)
    var apkState by mutableStateOf(apkUpdate.state)
        private set

    init {
        apkUpdate.onChange = { apkState = apkUpdate.state }
    }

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

    // A device that joins (docs/scenario.md, AD, IN, JN and JI)

    /** A screen of a device that joins, as the app opens it: with the code of a link, or about the new device that a notice names. */
    internal data class Joins(val screen: String, val code: String? = null, val request: String = "")

    /** The one that is open. Start and Home show it over themselves. */
    internal var joins by mutableStateOf<Joins?>(null)
        private set

    /** The one that a link opens; Start shows its notice first. */
    internal var linked by mutableStateOf<Joins?>(null)

    /** A cbb:// link that the system handed over; it opens once the person entered the app. */
    var link by mutableStateOf<String?>(null)

    /** The entry to the app; a TV has nobody to ask, and the TV apps of others ask nothing either. */
    internal val entry = Entry(scope, asks = { !Tv.isTv(app) && !Keys.asksNobody(app) }) { group.enter() }

    /** What SV opens with; null while it is not open. A link opens it, or what WH advises. */
    internal data class ServerOpens(val link: String = "")

    internal var server by mutableStateOf<ServerOpens?>(null)

    /** The group was just made here: "+" is highlighted until its first press or until the app closes, and never again (CR6). */
    var highlightAdd by mutableStateOf(false)
        private set

    /** Opens such a screen. A phone without a group that adds a device makes the group first. */
    internal fun join(it: Joins) {
        val open = joins
        joins = it
        if (it.screen == AD.name || it.screen == IN.name) highlightAdd = false
        scope.launch {
            // A link, while the screen is open.
            if (open?.screen == it.screen && screens[it.screen] != null) giveCode(it) else if (!openJoining(it)) joins = null
        }
    }

    /** False when the group was not made. */
    private suspend fun openJoining(it: Joins): Boolean {
        message = null
        if (it.screen == AD.name && !group.hasGroup && !showcasing) {
            try {
                makeGroup()
            } catch (e: CancellationException) {
                return false
            } catch (e: Exception) {
                message = describe(e)
                return false
            }
        }
        val camera = if (hasCamera(app)) ScreenOpen.Camera.FIRST else ScreenOpen.Camera.CAMERA_UNSPECIFIED
        screens.open(ScreenOpen(screen = it.screen, request = it.request, camera = camera))
        giveCode(it)
        return true
    }

    /** Hands the code of a link to the open screen. */
    private suspend fun giveCode(it: Joins) {
        if (it.code != null) screens.press(codeButton(it.screen), it.screen, ScreenPress(code = it.code))
    }

    private var joiningEnds = false

    /** The device is in the group: this phone, or one that it let in. */
    private suspend fun joiningDone(screen: Screen) {
        val name = screen.joining?.name.orEmpty()
        val here = screen.name == JN.name || screen.name == JI.name
        val failed = if (here) joinedHere() else null
        update()
        joins = null
        screens.close(screen.name)
        if (here) phase = Phase.HOME
        message = failed ?: when {
            screen.name == JN.name -> null
            screen.name == JI.name -> Note(R.string.invitation_joined)
            screen.name == AD.name && name.isNotEmpty() -> Note(R.string.event_added, args = listOf(name))
            else -> Note(R.string.invite_admitted)
        }
    }

    /** This phone made or joined a group; why its sync mode could not be kept, or null. */
    private suspend fun joinedHere(): Note? = try {
        withContext(Dispatchers.IO) { group.joinedHere() }
        null
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        describe(e)
    }

    /** The person left the screen. A phone that made its group for a new device goes Home now. */
    internal fun leaveJoining() {
        val it = joins ?: return
        joins = null
        scope.launch {
            screens.close(it.screen)
            if (group.hasGroup && phase == Phase.START && over == null) phase = Phase.HOME
        }
    }

    /** A cbb:// link that the system opened in the app (docs/scenario.md, ST7 and SV6). */
    fun open(link: String) {
        val text = link.trim()
        if (isServerLink(text)) {
            if (group.hasGroup) server = ServerOpens(text) else message = Note(R.string.link_server_open, error = true)
            return
        }
        val screen = JoiningLink.screen(text)
        if (screen == null) {
            Log.w(TAG, "a link this app does not open: ${text.substringBefore('?').substringBefore('#')}")
            return
        }
        if (screen == AD.name) {
            if (group.hasGroup && !group.isAdmin) {
                message = Note(R.string.join_on_main, error = true)
                return
            }
        } else if (phase != Phase.START) {
            message = Note(R.string.invitation_has_group, error = true)
            return
        }
        linked = Joins(screen, code = text)
    }

    // Making a group (docs/scenario.md, CR)

    /** The screen CR is open: Start, or the screen that adds a device, shows it. */
    var creates by mutableStateOf(false)
        private set

    /** The recovery key of the group being made, shown once until the person says it is kept. */
    internal var newSheet by mutableStateOf<RecoverySheet?>(null)
        private set

    /** What waits until CR is over, with the group made or not. */
    private var made: CompletableDeferred<Unit>? = null

    /** The key goes to a YubiKey: its sheet stays to be printed too. */
    private var seals = false

    /**
     * Start's Create a group: makes the group and shows its recovery sheet; the
     * phone goes Home once the sheet is kept, and Add a device is a button there
     * (docs/apps.md, Start).
     */
    fun createGroup() {
        if (group.hasGroup || creates || busy) return
        message = null
        scope.launch {
            try {
                makeGroup()
                phase = Phase.HOME
                highlightAdd = true
            } catch (e: CancellationException) {
                // The person left it.
            } catch (e: Exception) {
                message = describe(e)
            }
        }
    }

    /** Opens CR, and returns once the phone is in the group that it made and the person is done with the recovery key. */
    private suspend fun makeGroup() {
        val done = CompletableDeferred<Unit>()
        made = done
        creates = true
        screens.open(CR.name)
        done.await()
        update()
    }

    private fun changedCreate(screen: Screen) {
        val create = screen.create ?: return
        create.key?.let { newSheet = RecoverySheet(it) }
        when (create.step) {
            CreateScreen.Step.DONE -> if (made != null) {
                val stays = seals
                scope.launch {
                    joinedHere()?.let { message = it }
                    if (!stays) createEnded(null)
                }
            }
            CreateScreen.Step.OVER -> createEnded(Engine.Failure(screen.problem ?: Error(message = "the group was not made")))
            else -> {}
        }
    }

    /** The screen goes, and with it the recovery key. Without a group [why] says what kept it. */
    private fun createEnded(why: Exception?) {
        val waits = made ?: return
        made = null
        creates = false
        newSheet = null
        scope.launch {
            screens.close(CR.name)
            if (why != null) withContext(Dispatchers.IO) { group.dropUnusedKey() }
            if (why == null) waits.complete(Unit) else waits.completeExceptionally(why)
        }
    }

    /** The person left CR before there was a recovery key. */
    fun createLeft() = createEnded(CancellationException("the person left"))

    /**
     * The person kept the recovery sheet of the group being made, or with kept
     * false goes on without one, and the group is made. The sheet stays after an
     * error, since no group was made and the answer can be given again.
     */
    suspend fun sheetKept(kept: Boolean) = own {
        if (busy) return@own
        if (screens[CR.name]?.create?.step == CreateScreen.Step.DONE) return@own createEnded(null)
        pressing { screens.press(if (kept) CR.keySaved else CR.keySkip, CR.name) }
    }

    /** Writes the recovery key of the group being made to a YubiKey; true once it is there, and the group with it. */
    suspend fun sealNewKey(pin: String): Boolean = own {
        if (busy) return@own false
        seals = true
        try {
            pressing { screens.press(CR.keyCard, CR.name, ScreenPress(card = ProcessAnswer.Card(pin = pin))) }
        } finally {
            seals = false
        }
        sealed(screens[CR.name]?.create?.step == CreateScreen.Step.DONE)
    }

    private fun sealed(done: Boolean): Boolean {
        if (done) message = Note(R.string.yubikey_sealed)
        return done
    }

    /** Runs work to its end, though the view that began it may go meanwhile. */
    private suspend fun <T> own(work: suspend () -> T): T = scope.async { work() }.await()

    private suspend fun pressing(press: suspend () -> Unit) {
        busy = true
        message = null
        try {
            press()
        } finally {
            busy = false
        }
    }

    // Moving the group here (docs/scenario.md, MV)

    /** The screen MV is open. */
    var moves by mutableStateOf(false)
        private set

    /** The new recovery key that the move made, until the person is done with it. */
    internal var movedKey by mutableStateOf<RecoverySheet?>(null)
        private set

    /** What follows once the group is here. */
    private var moving: Job? = null

    fun openMove() {
        if (moves) return
        message = null
        movedKey = null
        moves = true
        scope.launch { screens.open(MV.name) }
    }

    private fun changedMove(screen: Screen) {
        val move = screen.move ?: return
        move.key?.let { movedKey = RecoverySheet(it) }
        when (move.step) {
            MoveScreen.Step.NEW_KEY -> {}
            MoveScreen.Step.DONE -> moving = scope.launch {
                try {
                    withContext(Dispatchers.IO) { group.moved(move.restores) }
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    message = describe(e)
                }
                // Written to a YubiKey, and the person may print the sheet yet.
                if (movedKey == null) moveEnded(move.restores)
            }
            else -> movedKey = null
        }
    }

    /** The person is done with the new key: the group moves, unless a YubiKey that took the key moved it already. */
    suspend fun movedKeyKept(kept: Boolean) = own {
        if (busy) return@own
        val move = screens[MV.name]?.move ?: return@own
        if (move.step == MoveScreen.Step.NEW_KEY) {
            pressing { screens.press(if (kept) MV.newKeySaved else MV.newKeySkip, MV.name) }
        }
        val now = screens[MV.name]?.move ?: return@own
        if (now.step != MoveScreen.Step.DONE) return@own
        moving?.join()
        movedKey = null
        moveEnded(now.restores)
    }

    /** Writes the new recovery key to a YubiKey, which moves the group; true once it did. */
    suspend fun sealMovedKey(pin: String): Boolean = own {
        if (busy) return@own false
        pressing { screens.press(MV.newKeyCard, MV.name, ScreenPress(card = ProcessAnswer.Card(pin = pin))) }
        sealed(screens[MV.name]?.move?.step == MoveScreen.Step.DONE)
    }

    /** The group is on this phone, and the person is done with the new key. */
    private suspend fun moveEnded(restored: Boolean) {
        if (!moves) return
        moves = false
        update()
        phase = Phase.HOME
        message = Note(
            if (restored) R.string.group_restored_device
            else R.string.device_groups_main,
        )
        screens.close(MV.name)
    }

    /** The person left the move. */
    fun leaveMove() {
        moves = false
        movedKey = null
        scope.launch {
            screens.close(MV.name)
            withContext(Dispatchers.IO) { group.dropUnusedKey() }
        }
    }

    // The screens of the shared logic

    /** One of them changed. */
    private fun changed(screen: Screen) {
        when (screen.name) {
            MV.name -> changedMove(screen)
            CR.name -> changedCreate(screen)
            LV.name -> changedLeave(screen)
        }
        when (screen.joining?.step) {
            JoiningScreen.Step.DONE -> if (joins?.screen == screen.name && !joiningEnds) {
                joiningEnds = true
                scope.launch {
                    try {
                        joiningDone(screen)
                    } finally {
                        joiningEnds = false
                    }
                }
            }
            JoiningScreen.Step.CLOSED -> if (joins?.screen == screen.name) leaveJoining()
            else -> {}
        }
        kept.keep(screen)
        files.changed(screen)
    }

    /** A defect of the shared logic closed its screens: what shows them goes, and the person reads why. */
    private fun screensBroke(why: Engine.Failure) {
        joins = null
        covering = null
        leaves = Leaves.NO
        server = null
        moves = false
        movedKey = null
        createEnded(why)
        files.broke()
        message = describe(why, log = false)
        scope.launch {
            files.start(group.hasGroup)
            screens.stay(group.hasGroup, kept)
        }
    }

    /** The app came to the front: FL is open from now on, and what it shows is fresh. */
    fun shown() {
        scope.launch {
            files.start(group.hasGroup)
            if (group.hasGroup) update()
        }
    }

    /** A press on the notification about files, whose ID the system handed over in hex. */
    fun openFiles(id: String) {
        val files = files
        scope.launch { files.press(runCatching { id.decodeHex() }.getOrNull() ?: return@launch) }
    }

    /** The last copy that came from another device, which Home shows with Copy. */
    var received by mutableStateOf<LiveGroup.Received?>(null)
        private set

    /** The last received line's time ran out. */
    fun receivedExpired(id: String) {
        if (received?.id == id) group.dismissReceived()
    }

    /** Copy on Home's last received line: the copy goes into the clipboard and the line goes. */
    suspend fun copyReceived() {
        val r = received ?: return
        try {
            withContext(Dispatchers.IO) { group.copyReceived(r.id) }?.let { group.put(it) }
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
     * opening, which swaps nothing; secret sends the clipboard's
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
            fetched?.let { group.put(it) }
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
     * What the app does as it opens (docs/apps.md, Home): a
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

    /** Keeps images or files that another app shared until the person chose their device (docs/scenario.md, SF). */
    fun share(uris: List<Uri>) {
        message = null
        scope.launch {
            try {
                files.share(withContext(Dispatchers.IO) { PickedFile.files(app, uris) })
                // SF asks for the device at once.
                files.start(group.hasGroup)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                message = describe(e)
            }
        }
    }

    /** The person leaves SF: the files that another app shared go nowhere. */
    fun leaveFiles() {
        scope.launch { files.leave() }
    }

    /** The person is done with the open files, by this button of FL. */
    fun filesDone(button: String) {
        scope.launch { files.done(button) }
    }

    /** Saves the open files where the button of FL says; why it did not, or null. */
    internal suspend fun saveFiles(open: OpenedFiles, button: String): Note? = own {
        try {
            withContext(Dispatchers.IO) { Files.save(app, open.files, gallery = button == FL.photos) }
            files.done(button)
            null
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e, R.string.files_not_saved)
        }
    }

    /** Sends the files that [chosen] finds to the device with this ID (FL10). */
    internal fun send(to: String, chosen: () -> List<Outbox.Source>) {
        message = null
        scope.launch {
            try {
                files.send(to) { add(chosen()) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                message = describe(e)
            }
        }
    }

    /** Pastes the chosen files on the device of PS; why they do not read, or null. */
    suspend fun pasteFiles(uris: List<Uri>, enter: Boolean): Note? = own {
        try {
            val lot = files.copy { add(PickedFile.files(app, uris)) }
            try {
                screens.press(PS.files, PS.name, ScreenPress(paste = ScreenPress.Paste(parts = lot.parts, enter = enter)))
            } finally {
                files.remove(lot)
            }
            null
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
    }

    /** Pastes what was dropped on the tile of the device with this ID, with no screen of its own. */
    suspend fun drop(device: String, text: String?, uris: List<Uri>) = own {
        message = null
        screens.open(ScreenOpen(screen = PS.name, device = device.decodeHex()))
        val unread = if (text == null) pasteFiles(uris, enter = false) else null
        if (text != null) screens.press(PS.paste, PS.name, ScreenPress(paste = ScreenPress.Paste(text = text)))
        val screen = screens[PS.name]
        message = when {
            unread != null -> unread
            screen?.paste?.done == true -> Note(R.string.pasted)
            else -> screen?.let(::problem)
        }
        screens.close(PS.name)
    }

    /** Updates the devices and which of them are online. */
    suspend fun refresh() {
        if (showcasing) return
        update()
    }

    /** Home shows a made-up group (showcase), and the live group is not read. */
    private var showcasing = false

    /**
     * Shows [devices] as the group, this phone the root and an admin (or, with
     * root false, an ordinary member, as a TV joins), for the
     * stores' screenshots (StoreScreenshotsTest; docs/testing.md, "The apps'
     * languages, accessibility and screenshots"): Robolectric has no
     * Keystore, so no live group. Nothing reaches the member. [also] are
     * screens of the shared logic that show as they are given.
     */
    internal fun showcase(devices: List<LiveGroup.Device>, root: Boolean = true, admin: Boolean = root, also: List<Screen> = emptyList()) {
        showcasing = true
        screens.showcase(
            listOf(
                Screen(
                    name = HM.name,
                    buttons = listOf(HM.off, HM.internetOff, HM.mute).map { Screen.Button(name = it, can = true) },
                    home = cbb.api.v1.HomeScreen(on = true, internet = true, mark = cbb.api.v1.HomeScreen.Mark.GOOD),
                ),
            ) + also,
        )
        isAdmin = admin
        isRoot = root
        this.devices = devices
        serverTitle = "cbb.tools"
        phase = Phase.HOME
    }

    /** The group is over for this phone: Start says why, and the service of the group stops. On the main thread. */
    private fun groupOver() {
        over = group.over ?: return
        SyncService.stop(app)
        notifier.forget()
        if (phase == Phase.HOME) {
            message = null
            phase = Phase.START
        }
        WatchLink.update(app, this)
    }

    private suspend fun update() {
        withContext(Dispatchers.IO) { group.refresh() }
        pull()
    }

    /** Takes what the group holds now into what the screens read. */
    private suspend fun pull() {
        if (showcasing) return
        waiting = group.pendingIDs
        devices = group.devices
        isAdmin = group.isAdmin
        isRoot = group.isRoot
        // Only the main device stays in a group that is closed.
        groupClosed = isRoot && group.why.any { it.code == "group_closed" }
        if (group.over != null && phase == Phase.HOME) groupOver() else over = group.over
        keyLevel = group.keyLevel
        adminsAlone = group.adminsAlone
        ttlMS = if (isRoot) group.ttlMS else null
        serverTitle = group.server?.let(::serverName)
        screens.stay(group.hasGroup, kept)
        notifier.observe(listed)
        updateAway()
        if (shownMessage != null) {
            val now = situation()
            if (messageIn == null) messageIn = now else if (messageIn != now) message = null
        }
        WatchLink.update(app, this)
    }

    /** Sync over the internet, from where the engine says it stands. */
    private fun updateAway() {
        val a = group.awayState
        val status = ServerLink.status(a)
        val failed = a?.server?.takeIf { status == ServerLink.Status.CONNECTING && it.error.isNotEmpty() }?.let { Exception(if (it.detail.isEmpty()) it.error else "${it.error} (${it.detail})") }
        notifier.away(failed != null)
        if (failed != null) Log.w(TAG, "sync over the internet: ${failed.message}")
        away = Away(a != null && status != ServerLink.Status.OFF, status, failed?.let { describe(it, R.string.away_error, log = false) })
    }

    /** Turns sync over the internet on or off. */
    suspend fun setAway(on: Boolean) {
        awayNote = try {
            withContext(Dispatchers.IO) { group.setInternet(on) }
            null
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** The group is closed and this phone still in it, so that the devices that were off learn it. */
    var groupClosed by mutableStateOf(false)
        internal set

    /** Leaving means closing the group: this phone is the main device of a group with other devices. */
    val closes get() = isRoot && !groupClosed && computers.isNotEmpty()

    /** What runs while the phone leaves or closes the group, as "Leaving the group…": Root shows it over everything instead of the old screen. */
    var covering by mutableStateOf<Int?>(null)
        private set

    /** What LeaveDialog shows: nothing, the next question of LV, or why the last yes did nothing. */
    enum class Leaves { NO, ASKS, FAILED }

    var leaves by mutableStateOf(Leaves.NO)
        internal set

    /** What follows once the engine did it. */
    private var leaving: Job? = null

    /** Opens LV, whose questions LeaveDialog asks over every screen. */
    fun askToLeave() {
        message = null
        scope.launch {
            screens.open(LV.name)
            // A defect of the logic leaves no screen, and the app says so.
            if (screens[LV.name]?.buttons?.isNotEmpty() == true) leaves = Leaves.ASKS
        }
    }

    /**
     * The person said yes to a question of LV. The phone is on Start when it
     * left; the main device that closed the group stays in it.
     */
    fun leave(button: String) {
        if (busy) return
        leaves = Leaves.NO
        busy = true
        scope.launch {
            try {
                screens.press(button, LV.name)
                leaving?.join()
            } finally {
                busy = false
            }
            val now = screens[LV.name] ?: return@launch
            val next = now.buttons.firstOrNull()
            leaves = if (problem(now) != null) Leaves.FAILED else if (next?.can == true) Leaves.ASKS else Leaves.NO
        }
    }

    /** Leaves with no more questions, as the person said yes to one already: the change of the main device was not theirs (NT2). */
    fun leaveAtOnce() {
        message = null
        scope.launch {
            screens.open(LV.name)
            leave(LV.leave)
        }
    }

    private fun changedLeave(screen: Screen) {
        when (screen.leave?.step) {
            LeaveScreen.Step.LEFT -> leaving = scope.launch { left() }
            LeaveScreen.Step.CLOSED -> leaving = scope.launch {
                update()
                message = Note(R.string.group_closed_done)
                covering = null
                screens.close(LV.name)
            }
            else -> LeaveQuestion.covering(screen)?.let { covering = it } ?: run { if (screen.waits == null) covering = null }
        }
    }

    /** The engine erased the group here: the phone is on Start, with a new key of its own for the next group. */
    private suspend fun left() {
        SyncService.stop(app)
        notifier.forget()
        withContext(Dispatchers.IO) {
            PushSetup.left(app)
            group.left()
            runCatching { group.prepare() }.onFailure { Log.e(TAG, "no new key after leaving", it) }
        }
        phase = Phase.START
        message = null
        update()
        covering = null
        screens.close(LV.name)
    }

    /** Whether the device's tile shows it muted: for this phone, its sync turned off. */
    fun shownMuted(d: LiveGroup.Device): Boolean = if (d.isSelf) d.syncOff != null else d.muted != null

    /** Whether the device's tile has the button: one that the engine lets this phone mute or unmute now. */
    fun mayMute(d: LiveGroup.Device): Boolean = !d.isSelf && ("mute" in d.may || "unmute" in d.may)

    /** The button in a tile's corner: the device muted for the group, for forMS milliseconds or 0 for until it is unmuted, or unmuted. */
    suspend fun mute(d: LiveGroup.Device, on: Boolean, forMS: Long = 0) = own {
        message = null
        screens.mute(d.id, on, forMS)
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

    /** Sets whether the devices of admins come in without a question. */
    suspend fun setAdminsAlone(on: Boolean) {
        adminsAloneNote = try {
            group.setAdminsAlone(on)
            null
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            describe(e)
        }
        update()
    }

    /** Sets which keys may be the group's admins. */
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

    /** A tile below this phone's: a device, or a collection with its devices as the group lists them. */
    sealed interface Arranged {
        val key: String
        val ref: Arrangement.Ref

        /** This phone, which stays first. */
        val isSelf: Boolean get() = false

        data class Device(val device: LiveGroup.Device) : Arranged {
            override val key get() = "d:" + device.id
            override val ref get() = Arrangement.Ref.Device(device.id)
            override val isSelf get() = device.isSelf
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

    /**
     * The member's tiles; null in no group, or when the engine refuses them.
     * A refusal is logged once until it changes, as the screens ask at every
     * change of the group.
     */
    private fun tiles(): Arrangement.View? = try {
        (if (group.hasGroup) group.view() else null).also { tilesRefused = null }
    } catch (e: Exception) {
        if (e.toString() != tilesRefused) Log.e(TAG, "the engine gives no tiles", e)
        tilesRefused = e.toString()
        null
    }

    private var tilesRefused: String? = null

    /** Draws the member's tiles for the devices the group lists: the group's order, this phone first, while no member answers. */
    private fun loadTiles() {
        val v = tiles()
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
    fun describe(e: Exception, @StringRes text: Int? = null, log: Boolean = true): Note = said(e, text?.let { Words(it) } ?: summary(e), log)

    private fun said(e: Exception, words: Words, log: Boolean): Note {
        if (log) Log.e(TAG, words.say(app), e)
        return Note(words, if (settings.showsErrorDetails) e.toString() + (e.cause?.let { "\n" + it } ?: "") else null, error = true)
    }

    /** Why the last step of a screen of the shared logic did not work. The cause is in the log already. */
    fun problem(screen: Screen): Note? {
        screens.unconfirmed(screen.name)?.let { return describe(it, log = false) }
        val e = screen.problem ?: return null
        return said(Engine.Failure(e), words(app, screen, e), log = false)
    }

    /** Why files did not go to the device with this name. */
    internal fun problem(e: Error, device: String): Note =
        said(Engine.Failure(e), if (e.code.startsWith("command/")) commandText(app, e.code.removePrefix("command/"), device) else summary(e), log = false)

    companion object {
        private const val TAG = "cbb"

        /** What the problem [e] of a screen of the shared logic says in the app's words. */
        internal fun words(context: Context, screen: Screen, e: Error): Words =
            screen.deviceText(context) ?: filesText(e, saves = screen.name == FL.name) ?: summary(e)

        internal fun summary(e: Exception): Words = when (e) {
            is Engine.Failure -> if (e.code == "records/key_lost" && e.cause is Keys.OldKey) Words(R.string.error_old_key) else summary(e.error)
            is RecoveryCard.Failure -> cardText(e)
            is Outbox.Failure -> Words(outboxText(e))
            else -> Words(plain(e))
        }

        /** What an error of the engine or of the shared logic says in the app's words, by its code. */
        internal fun summary(e: Error): Words = moveText(e) ?: joiningText(e) ?: filesText(e) ?: serverText(e) ?: Words(plain(e))

        @StringRes
        private fun plain(e: Exception): Int = when (e) {
            is LiveGroup.Failure -> when (e.kind) {
                LiveGroup.Failure.Kind.NOT_CONFIRMED -> R.string.error_not_confirmed
                LiveGroup.Failure.Kind.NO_NETWORK -> R.string.error_no_network
                LiveGroup.Failure.Kind.TIMED_OUT -> R.string.error_timed_out
                LiveGroup.Failure.Kind.TOO_MANY_WRONG_CODES -> R.string.error_too_many_codes
                LiveGroup.Failure.Kind.NOT_ADMIN -> R.string.error_not_admin
                LiveGroup.Failure.Kind.NO_COMPUTERS -> R.string.no_computers
                LiveGroup.Failure.Kind.UNREACHABLE -> R.string.error_unreachable
                LiveGroup.Failure.Kind.NO_SCREEN -> R.string.error_no_screen
                LiveGroup.Failure.Kind.NO_GROUP -> R.string.error_nothing_to_leave
                LiveGroup.Failure.Kind.ONLY_ROOT -> R.string.error_not_root
                LiveGroup.Failure.Kind.MEDIA_ONE_DEVICE -> R.string.error_media_one_device
            }
            is YubiKeyNfc.Unavailable -> if (e.off) R.string.error_nfc_off else R.string.error_no_nfc
            is YubiKeys.Unavailable -> R.string.error_no_nfc
            is YubiKeys.NoCard -> R.string.error_yubikey_none
            is YubiKeyUsb.Denied -> R.string.error_yubikey_usb_denied
            is Clipboard.Unreadable -> R.string.error_clipboard_unreadable
            is Content.TooLarge -> R.string.error_image_too_large
            is Content.Unread -> R.string.error_copy_unread
            is LiveGroup.Muted -> R.string.error_muted
            is LiveGroup.Unavailable -> R.string.error_image_unavailable
            is LiveGroup.BelowKeyLevel -> R.string.key_level_own_key
            is Keys.NoScreenLock -> R.string.error_no_screen_lock
            is Authenticator.Cancelled -> R.string.error_not_authenticated
            is java.io.IOException -> R.string.error_unreachable
            else -> R.string.error_generic
        }

        @StringRes
        private fun plain(e: Error): Int = when {
            e.code == "commands/not_done" -> R.string.error_device_not_connected
            e.code == "rights/not_root" -> R.string.error_not_root
            e.code == "rights/admins" -> R.string.error_admins_full
            e.code.startsWith("rights/") -> R.string.error_not_admin
            e.code == "group/refused" -> R.string.error_group_refused
            // Not built on the bus, or not written in CBB (docs/bus.md,
            // "Not built"): never as another device's refusal.
            e.code == "bus/not_built" || e.code == "engine/not_written" -> R.string.error_not_yet
            e.code == "clip/too_long" -> R.string.error_too_long
            e.code == "clip/over_limit" -> R.string.error_over_limit
            e.code == "clip/no_files" -> R.string.error_no_files
            e.code == "clip/gone" -> R.string.these_files_longer
            e.code == "records/newer" -> R.string.error_saved_newer
            e.code == "records/older" -> R.string.why_group_older_t
            e.code == "records/key_lost" -> R.string.why_key_lost_t
            e.code == "records/damaged" || e.code == "bus/broken_record" -> R.string.error_saved_damaged
            e.code == "records/full" -> R.string.error_storage_full
            e.code == "process/unknown" || e.code == "process/closed" -> R.string.error_not_finished
            e.code == "records/key" || e.code == "owner/chip" -> R.string.error_chip
            e.code == "admins/chip_key" -> R.string.error_admins_chip_key
            e.code == "owner/asking" -> R.string.error_owner_asking
            e.code == "group/already" -> R.string.error_in_group
            e.code == "group/keys" -> R.string.error_group_keys
            e.code == "group/settings_full" -> R.string.error_group_full
            e.code == "group/closed" -> R.string.error_group_closed
            e.code == "group/unfinished" -> R.string.error_unfinished
            e.code == "group/none" -> R.string.why_not_in_group_t
            e.code == "away/consent" -> R.string.error_consent
            // The engine cannot do it on this phone (engine/unavailable):
            // said as such, never as a network fault.
            e.kind == Error.Kind.UNAVAILABLE -> R.string.error_unavailable_here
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
