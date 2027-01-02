// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import cbb.api.v1.ClipMedia
import cbb.api.v1.Screen
import cbb.api.v1.ScreenFiles
import cbb.api.v1.ScreenOpen
import cbb.api.v1.ScreenPress
import cbb.api.v1.SendScreen
import java.io.File
import java.io.IOException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import okio.ByteString
import okio.ByteString.Companion.decodeHex
import tools.cbb.kit.OpenedFiles
import tools.cbb.kit.Outbox
import tools.cbb.kit.Screens.FL
import tools.cbb.kit.Screens.SF
import tools.cbb.kit.can

/**
 * What the screens FL and SF need of the phone (docs/apps.md, "Files on phones
 * and tablets"): the files that are open, in a folder that closes with them,
 * and the copies in the outbox, which go once no screen has them. What may be
 * done and when is the shared logic's (docs/screens.md). All of it runs on the
 * main thread, in [scope]; the disk is read and written off it.
 */
internal class FileDesk(
    private val screens: ScreenStore,
    private val scope: CoroutineScope,
    private val outbox: Outbox,
    /** Where files lie open. */
    private val root: File,
    /** Tells the person that the files did not open, for lack of a place for them. */
    private val failed: (Exception) -> Unit,
    /** Runs when the files that wait here are others. */
    private val waits: (List<ByteString>) -> Unit,
) {
    /** The files that the person opened. */
    var opened by mutableStateOf<OpenedFiles?>(null)
        private set

    /** How many choices of files are being copied into the outbox now. */
    var copying by mutableIntStateOf(0)
        private set

    /** The files whose notification was pressed before the list of what waits was there. */
    private var pressed: ByteString? = null

    /** The lots that a screen has or had, by their names. */
    private val handed = mutableMapOf<String, Outbox.Lot>()

    /** The lots that the app makes itself, until a screen has them. */
    private val own = mutableSetOf<String>()
    private var waiting: List<ByteString>? = null
    private var cleaned = false

    /**
     * The app is in front: FL is open from now on, and the files that another
     * app shared meanwhile ask for their device.
     */
    suspend fun start(inGroup: Boolean) {
        if (!cleaned) {
            cleaned = true
            // What the app left open or unsent when it ended before.
            withContext(Dispatchers.IO) {
                OpenedFiles.closeAll(root)
                outbox.clean()
            }
        }
        val files = screens[FL.name]
        // One that got no list asks again. What is on its way stays.
        val failed = files?.problem != null && files.files?.going.isNullOrEmpty() && opened == null
        if ((files == null || failed) && !screens.opens(FL.name)) screens.open(FL.name)
        if (inGroup) offer()
    }

    /** Asks for the device of the next files that another app shared (SF1). */
    private suspend fun offer() {
        val lots = withContext(Dispatchers.IO) { outbox.lots() }
        if (screens[SF.name] != null || screens.opens(SF.name)) return
        val lot = lots.firstOrNull { it.id !in handed && it.id !in own } ?: return
        handed[lot.id] = lot
        screens.open(ScreenOpen(screen = SF.name, files = ScreenFiles(lot = lot.id, parts = lot.parts)))
    }

    /** The person leaves SF, and the files that go nowhere go (SF3). */
    suspend fun leave() {
        screens.close(SF.name)
        sweep()
        offer()
    }

    /** Keeps the files that another app shared, until the person chose their device. */
    suspend fun share(files: List<Outbox.Source>) {
        // Nothing takes it back: SF asks about it, also at the app's next start.
        own -= copy { add(files) }.id
    }

    /**
     * Sends what [add] puts into a new lot to the device with this ID in hex
     * (FL10), and returns once the files are copied. Throws when they cannot
     * be read: then nothing goes.
     */
    suspend fun send(to: String, add: Outbox.Draft.() -> Unit) {
        if (screens[FL.name]?.can(FL.send) != true) throw LiveGroup.Failure(LiveGroup.Failure.Kind.UNREACHABLE)
        val lot = copy(add)
        // At once, before another change of FL finds that no screen has it.
        handed[lot.id] = lot
        own -= lot.id
        scope.launch {
            screens.press(FL.send, FL.name, ScreenPress(files = ScreenFiles(lot = lot.id, parts = lot.parts, device = to.decodeHex())))
            sweep()
        }
    }

    /** What [add] chose, whole; the caller removes it. */
    suspend fun copy(add: Outbox.Draft.() -> Unit): Outbox.Lot {
        copying++
        var draft: Outbox.Draft? = null
        var whole = false
        try {
            val d = withContext(Dispatchers.IO) { outbox.draft() }
            draft = d
            own += d.id
            return withContext(Dispatchers.IO) {
                d.add()
                d.finish()
            }.also { whole = true }
        } finally {
            copying--
            if (!whole) {
                draft?.let { d ->
                    own -= d.id
                    withContext(NonCancellable + Dispatchers.IO) { d.drop() }
                }
            }
        }
    }

    fun remove(lot: Outbox.Lot) {
        own -= lot.id
        scope.launch(Dispatchers.IO) { outbox.remove(lot) }
    }

    /** A press on the notification about files, which may come before FL knows them. */
    suspend fun press(id: ByteString) {
        pressed = id
        openPressed()
    }

    private suspend fun openPressed() {
        val id = pressed ?: return
        val files = screens[FL.name] ?: return
        if (!files.can(FL.open) || files.files?.came?.any { it.id == id } != true) return
        pressed = null
        open(id)
    }

    /** Opens files that wait (FL1). */
    suspend fun open(id: ByteString) {
        if (opened != null) return
        val folder = try {
            withContext(Dispatchers.IO) { OpenedFiles(root) }
        } catch (e: IOException) {
            failed(e)
            return
        }
        screens.press(FL.open, FL.name, ScreenPress(media = ClipMedia(copy = id, into = folder.into.path)))
        val now = screens[FL.name]?.files?.opened
        if (now?.id != id) {
            scope.launch(Dispatchers.IO) { folder.close() }
            return
        }
        folder.opened(now.parts)
        opened = folder
    }

    /** The person is done with the open files, by this button of FL. */
    suspend fun done(button: String) = screens.press(button, FL.name)

    /** A screen changed. */
    fun changed(screen: Screen) {
        when (screen.name) {
            // FL shows them from now on.
            SF.name -> if (screen.send?.step == SendScreen.Step.GOES) scope.launch { leave() }
            FL.name -> {
                if (screen.files?.opened == null) shut()
                sweep()
                val now = screen.files?.came.orEmpty().map { it.id }
                if (screen.version > 1 && now != waiting) {
                    waiting = now
                    waits(now)
                }
                if (pressed != null) scope.launch { openPressed() }
            }
        }
    }

    /**
     * A defect of the logic closed the screens. The files stay in the outbox,
     * and the app asks about them again.
     */
    fun broke() {
        shut()
        handed.clear()
    }

    private fun shut() {
        val folder = opened ?: return
        opened = null
        scope.launch(Dispatchers.IO) { folder.close() }
    }

    /** Erases the lots that no screen has any more. */
    private fun sweep() {
        val kept = screens[FL.name]?.files?.going.orEmpty().map { it.lot } + listOfNotNull(screens[SF.name]?.send?.lot)
        val gone = handed.filterKeys { it !in kept }
        if (gone.isEmpty()) return
        handed -= gone.keys
        scope.launch(Dispatchers.IO) { gone.values.forEach(outbox::remove) }
    }
}
