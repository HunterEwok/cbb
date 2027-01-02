// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.Manifest
import android.app.Notification
import android.app.NotificationManager
import android.appwidget.AppWidgetManager
import android.content.ClipData
import android.content.ClipboardManager
import android.content.ContentValues
import android.content.Context
import android.os.Build
import android.provider.MediaStore
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.printToString
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.rule.GrantPermissionRule
import cbb.api.v1.JoiningScreen
import cbb.api.v1.Screen
import cbb.api.v1.ScreenOpen
import cbb.api.v1.ScreenPress
import com.google.zxing.common.BitMatrix
import com.google.zxing.qrcode.decoder.Decoder
import java.util.concurrent.ExecutionException
import java.util.concurrent.FutureTask
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import okio.ByteString.Companion.decodeHex
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.FixMethodOrder
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.junit.runners.MethodSorters
import tools.cbb.kit.Screens.AD
import tools.cbb.kit.Screens.DC
import tools.cbb.kit.Screens.FL
import tools.cbb.kit.Screens.PS
import tools.cbb.kit.can

/**
 * The phone makes its own group and admits a computer of the bench's fleet
 * by its QR code's text, then syncs with it both ways. The steps share the
 * app's state in order: the group the first step makes is the next ones'
 * group, and Gradle uninstalls the app after the run.
 */
@RunWith(AndroidJUnit4::class)
@FixMethodOrder(MethodSorters.NAME_ASCENDING)
class GroupTest {
    // The app's own activity: it shows the screens, keeps the group in the
    // foreground and is the screen the prompts before signing need.
    @get:Rule val compose = createAndroidComposeRule<MainActivity>()

    @get:Rule val permissions: GrantPermissionRule =
        if (Build.VERSION.SDK_INT >= 33) GrantPermissionRule.grant(Manifest.permission.CAMERA, Manifest.permission.POST_NOTIFICATIONS)
        else GrantPermissionRule.grant(Manifest.permission.CAMERA)

    private val context: Context get() = InstrumentationRegistry.getInstrumentation().targetContext

    private lateinit var model: AppModel

    private fun str(id: Int) = context.getString(id)

    @Before
    fun show() {
        assumeTrue("the bench's phone suite passes the helper's address", Bench.address != null)
        // The app's own model, which MainActivity, the tile, the widget and Share use.
        model = (context.applicationContext as CBBApp).model
        compose.waitForIdle()
        // Android hands the clipboard only to the app whose window has the
        // focus and gives the others nothing: until MainActivity's window
        // takes it from the test's own empty activity, the button reads no
        // clipboard and says "nothing new", which a person, who presses it
        // in the window, never sees.
        compose.waitUntil(10_000) { compose.runOnUiThread { compose.activity.hasWindowFocus() } }
    }

    /**
     * Waits on the test's thread until ok holds, up to seconds. Each round
     * lets Compose run first: the rule runs the screens' effects (Add a
     * device's window, the sync as the window takes the focus) on its own
     * dispatcher, which moves only while the test waits for Compose, so a
     * bare sleep would hold them until the next interaction.
     */
    private fun until(seconds: Int, what: String, ok: () -> Boolean) {
        val deadline = System.currentTimeMillis() + seconds * 1000L
        while (true) {
            compose.waitForIdle()
            if (ok()) return
            if (System.currentTimeMillis() > deadline) throw AssertionError("not within ${seconds}s: $what")
            Thread.sleep(250)
        }
    }

    private fun clipboard(): ClipboardManager = context.getSystemService(ClipboardManager::class.java)

    private fun setClip(text: String) = InstrumentationRegistry.getInstrumentation().runOnMainSync {
        clipboard().setPrimaryClip(ClipData.newPlainText("test", text))
    }

    private fun clip(): String? {
        var text: String? = null
        InstrumentationRegistry.getInstrumentation().runOnMainSync {
            text = clipboard().primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(context)?.toString()
        }
        return text
    }

    /**
     * A1: Start, "Create a group": the phone makes its group once its
     * recovery key is kept, and the computer joins by the code that
     * Add a device shows: the phone's own group with the computer in it.
     */
    @Test
    fun a1_admitComputer() {
        assertEquals(AppModel.Phase.START, model.phase)
        compose.onNodeWithText(str(R.string.create_group)).performClick()
        until(60, "the recovery key; the app says ${model.message}") { model.newSheet != null }
        runBlocking(Dispatchers.Main) { model.sheetKept(kept = true) }
        until(30, "the phone at Home; the app says ${model.message}") { model.phase == AppModel.Phase.HOME }
        admit(Bench.PC)
        until(30, "${Bench.PC} in the phone's devices: ${model.group.devices.map { it.name }}") {
            model.group.devices.any { it.name == Bench.PC }
        }
        val status = Bench.run(Bench.PC, "cbb status")
        assertFalse("cbb status on ${Bench.PC} shows no group:\n$status", status.contains("Not in a group"))
    }

    /**
     * Waits until the phone is connected to name and no sync is going: a
     * step that presses the button once, or sends once, starts as a person
     * does who sees the computer online. Right after joining the phone's
     * node starts again, and the sync the app runs as its
     * window takes the focus may still wait for a computer; a copy set
     * meanwhile would go out with that sync, and the step's own press would
     * then find nothing new.
     */
    private fun settled(name: String) {
        until(60, "the phone connected to $name and idle: busy ${model.busy}, devices ${model.group.devices.map { "${it.name} online ${it.online}" }}") {
            var idle = false
            InstrumentationRegistry.getInstrumentation().runOnMainSync { idle = !model.busy }
            idle && model.group.devices.any { it.name == name && it.online }
        }
    }

    /** A1: the big button sends the phone's copy to the computer, and swaps in the group's copy before it, if any. */
    @Test
    fun a2_sendToComputer() {
        settled(Bench.PC)
        val before = model.group.latestCopy
        val text = "cbb-bench phone A1 from the phone ${System.currentTimeMillis()}"
        setClip(text)
        runBlocking { model.sync() }
        assertTrue("the button says ${model.message}", model.message?.text in setOf(R.string.sent, R.string.swapped))
        Bench.arrives(Bench.PC, text)
        if (before != null && before.text.isNotEmpty() && model.message?.text == R.string.swapped) {
            assertEquals("the group's copy before the swap is in the phone's clipboard", before.text, clip())
        }
    }

    /** A1: the big button fetches the computer's copy onto the phone's clipboard. */
    @Test
    fun a3_fetchFromComputer() {
        val text = "cbb-bench phone A1 from ${Bench.PC} ${System.currentTimeMillis()}"
        Bench.copy(Bench.PC, text)
        until(30, "the phone fetches ${Bench.PC}'s copy; the button says ${model.message}") {
            runBlocking { model.sync() }
            clip() == text
        }
    }

    /** Opens a screen of the shared logic about the device [id], presses [button] with [with] on it, and closes it; the screen as the press left it. */
    private fun on(screen: String, id: String, button: String, with: ScreenPress = ScreenPress()): Screen {
        runBlocking(Dispatchers.Main) { model.screens.open(ScreenOpen(screen = screen, device = id.decodeHex())) }
        try {
            until(20, "$button can be pressed: ${model.screens[screen]}") { model.screens[screen]?.can(button) == true }
            runBlocking(Dispatchers.Main) { model.screens.press(button, screen, with) }
            until(30, "the answer to $button: ${model.screens[screen]}") { model.screens[screen]?.wait == null }
            return model.screens[screen]!!
        } finally {
            runBlocking(Dispatchers.Main) { model.screens.close(screen) }
        }
    }

    /** What the app says of a press that did not work; null of one that did. */
    private fun problem(screen: Screen): String? = model.problem(screen)?.let { "${str(it.text)} ${it.detail.orEmpty()}" }

    /** The computer's device ID in the phone's list. */
    private fun idOf(name: String): String = model.group.devices.firstOrNull { it.name == name }?.id
        ?: throw AssertionError("no $name in the phone's devices: ${model.group.devices.map { it.name }}")

    /** M7: a new phone syncs (shared): a computer's new copy comes onto it without the button. */
    @Test
    fun a4_receivesByItself() {
        assertEquals("a new phone's mode", "shared", model.group.syncMode)
        val text = "cbb-bench phone M7 by itself ${System.currentTimeMillis()}"
        Bench.copy(Bench.PC, text)
        until(30, "${Bench.PC}'s copy on the phone's clipboard without the button; it has ${clip()}") { clip() == text }
    }

    /** M7: in the mode send the phone leaves its clipboard alone, as it opens too; shared again, it takes copies. */
    @Test
    fun a5_sendModeKeepsClipboard() {
        model.group.setOwnMode("send")
        assertEquals("send", model.group.syncMode)
        try {
            val before = clip()
            val text = "cbb-bench phone M7 not taken ${System.currentTimeMillis()}"
            Bench.copy(Bench.PC, text)
            // The copy reaches the phone in the mode send too: LiveGroup.copyArrived notes it
            // (lastReceived) and then, on the same call, leaves the clipboard alone.
            until(30, "${Bench.PC}'s copy reached the phone; the last it got is ${model.group.lastReceived}") {
                model.group.lastReceived?.text == text
            }
            compose.waitForIdle()
            assertEquals("in the mode send the phone took ${Bench.PC}'s copy", before, clip())
            // Opening is the phone syncing by itself too: it takes nothing in
            // this mode.
            runBlocking { model.opened() }
            compose.waitForIdle()
            assertEquals("in the mode send the app's opening took ${Bench.PC}'s copy", before, clip())
        } finally {
            model.group.setOwnMode("shared")
        }
        assertEquals("shared", model.group.syncMode)
    }

    /** T16: what the phone pastes on the computer goes into its tmux, with Enter and as a secret. */
    @Test
    fun a6_pasteOnComputer() {
        val pc = idOf(Bench.PC)
        // The line of cbb.conf that starts the helper, and a client attached on a terminal.
        Bench.run(Bench.PC, "tmux new-session -d -s cbb -x 120 -y 30 && tmux run-shell -b 'cbb paste-helper tmux >/tmp/cbb-helper.log 2>&1 || true'")
        Bench.run(Bench.PC, "cbb paste-receive on -console -enter")
        Bench.start(Bench.PC, "TERM=xterm sh -c 'sleep infinity | script -qfc \"tmux attach -t cbb\" /dev/null'")
        until(10, "a tmux client on ${Bench.PC}") { Bench.run(Bench.PC, "tmux list-clients").isNotBlank() }
        val pane = { Bench.run(Bench.PC, "tmux capture-pane -p -J -t cbb") }
        settled(Bench.PC)
        for (secret in listOf(false, true)) {
            val text = "cbbbench${if (secret) "secret" else "text"}${System.currentTimeMillis()}"
            // The receiver takes one paste a second from a sender.
            Thread.sleep(1_100)
            val pasted = on(PS.name, pc, PS.paste, ScreenPress(paste = ScreenPress.Paste(text = text, enter = true, secret = secret)))
            assertTrue("${if (secret) "a secret" else "a text"} refused: ${problem(pasted)}", pasted.paste?.done == true)
            until(20, "the pane on ${Bench.PC} shows $text:\n${pane()}") { pane().contains(text) }
        }
    }

    /** Q8: a quick action from the phone runs on the computer, whose service starts again; then the phone turns its actions off. */
    @Test
    fun a7_quickActions() {
        val pc = idOf(Bench.PC)
        Bench.run(Bench.PC, "cbb action enable restart -yes")
        val pid = { runCatching { Bench.run(Bench.PC, "pgrep -o -f '^cbb service'").trim() }.getOrDefault("") }
        val before = pid()
        settled(Bench.PC)
        val ran = on(DC.name, pc, DC.action, ScreenPress(action = "restart"))
        assertEquals("restart was refused", null, problem(ran))
        until(30, "the service on ${Bench.PC} restarts") { pid().let { it.isNotEmpty() && it != before } }
        settled(Bench.PC)
        val off = on(DC.name, pc, DC.actionsOff)
        assertEquals("turning all off was refused", null, problem(off))
        until(30, "restart is off on ${Bench.PC}") { Bench.run(Bench.PC, "cbb action").lineSequence().none { it.contains("restart") && it.contains(": on") } }
    }

    /** A1: a second computer admitted, renamed and removed; the removed one says so. */
    @Test
    fun a8_renameAndRemove() {
        val second = Bench.add()
        admit(second)
        // A6: one notification that it joined.
        val joined = context.getString(R.string.event_added, second)
        until(30, "a notification \"$joined\"; there are ${notifications()}") {
            runBlocking { model.refresh() }
            notifications().contains(joined)
        }
        assertEquals("notifications of the join: ${notifications()}", 1, notifications().count { it == joined })
        val id = idOf(second)
        assertEquals("renaming was refused", null, problem(on(DC.name, id, DC.rename, ScreenPress(name = "bench-second"))))
        until(30, "the new name on ${Bench.PC}") { Bench.run(Bench.PC, "cbb status").contains("bench-second") }
        // Only a connected device gets the record that removes it (docs/protocol.md, section 10,
        // revocation): afterwards every member refuses it. The phone's first dial to a
        // computer that just joined can fail, so the removal waits for the connection.
        until(60, "the phone connected to $second") {
            runBlocking { model.refresh() }
            model.group.devices.any { it.id == id && it.online }
        }
        until(30, "the new name on $second") { Bench.run(second, "cbb status").contains("bench-second") }
        // A6: with the switch for devices off, the removal notifies of nothing.
        model.notifier.set(GroupEvent.Kind.DEVICES, false)
        try {
            assertEquals("removing was refused", null, problem(on(DC.name, id, DC.remove)))
            // A removed device need not learn of it (the owner, 2026-11-20): the group refuses it.
            until(60, "$second gone from the phone's devices: ${model.group.devices.map { it.name }}") {
                runBlocking { model.refresh() }
                model.group.devices.none { it.id == id }
            }
            val late = "cbb-bench phone A6 from the removed computer ${System.currentTimeMillis()}"
            runCatching { Bench.copy(second, late) }
            Thread.sleep(10_000)
            val pasted = runCatching { Bench.run(Bench.PC, "cbb paste -terminal 2>&1") }.getOrElse { it.toString() }
            assertFalse("${Bench.PC} took a copy from the removed $second: $pasted", pasted.contains(late))
            assertFalse("the phone took a copy from the removed $second: ${model.group.latestCopy}", model.group.latestCopy?.text == late)
            runBlocking { model.refresh() }
            Thread.sleep(2_000)
            val removed = context.getString(R.string.event_removed, "bench-second")
            assertFalse("a notification with its switch off: ${notifications()}", notifications().contains(removed))
        } finally {
            model.notifier.set(GroupEvent.Kind.DEVICES, true)
        }
        // A6: never the clipboard's text.
        assertFalse("a notification shows a copy: ${notifications()}", notifications().any { it.contains("cbb-bench phone") })
    }

    /** What the QR code that the phone shows says, read as a camera reads it. */
    private fun textOf(modules: List<String>): String {
        val bits = BitMatrix(modules.size)
        modules.forEachIndexed { y, row -> row.forEachIndexed { x, c -> if (c == '1') bits.set(x, y) } }
        return Decoder().decode(bits).text
    }

    /**
     * Joins dev, a member in no group, by the code that the phone's Add a device
     * shows after Show QR Code (Bench.join), and adds it there. Fails with what
     * cbb pair printed and the app's state.
     */
    private fun joinShown(dev: String) {
        val add = { model.screens[AD.name] }
        try {
            until(30, "Add a device: ${add()}") { add()?.can(AD.ownCode) == true || add()?.joining?.code != null }
            if (add()?.joining?.code == null) compose.onNodeWithText(str(R.string.show_qr)).performClick()
            until(60, "the phone's code") { add()?.joining?.code != null }
        } catch (e: AssertionError) {
            throw AssertionError("${e.message}\n${appState()}")
        }
        val code = textOf(add()!!.joining!!.code!!.modules)
        val joins = FutureTask { Bench.join(dev, code) }
        Thread(joins).start()
        until(60, "$dev asks to join: ${add()}") { add()?.joining?.step == JoiningScreen.Step.ASKS }
        compose.onNodeWithText(str(R.string.add)).performClick()
        val out = try {
            joins.get()
        } catch (e: ExecutionException) {
            throw AssertionError("${e.cause?.message}\n${appState()}\n$dev's log:\n${Bench.logs(dev)}")
        }
        assertTrue("cbb pair on $dev did not join:\n$out\n${appState()}", out.contains("This device is in the group now"))
        until(30, "the phone says $dev joined: ${model.message}") { model.message?.text == R.string.event_added }
        // The emulator's network passes no mDNS: the phone is told where dev
        // listens, as the engine would find it on the local network.
        until(30, "$dev in the phone's devices: ${model.group.devices.map { it.name }}") { model.group.devices.any { it.name == dev } }
        model.group.dialInTests(idOf(dev), Bench.addr(dev))
    }

    /** Admits a member in no group from Home's + menu, by the code the phone shows. */
    private fun admit(dev: String) {
        compose.onNodeWithContentDescription(str(R.string.add_device)).performClick()
        compose.onNodeWithText(str(R.string.add_device)).performClick()
        joinShown(dev)
        until(30, "$dev in the phone's devices") { model.group.devices.any { it.name == dev } }
    }

    /**
     * What the app shows and where its threads wait, for a failure's
     * message: the phase, whether it is busy, its message, and the stacks of
     * the threads that run the app's code.
     */
    private fun appState(): String {
        val note = model.message?.let { "${str(it.text)} ${it.detail.orEmpty()}" }
        val stacks = Thread.getAllStackTraces().filter { (_, s) -> s.any { it.className.startsWith("tools.cbb") } }
            .entries.joinToString("\n") { (t, s) -> "${t.name} (${t.state}):\n" + s.take(25).joinToString("\n") { "  at $it" } }
        val screen = runCatching { compose.onAllNodes(isRoot()).printToString(maxDepth = 30) }.getOrElse { it.toString() }
        return "the app: phase ${model.phase}, busy ${model.busy}, message $note\nthe screen:\n$screen\n$stacks"
    }

    /** The texts of the app's notifications that show now. */
    private fun notifications(): List<String> = context.getSystemService(NotificationManager::class.java).activeNotifications
        .mapNotNull { it.notification.extras.getCharSequence(Notification.EXTRA_TEXT)?.toString() }

    /** A12: the widget's and the tile's tap opens the send screen, which sends the copy without the app. */
    @Test
    fun a9_sendFromTileAndWidget() {
        val widgets = AppWidgetManager.getInstance(context).getInstalledProvidersForPackage(context.packageName, null)
        assertTrue("no home-screen widget: $widgets", widgets.any { it.provider.className == SendWidget::class.java.name })
        val text = "cbb-bench phone A12 from the tile ${System.currentTimeMillis()}"
        // In the mode own only the button sends: shared would send the new copy by itself.
        model.group.setOwnMode("own")
        try {
            // Settles what earlier tests left, so the send screen finds the group connected.
            runBlocking { model.sync() }
            // The send screen swaps: the phone's text goes out, whatever the
            // group holds.
            setClip(text)
            InstrumentationRegistry.getInstrumentation().runOnMainSync { model.message = null }
            // What the widget's and the tile's PendingIntent start.
            assertEquals("the phone's clipboard before the send screen", text, clip())
            context.startActivity(SendActivity.intent(context))
            try {
                Bench.arrives(Bench.PC, text)
            } catch (e: Throwable) {
                throw AssertionError("${e.message}; the send screen says ${model.message}; the latest copy ${model.group.latestCopy}; the phone's clipboard has ${clip()}", e)
            }
            until(10, "the send screen says it sent; it says ${model.message}") { model.message?.text in setOf(R.string.sent, R.string.swapped) }
        } finally {
            model.group.setOwnMode("shared")
        }
    }

    /**
     * O11: a file the user picks on a computer's card goes to that computer, which keeps it until it is taken,
     * and the computer's file comes onto Home of the phone.
     */
    @Test
    fun b1_files() {
        val stamp = System.currentTimeMillis()
        // Shared as another app shares a file: through a provider's content
        // URI (here Downloads'), never a file:// path the app would read itself.
        val sent = context.contentResolver.insert(
            MediaStore.Downloads.EXTERNAL_CONTENT_URI,
            ContentValues().apply {
                put(MediaStore.Downloads.DISPLAY_NAME, "o11-$stamp.txt")
                put(MediaStore.Downloads.MIME_TYPE, "text/plain")
            },
        ) ?: throw AssertionError("cannot add o11-$stamp.txt to Downloads")
        context.contentResolver.openOutputStream(sent)!!.use { it.write("cbb-bench phone O11 from the phone $stamp\n".toByteArray()) }
        // The phone's node as the test began: one made while it runs starts without the copies before it.
        val nodeAtStart = model.group.nodeNumber
        val pc = model.group.devices.first { it.name == Bench.PC }.id
        try {
            runBlocking(Dispatchers.Main) { model.send(pc) { PickedFile.files(context, listOf(sent)) } }
            until(60, "the phone sends the file: ${model.message}; ${model.screens[FL.name]}") {
                model.files.copying == 0 && model.screens[FL.name]?.files?.going.orEmpty().isEmpty()
            }
        } finally {
            context.contentResolver.delete(sent, null, null)
        }
        var saved = ""
        try {
            until(60, "${Bench.PC} saves the phone's file") {
                saved = runCatching { Bench.run(Bench.PC, "rm -rf /tmp/o11 && mkdir /tmp/o11 && cbb paste -o /tmp/o11 2>&1; find /tmp/o11 -type f -exec cat {} +") }
                    .getOrElse { it.toString() }
                saved.contains("from the phone $stamp")
            }
        } catch (e: AssertionError) {
            throw AssertionError("${e.message}; cbb paste -o and the files give:\n$saved\n${phoneSide(nodeAtStart)}\n${pcSide()}")
        }
        val phone = model.group.devices.first { it.isSelf }.name
        val back = "o11-back-$stamp.txt"
        val said = Bench.run(Bench.PC, "printf 'cbb-bench phone O11 from the computer $stamp' >/tmp/$back && cbb send -on '$phone' /tmp/$back 2>&1; echo exit=$?")
        assertTrue("cbb send to the phone said:\n$said", said.contains("exit=0"))
        until(60, "$back on Home: ${model.screens[FL.name]}") {
            model.screens[FL.name]?.files?.came.orEmpty().any { back in it.sum?.names.orEmpty() }
        }
    }

    /**
     * The phone's side of a copy that went missing, for a failure's message:
     * whether its node was made again since the test began, the node's
     * connections and what it sent, took and dropped lately (and the
     * stopped nodes' the same), and its sync mode.
     */
    private fun phoneSide(nodeAtStart: Int): String {
        val now = model.group.nodeNumber
        val made = if (now == nodeAtStart) "the phone's node is the one from the test's start (#$now)" else "the phone's node was made again: #$nodeAtStart at the start, #$now now"
        val self = model.group.devices.firstOrNull { it.isSelf }
        return "$made; the phone is ${self?.id} in mode ${self?.mode}, online ${model.group.online}\nthe phone's nodes:\n${model.group.nodeDiagnostics}"
    }

    /** The computer's side: its status, with the members it is connected to, and its log. */
    private fun pcSide(): String =
        "${Bench.PC}'s status:\n${runCatching { Bench.run(Bench.PC, "cbb status 2>&1") }.getOrElse { it.toString() }}\n${Bench.PC}'s log:\n${Bench.logs(Bench.PC)}"

    /** Y35: a computer's secret comes onto the phone marked sensitive; cbb paste -terminal refuses it without -hidden. */
    @Test
    fun b2_secrets() {
        val text = "cbbbenchY35secret${System.currentTimeMillis()}"
        Bench.run(Bench.PC, "cbb copy -hidden", stdin = text)
        val refused = Bench.run(Bench.PC, "cbb paste -terminal 2>&1; echo exit=$?")
        assertTrue("cbb paste -terminal gave a secret without -hidden:\n$refused", refused.contains("add -hidden") && !refused.contains("exit=0"))
        assertEquals(text, Bench.run(Bench.PC, "cbb paste -terminal -hidden").trim())
        until(30, "the secret on the phone's clipboard; it has ${clip()}") {
            runBlocking { model.sync() }
            clip() == text
        }
        var sensitive = false
        InstrumentationRegistry.getInstrumentation().runOnMainSync {
            sensitive = clipboard().primaryClip?.description?.extras?.getBoolean("android.content.extra.IS_SENSITIVE") == true
        }
        assertTrue("the secret is not marked sensitive on the phone", sensitive)
    }
}
