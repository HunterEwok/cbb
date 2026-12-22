// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.os.Build
import android.provider.Settings as SystemSettings
import android.util.Log
import cbb.api.v1.AdminsFreeze
import cbb.api.v1.AdminsMake
import cbb.api.v1.AdminsThaw
import cbb.api.v1.Away
import cbb.api.v1.AwayRelays
import cbb.api.v1.AwayServe
import cbb.api.v1.AwaySet
import cbb.api.v1.AwayStatus
import cbb.api.v1.ClipButton
import cbb.api.v1.ClipButtonResult
import cbb.api.v1.ClipCurrent
import cbb.api.v1.ClipMedia
import cbb.api.v1.ClipOpened
import cbb.api.v1.ClipSend
import cbb.api.v1.ClipSendMedia
import cbb.api.v1.ClipStanding
import cbb.api.v1.ClipSync
import cbb.api.v1.ClipTook
import cbb.api.v1.CommandSend
import cbb.api.v1.CommandStatus
import cbb.api.v1.Copy
import cbb.api.v1.CopyKind
import cbb.api.v1.DeviceKind
import cbb.api.v1.DevicesAddWatch
import cbb.api.v1.DevicesDisplayName
import cbb.api.v1.DevicesList
import cbb.api.v1.DevicesView
import cbb.api.v1.DevicesWhy
import cbb.api.v1.EngineConfig
import cbb.api.v1.EngineHello
import cbb.api.v1.EngineHelloResult
import cbb.api.v1.EngineStatus
import cbb.api.v1.ErrorMode
import cbb.api.v1.Event
import cbb.api.v1.GroupDismiss
import cbb.api.v1.GroupKeyLevel
import cbb.api.v1.GroupLeave
import cbb.api.v1.GroupLifetimes
import cbb.api.v1.GroupNotices
import cbb.api.v1.GroupRootChangeSeen
import cbb.api.v1.GroupSnapshot
import cbb.api.v1.GroupSnapshotResult
import cbb.api.v1.HostAttestEvidence
import cbb.api.v1.HostFound
import cbb.api.v1.HostGroupKey
import cbb.api.v1.HostListen
import cbb.api.v1.HostLost
import cbb.api.v1.HostPeriod
import cbb.api.v1.HostPushFace
import cbb.api.v1.HostPushOpening
import cbb.api.v1.HostPushRenewals
import cbb.api.v1.HostPushSend
import cbb.api.v1.HostWait
import cbb.api.v1.KeyLevel
import cbb.api.v1.MediaPart
import cbb.api.v1.MembersRemove
import cbb.api.v1.Notice
import cbb.api.v1.ProcessAnswer
import cbb.api.v1.ProcessClose
import cbb.api.v1.ProcessNext
import cbb.api.v1.ProcessOpen
import cbb.api.v1.ProcessReadInvite
import cbb.api.v1.ProcessState
import cbb.api.v1.Request
import cbb.api.v1.Response
import cbb.api.v1.Standing
import cbb.api.v1.Why
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import okio.ByteString
import okio.ByteString.Companion.decodeBase64
import okio.ByteString.Companion.decodeHex
import okio.ByteString.Companion.toByteString
import tools.cbb.kit.Arrangement
import tools.cbb.kit.CardLink
import tools.cbb.kit.Discovery
import tools.cbb.kit.Engine
import tools.cbb.kit.FoundMember
import tools.cbb.kit.LocalAddresses
import tools.cbb.kit.Member
import tools.cbb.kit.Push
import tools.cbb.kit.Records as KitRecords
import tools.cbb.kit.RecoveryCard
import java.io.File
import java.io.IOException
import java.security.Signature
import java.time.Instant
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicReference

/**
 * The phone's group (docs/protocol.md, section 9), through the app API's
 * engine inside the app (docs/api.md, [Engine]): the engine runs the
 * member, the pairing and the processes on the group in the app's files;
 * the phone keeps its keys in the Keystore and signs for the engine, the
 * root or admin key only after the fingerprint, the face or the screen lock
 * (Keys, Authenticator). It finds the computers with NSD and hands their
 * addresses to the engine, and announces its own home window.
 *
 * The screens' actions run on the main thread and call the engine on
 * Dispatchers.IO; the engine's events come on a thread of their own.
 */
class LiveGroup(private val context: Context, private val file: File = defaultFile(context)) {
    /** A computer refused a command this phone sent it, for the reason it gave. */
    /**
     * A device refused a command (docs/protocol.md, section 15): why is the
     * catalogue's word the app gives advice for (docs/reference/errors.md,
     * "Refused commands"), empty for one it does not know; reason is the
     * device's own text, for the log; device is its ID in hex.
     */
    class CommandRefused(val reason: String, val why: String = "", val device: String = "") : Exception(if (why.isEmpty()) reason else "$why: $reason")

    /** The device a command or a fetch needs is not connected, nor is a hub that passes it on. */
    class NotConnected(message: String, cause: Throwable? = null) : Exception(message, cause)

    /** The images or files of a copy could not be fetched from the connected devices. */
    class Unavailable(message: String, cause: Throwable? = null) : Exception(message, cause)

    /** An admin muted this phone: its copies do not reach the group. */
    class Muted : Exception("an admin muted this phone: its copies do not reach the group")

    /**
     * The computer keeps its keys in a file, which a thief with it can copy
     * and then act as an admin: the user allows it after a warning
     * (docs/protocol.md, section 17).
     */
    class FileKey : Exception("its keys sit in a file")

    /** The computer is a rootless install, which is never an admin (D-79). */
    class Rootless : Exception("it is installed without root")

    /** The group's key level does not let the device's keys be an admin or the root; the root sets another level first. */
    class BelowKeyLevel : Exception("the group's key level does not let these keys in")

    /** The app's folder holds a group made before 0.6, which this version no longer runs (D-126). */
    class Before06 : Exception("this group was made before 0.6: make a new group")

    /** The main device's leave without removingAll while the group has [others]. */
    class RootLeaves(val others: List<String>, cause: Throwable? = null) : Exception("group/root_leaves", cause)

    class Failure(val kind: Kind, cause: Throwable? = null) : Exception(kind.name, cause) {
        enum class Kind { UNREACHABLE, NOT_CONFIRMED, NO_NETWORK, TIMED_OUT, TOO_MANY_WRONG_CODES, NOT_ADMIN, NO_COMPUTERS, NO_SCREEN, NO_WINDOW, TWO_WINDOWS, NO_GROUP, HUB_UNREACHABLE, ONLY_ROOT }
    }

    /** A device of the group, as the screens show it: a computer, or this phone. */
    data class Device(
        val id: String,
        val name: String,
        /** Connected to this phone, or to a computer that is (throughHub). */
        val online: Boolean,
        val role: String = "member",
        /** What a member can do: "admin", "dials" and "hub". */
        val caps: List<String> = emptyList(),
        /** Its system: linux, windows, macos, ios, android or none; null if unknown. */
        val os: String? = null,
        val isSelf: Boolean = false,
        /** An admin: it may add and remove devices. */
        val admin: Boolean = false,
        /** The phone that holds the group's root. */
        val isRoot: Boolean = false,
        /** A computer this phone, the root, can make an admin: it offers an admin key. */
        val canMakeAdmin: Boolean = false,
        /** Its keys sit in a file: a thief with it can copy them. */
        val keysInFile: Boolean = false,
        /** Where its keys are, as the group's records say: "file", "hardware" or "proven"; null if unknown. */
        val keys: String? = null,
        /** It is a rootless install: never an admin or a hub (D-79). */
        val rootless: Boolean = false,
        /** An admin another admin froze: any admin unfreezes or removes it. */
        val frozen: Boolean = false,
        /** What the group knows of its device; this phone's own for itself. */
        val device: Member.DeviceInfo? = null,
        /** The sync mode, this phone's own; "own" for a device whose sync is off. */
        val mode: String? = null,
        /** The quick actions it has on, while it is connected. */
        val actions: List<String> = emptyList(),
        /** The records let it be a hub. */
        val mayHub: Boolean = false,
        /** What this phone may do to it now, as the engine says (Device.actions): "make_hub", "stop_hub" and the rest. */
        val may: List<String> = emptyList(),
        /** A hub that only passes the copies on: none is sealed to it. */
        val forwardOnly: Boolean = false,
        /** Where it stands among the group's hubs, as this phone knows: null when it is none. */
        val hub: HubMark? = null,
        /**
         * Online only through a connected computer, the hub over the internet, which
         * passes commands on to it (docs/protocol.md, section 4, "Reach").
         */
        val throughHub: Boolean = false,
        /** An admin muted it: its copies stay its own (design.md, "Muting a device"). */
        val muted: Hold? = null,
        /** This phone takes no copies from the group for now; only on its own entry. */
        val syncOff: Hold? = null,
    ) {
        /** Whether it is a member with the capability c. */
        fun can(c: String): Boolean = role == "member" && c in caps
    }

    /** A mute or a pause that holds: until when in Unix milliseconds, null for until it is lifted. */
    data class Hold(val until: Long?) {
        companion object {
            /** From Unix milliseconds, 0 for until it is lifted; null for none or one that ended. */
            fun of(ms: Long?, now: Long = System.currentTimeMillis()): Hold? = when {
                ms == null -> null
                ms == 0L -> Hold(null)
                ms > now -> Hold(ms)
                else -> null
            }
        }
    }

    /** A computer as one of the group's hubs, as this phone knows. */
    enum class HubMark {
        HUB,

        /** The hub the phone reaches now. */
        IN_USE,
    }

    /** The recovery sheet of a new group: its QR code and its text, which the app shows once and keeps nowhere. */
    data class RecoverySheet(val qr: String, val text: String)

    /** A device that proved it knows an invitation's secret, which the person admits or not. */
    data class Asking(val device: String, val name: String, val os: String, val fingerprint: String)

    /** The recovery key the person gives to change the root: the sheet's QR code or text, or a YubiKey's PIN. */
    sealed class RecoveryInput {
        data class Qr(val text: String) : RecoveryInput()
        data class Text(val text: String) : RecoveryInput()
        data class Card(val pin: String) : RecoveryInput()
    }

    /**
     * What this phone says about itself: a phone, a tablet or a TV, its
     * Android version and the app's.
     */
    private val ownDevice: Member.DeviceInfo by lazy {
        Member.DeviceInfo(
            form = when {
                Tv.isTv(context) -> "tv"
                context.resources.configuration.smallestScreenWidthDp >= 600 -> "tablet"
                else -> "phone"
            },
            osVersion = Build.VERSION.RELEASE,
            version = runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }.getOrNull(),
        )
    }

    enum class SyncResult { SENT, FETCHED, SWAPPED, NOTHING_NEW }

    private val lock = Any()

    /** The engine; null when it did not start (the log says why). Guarded by lock. */
    private var engine: Engine? = null

    /** Whether the engine runs a group; guarded by lock. */
    private var inGroup = false

    /** The group as the engine said it last; null outside a group. */
    @Volatile private var snapshot: GroupSnapshotResult? = null

    /** This phone's device ID in hex, once it is in a group. */
    @Volatile private var me: String? = null

    /** This phone's standing as the engine said it last. */
    @Volatile private var standing: Standing? = null

    /** How many engines this process opened, for the tests' messages; guarded by lock. */
    private var engineCount = 0

    /** The engine's last log lines, for the tests' messages; guarded by itself. */
    private val engineLog = ArrayDeque<String>()
    private var browser: NsdBrowser? = null
    private var found: Set<FoundMember> = emptySet()

    /**
     * Members' addresses that a debuggable build's instrumented tests hand
     * in (dialInTests), device ID to "host:port": the emulator's network
     * passes no mDNS, so NSD finds no member there; guarded by lock.
     */
    private var testMembers: Map<String, String> = emptyMap()

    /** The members handed to the engine, with the addresses handed; guarded by lock. */
    private var dialing: Map<String, List<String>> = emptyMap()

    /** The engine's events, one after another, off its threads. */
    private val engineEvents = Executors.newSingleThreadExecutor { r -> Thread(r, "engine events").apply { isDaemon = true } }

    /** Reads the push face and renewals the member keeps now and then, which come without an event. */
    private val pushPoll = Executors.newSingleThreadScheduledExecutor { r -> Thread(r, "push").apply { isDaemon = true } }

    /** The engine's folder: the group's set, the clock's mark, the entry points and the copies with images or files. */
    private val nodeDir = File(file.parentFile, "node")

    /** Whether the app is in front: a copy that arrives is put on the clipboard only then. */
    @Volatile private var foreground = false
    private var started = 0 // under lock: the app's started activities

    /**
     * This phone's sync mode (docs/design.md, "Sync modes"), in the file
     * mode beside the group's; shared when there is none.
     */
    private val modeFile = File(file.parentFile, "mode")

    /** This phone as a Bluetooth keyboard for a TV, a tablet or a computer near it. */
    val keyboard = BluetoothKeyboard(context, file.parentFile!!)

    /**
     * The sync mode: own, shared, receive or send; shared when there is
     * none, as a new device syncs. Sync turned off for a while reads as
     * shared once that time passes.
     */
    val syncMode: String
        get() {
            val m = runCatching { modeFile.readText().trim() }.getOrNull()?.takeIf { it in Member.MODES } ?: "shared"
            if (m != "own") return m
            val s = standing ?: return m
            val until = s.sync_off_until_ms
            return if (!s.sync_off || (until > 0 && until <= System.currentTimeMillis())) "shared" else m
        }

    /** Until when an admin muted this phone, 0 for until an admin unmutes it; null while it is not muted. */
    val mutedUntilMS: Long?
        get() = standing?.takeIf { it.muted }?.muted_until_ms?.takeIf { Hold.of(it) != null }

    /** Until when this phone's sync is off, 0 for until its user turns it on; null while it syncs. */
    val syncOffUntilMS: Long?
        get() = if (syncMode != "own") null else (standing?.takeIf { it.sync_off }?.sync_off_until_ms ?: 0L)

    /** Asks for the fingerprint, the face or the screen lock before each signature of the root or admin key. */
    private val authenticator = Authenticator()

    /** The activity that shows the authentication prompt; null while the app is in the background. */
    @Volatile var activity: Context? = null

    /**
     * The app's folder holds a group made before 0.6, which this version
     * no longer runs (D-126): the app says so and offers to leave it; its
     * files stay until the person leaves.
     */
    @Volatile var before06: Boolean = runCatching { file.exists() && !file.readText().contains("\"group06\"") }.getOrDefault(false)
        private set

    val hasGroup: Boolean get() = synchronized(lock) { inGroup }

    /** The group's tag, the first 8 bytes of its ID in hex; null without a group. */
    val groupTag: String? get() = snapshot?.group?.decodeBase64()?.takeIf { it.size >= 8 }?.substring(0, 8)?.hex()

    /** Whether this phone may add and remove devices: the root or an admin. A phone without a group makes one when it adds a computer. */
    val isAdmin: Boolean
        get() = if (!hasGroup) true else snapshot?.role.let { it == EngineHelloResult.Role.ROOT || it == EngineHelloResult.Role.ADMIN }

    /** Whether this phone holds the group's root, which ends conflicts. */
    val isRoot: Boolean get() = hasGroup && snapshot?.role == EngineHelloResult.Role.ROOT

    /** Every device of the group, this phone included. */
    val devices: List<Device>
        get() {
            if (!hasGroup) return emptyList()
            val list = runCatching { call(Request(devices_list = DevicesList(offline = true))).devices_list?.devices }
                .onFailure { Log.w(TAG, "the group's devices", it) }.getOrNull() ?: return emptyList()
            val a = awayState06
            val inUse = a?.hub?.id?.hex()?.takeIf { a.through != null || list.any { d -> d.id == a.hub?.id && d.online && !d.through_hub } }
            val root = isRoot
            return list.map { d ->
                val id = d.id.hex()
                val self = d.self
                Device(
                    id = id, name = d.display_name.ifEmpty { d.name }, online = self || d.online,
                    role = when (d.kind) {
                        DeviceKind.PHONE -> "phone"
                        DeviceKind.WATCH -> "watch"
                        else -> "member"
                    },
                    os = d.os.ifEmpty { null }, isSelf = self, admin = d.admin, isRoot = d.root,
                    canMakeAdmin = root && !self && d.offers_admin,
                    keysInFile = d.key == KeyLevel.KEY_FILES,
                    keys = when (d.key) {
                        KeyLevel.KEY_FILES -> "file"
                        KeyLevel.KEY_HARDWARE -> "hardware"
                        KeyLevel.KEY_PROVEN -> "proven"
                        else -> null
                    },
                    rootless = d.rootless, frozen = d.frozen,
                    device = if (self) ownDevice.cleaned else Member.DeviceInfo(osVersion = d.os_version.ifEmpty { null }, version = d.version.ifEmpty { null }).cleaned,
                    mode = if (self) syncMode else if (d.standing?.sync_off == true) "own" else null,
                    hub = when {
                        inUse == id -> HubMark.IN_USE
                        d.hub_rank > 0 -> HubMark.HUB
                        else -> null
                    },
                    throughHub = !self && d.through_hub,
                    muted = if (self) Hold.of(mutedUntilMS) else d.standing?.takeIf { it.muted }?.let { Hold.of(it.muted_until_ms) },
                    syncOff = if (self) syncOffUntilMS?.let(Hold::of) else null,
                    may = d.actions,
                )
            }
        }

    val computers: List<Device> get() = devices.filter { !it.isSelf }

    /**
     * The device tiles as the member keeps them, with the user's change op
     * applied first (docs/apps.md, "What the member shows"); null outside a
     * group. A change that does not fit throws and changes nothing.
     */
    fun view(op: Arrangement.Op? = null): Arrangement.View? {
        if (!hasGroup) return null
        val r = if (op == null) call(Request(devices_view = DevicesView())) else call(Request(devices_arrange = Arrangement.request(op)))
        return r.devices_view?.let(Arrangement::view)
    }

    // Keys

    /** Makes this phone's own key, which proves it to the other devices, unless it has one. */
    fun prepare() {
        memberSigner()
    }

    private fun memberSigner(): KeystoreSigner = Keys.loadOrCreate(context, Keys.MEMBER)

    /**
     * Outside a group, the member key a group knew goes once, so the phone
     * joins again as a new device: removing its old record revoked that
     * key, and a group refuses a revoked key. Leaving deletes it as well;
     * this covers a phone that left before leaving did. A key made outside
     * any group is kept until the phone is in one.
     */
    private fun renewKeyOutsideGroup() {
        val prefs = context.getSharedPreferences("keys", Context.MODE_PRIVATE)
        if (file.exists() || File(nodeDir, GROUP_FILE).exists()) {
            if (prefs.contains(KEY_UNUSED)) prefs.edit().remove(KEY_UNUSED).commit()
            return
        }
        if (prefs.getBoolean(KEY_UNUSED, false)) return
        runCatching { Keys.remove(Keys.MEMBER) }.onFailure { Log.w(TAG, "deleting the member key outside a group", it) }
        prefs.edit().putBoolean(KEY_UNUSED, true).commit()
    }

    /**
     * What a group key signs for: an action the person asked for, whose
     * every signature asks with reason; prompts counts them.
     */
    private class Signing(val reason: Int, val subtitle: String?, val prompts: Prompts)

    /** The actions the group key signs for now; none while the person asked for nothing, and then the group key signs nothing. */
    private val signing = Permits<Signing>()

    private fun allow(s: Signing): Signing = signing.allow(s)

    private fun disallow(s: Signing) = signing.disallow(s)

    /**
     * Runs block on Dispatchers.IO while the group key may sign for the
     * person's action reason, each signature after the fingerprint, the
     * face or the screen lock.
     */
    private suspend fun <T> asking(reason: Int, subtitle: String? = null, prompts: Prompts = Prompts(), block: () -> T): T {
        if (activity == null) throw Failure(Failure.Kind.NO_SCREEN)
        return withContext(Dispatchers.IO) {
            val s = allow(Signing(reason, subtitle, prompts))
            try {
                block()
            } finally {
                disallow(s)
            }
        }
    }

    /** The key under alias, made now when there is none, whose every signature asks with reason. */
    private fun authorized(alias: String, reason: Int, subtitle: String? = null, prompts: Prompts = Prompts()): KeystoreSigner =
        Keys.loadOrCreateAuthorized(context, alias, authorize = prompter(reason, subtitle, prompts))

    /** A new root key for the group tagged tag, replacing one left from before. */
    private fun newRootKey(tag: String): KeystoreSigner = Keys.create(context, Keys.ROOT, tag)

    /**
     * The prompts of one action, counted so that each says which it is
     * ("Signature 2 of 5"): total is how many signatures the action makes,
     * null when that is not fixed, and then the second and later say their
     * number alone.
     */
    private class Prompts(val total: Int? = null) {
        val made = AtomicInteger(0)
    }

    /** Asks the user, on the activity open now, for one signature. */
    private fun prompter(reason: Int, subtitle: String?, prompts: Prompts): (Signature?) -> Signature? = { s ->
        val ui = activity ?: throw Failure(Failure.Kind.NO_SCREEN)
        val n = prompts.made.incrementAndGet()
        val total = prompts.total
        // A timed key asks once for all of them (s null): no count then.
        val which = when {
            s == null -> null
            total != null && total > 1 && n <= total -> ui.getString(R.string.signature_of, n, total)
            n > 1 -> ui.getString(R.string.signature_n, n)
            else -> null
        }
        authenticator.authorize(ui, ui.getString(reason), listOfNotNull(subtitle, which).joinToString(" · ").ifEmpty { null }, s)
    }

    /** The YubiKey the engine reaches through host.transmit now; null outside a card step. */
    @Volatile private var card: CardLink? = null

    /** What the phone does for the engine (Engine.Host). */
    private inner class Host : Engine.Host {
        override fun sign(key: ByteArray, digest: ByteArray): ByteArray {
            val member = memberSigner()
            if (point(member.publicKeyDER).contentEquals(key)) return member.signDigest(digest)
            val alias = listOf(Keys.ROOT, Keys.ADMIN).firstOrNull { a -> Keys.load(a)?.let { point(it.publicKeyDER).contentEquals(key) } == true }
                ?: throw IllegalStateException("the engine named a key this phone does not have")
            val s = signing.latest() ?: throw IllegalStateException("the group's key signs only for an action the person asked for")
            return authorized(alias, s.reason, s.subtitle, s.prompts).signDigest(digest)
        }

        override fun event(event: Event) {
            engineEvents.execute { onEvent(event) }
        }

        override fun log(line: String) {
            Log.i(TAG, "engine: $line")
            synchronized(engineLog) {
                engineLog.addLast(line)
                if (engineLog.size > ENGINE_LOG_LINES) engineLog.removeFirst()
            }
        }

        override fun transmit(apdu: ByteArray, cap: Int): ByteArray? = when (val c = card) {
            null -> null
            is CardLink.Apdu -> c.card.transmit(apdu)
            is CardLink.Ccid -> if (apdu.isNotEmpty()) {
                c.bulk.write(apdu)
                ByteArray(0)
            } else {
                c.bulk.read(cap)
            }
        }
    }

    /** Sends request to the engine; its error answer throws Engine.Failure. On the caller's IO thread. */
    private fun call(request: Request): Response {
        val e = synchronized(lock) { engine } ?: throw Failure(Failure.Kind.UNREACHABLE)
        return e.call(request)
    }

    /**
     * The key that wraps the engine folder's local key (EngineConfig.folder_key,
     * 32 bytes), kept beside the folder sealed by a Keystore key that never
     * leaves the phone, so that the folder alone opens nothing. Empty when the
     * Keystore cannot open it now: the engine then opens nothing a key
     * wrapped, and a key is never made over one that did not open.
     */
    private fun folderKey(): ByteArray {
        val sealed = SealedFile(File(file.parentFile, FOLDER_KEY_FILE), FOLDER_KEY_ALIAS)
        return try {
            sealed.read()?.takeIf { it.size == 32 } ?: ByteArray(32).also {
                java.security.SecureRandom().nextBytes(it)
                sealed.write(it)
            }
        } catch (x: Exception) {
            Log.e(TAG, "the folder's key", x)
            ByteArray(0)
        }
    }

    /** Opens the engine on the app's folder and, when it runs a group, starts finding the computers. */
    private fun open() {
        renewKeyOutsideGroup()
        val member = runCatching { memberSigner() }.onFailure { Log.e(TAG, "this phone's key", it) }.getOrNull() ?: return
        nodeDir.mkdirs()
        val config = EngineConfig(
            dir = nodeDir.path, name = validName(deviceName), os = "android", os_version = Build.VERSION.RELEASE,
            version = ownDevice.version ?: "", errors = if (Settings(context).showsErrorDetails) ErrorMode.DEBUG else ErrorMode.RELEASE,
            device_key = point(member.publicKeyDER).toByteString(), host = listOf("recovery.card", "push", "attest"), no_mdns = true,
            folder_key = folderKey().toByteString(),
        )
        val e = try {
            Engine.open(config, Host())
        } catch (x: Exception) {
            Log.e(TAG, "the engine did not start", x)
            return
        }
        val hello = runCatching { e.call(Request(engine_hello = EngineHello(app = "android", app_version = ownDevice.version ?: ""))).engine_hello }
            .onFailure { Log.e(TAG, "the engine's hello", it) }.getOrNull()
        synchronized(lock) {
            engine = e
            engineCount++
            inGroup = hello?.in_group == true
        }
        Log.i(TAG, "engine #$engineCount open, in a group: ${hello?.in_group}")
        if (hello?.in_group == true) joined()
    }

    /**
     * The engine runs a group now, made or joined or kept from before: the
     * phone notes the group, hands the engine the group's key it holds,
     * its key's attestation and the push registration, and finds the
     * computers.
     */
    private fun joined() {
        synchronized(lock) { inGroup = true }
        refresh()
        handGroupKey()
        runCatching { call(Request(host_attest_evidence = HostAttestEvidence(evidence = ownEvidence()))) }
            .onFailure { Log.w(TAG, "handing the engine the attestation", it) }
        PushSetup.sink = { f ->
            runCatching { call(Request(host_push_send = HostPushSend(frame = (f ?: ByteArray(0)).toByteString()))) }
                .onFailure { Log.w(TAG, "handing the engine a push", it) }
        }
        runCatching { call(Request(host_push_send = HostPushSend(frame = (PushSetup.frame(context) ?: ByteArray(0)).toByteString()))) }
            .onFailure { Log.w(TAG, "handing the engine the push registration", it) }
        startBrowsing()
        val e = synchronized(lock) { engine }
        pushPoll.schedule(object : Runnable {
            override fun run() {
                if (synchronized(lock) { engine } !== e || !hasGroup) return
                takeRenewals()
                pushPoll.schedule(this, PUSH_POLL_MS, java.util.concurrent.TimeUnit.MILLISECONDS)
            }
        }, PUSH_POLL_MS, java.util.concurrent.TimeUnit.MILLISECONDS)
    }

    /** Reads the group, this phone's ID and its standing from the engine again. */
    private fun refresh() {
        snapshot = runCatching { call(Request(group_snapshot = GroupSnapshot())).group_snapshot }
            .onFailure { Log.w(TAG, "the group's state", it) }.getOrNull()
        me = runCatching { call(Request(engine_status = EngineStatus())).engine_status?.device?.id?.hex() }.getOrNull() ?: me
        standing = runCatching { call(Request(clip_standing = ClipStanding())).standing }.getOrNull() ?: standing
        runCatching { call(Request(devices_list = DevicesList(offline = true))).devices_list?.devices }.getOrNull()?.let { list ->
            val computers = list.filter { !it.self && it.kind != DeviceKind.PHONE && it.kind != DeviceKind.WATCH }.map { it.id.hex() }.toSet()
            if (computers != groupComputers) {
                groupComputers = computers
                // One an open window kept back is dialed now.
                relay(groupTag)
            }
        }
    }

    /**
     * The group's computers as the records name them, in hex: one that
     * announces an open pairing window is still dialed, since its member
     * port takes members beside the device that pairs. Android's NSD reads
     * an announcement once, so one skipped while its window was open, as
     * right after this phone joined by it, would stay unknown.
     */
    @Volatile private var groupComputers: Set<String> = emptySet()

    /**
     * Hands the engine the group's key this phone holds by its role: the
     * root key on the root, the admin key on an admin and on a member,
     * which the engine offers to the root so that the root can make the
     * phone an admin (D-141). A key the root took back gives way to a new
     * one; the offer's proof, signed once a key, waits for the person while
     * the app is in front (offerAdminKey).
     */
    private fun handGroupKey(renewed: Boolean = false) {
        val alias = when (snapshot?.role) {
            EngineHelloResult.Role.ROOT -> Keys.ROOT
            EngineHelloResult.Role.ADMIN, EngineHelloResult.Role.MEMBER -> Keys.ADMIN
            else -> null
        }
        val key = alias?.let { a -> Keys.load(a) ?: if (a == Keys.ADMIN) authorized(a, R.string.reason_add) else null }
        val offer = snapshot?.role == EngineHelloResult.Role.MEMBER
        runCatching { call(Request(host_group_key = HostGroupKey(key = key?.let { point(it.publicKeyDER).toByteString() } ?: ByteString.EMPTY, offer = offer))) }
            .onSuccess { offerWaits = false }
            .onFailure { e ->
                val code = (e as? Engine.Failure)?.error?.code
                when {
                    code == "admin/taken_back" && !renewed -> {
                        Log.i(TAG, "the group's root took the admin key back: making a new one")
                        runCatching { Keys.remove(Keys.ADMIN) }.onFailure { Log.w(TAG, "removing the admin key", it) }
                        handGroupKey(renewed = true)
                    }
                    code == "admin/locked" -> {
                        offerWaits = true
                        offerAdminKey()
                    }
                    else -> Log.w(TAG, "handing the engine the group's key", e)
                }
            }
    }

    /** Whether this phone's admin key waits for the person to sign its offer to the root. */
    @Volatile private var offerWaits = false

    /** Whether this run of the app asked for the offer already: one who cancels is asked again on the next start. */
    @Volatile private var offerAsked = false

    /** Signs the admin key's offer to the root after the person allows it, once a run and only while the app is in front. Blocks. */
    private fun offerAdminKey() {
        if (!offerWaits || offerAsked || !foreground || activity == null) return
        val key = Keys.load(Keys.ADMIN) ?: return
        offerAsked = true
        val s = allow(Signing(R.string.reason_offer_admin, null, Prompts()))
        try {
            call(Request(host_group_key = HostGroupKey(key = point(key.publicKeyDER).toByteString(), offer = true)))
            offerWaits = false
        } catch (e: Exception) {
            Log.w(TAG, "offering the admin key to the root", e)
        } finally {
            disallow(s)
        }
    }

    /** Handles an event of the engine, on the events' thread. */
    private fun onEvent(e: Event) {
        when {
            e.clip_arrived != null -> copyArrived(e.clip_arrived!!)
            e.clip_standing != null -> standingChanged(e.clip_standing!!)
            e.group_changed != null -> {
                val before = snapshot?.role
                snapshot = e.group_changed
                if (e.group_changed?.role != before) handGroupKey()
                onRecords?.invoke()
            }
            e.group_notice != null -> {
                Log.i(TAG, "a notice about the group: ${e.group_notice?.kind}")
                onRecords?.invoke()
            }
            // Every device shows it until the person saw it, and nobody turns it off.
            e.group_root_changed != null -> {
                val r = e.group_root_changed!!
                Log.w(TAG, "the group's root changed (step ${r.root_generation})")
                rootChanged = RootChange(nameOf(r.from?.id?.hex() ?: ""), nameOf(r.to?.id?.hex() ?: ""), r.root_generation)
                refresh()
                handGroupKey()
                onRecords?.invoke()
            }
            // The member broke; the engine starts it again by itself.
            e.engine_bug != null -> {
                val b = e.engine_bug!!
                Log.e(TAG, "the engine broke: ${b.code}: ${b.details}")
                onPanic?.invoke(b.details.ifEmpty { b.message })
            }
            e.engine_log != null -> Unit
        }
    }

    /** An admin muted or unmuted this phone, or turned its sync off or on; the phone shows it. */
    private fun standingChanged(s: Standing) {
        val before = standing
        standing = s
        if (before != null && before.sync_off != s.sync_off) {
            // An admin's command: the phone keeps the mode it means.
            if (s.sync_off) {
                runCatching { setOwnMode("own", tell = false) }.onFailure { Log.w(TAG, "turning sync off", it) }
            } else if (syncModeFile() == "own") {
                runCatching { setOwnMode("shared", tell = false) }.onFailure { Log.w(TAG, "turning sync on", it) }
            }
            Log.i(TAG, "${s.by_?.name ?: "this phone"} turned sync ${if (s.sync_off) "off" else "on"} here")
            onModeChanged?.invoke()
        }
        if (before?.muted != s.muted) Log.i(TAG, "${s.by_?.name ?: "an admin"} ${if (s.muted) "muted" else "unmuted"} this phone")
    }

    private fun syncModeFile(): String? = runCatching { modeFile.readText().trim() }.getOrNull()

    // Making and joining

    /** The creation of the group still waiting for the recovery sheet to be kept; null when none waits. */
    @Volatile private var creating: String? = null

    /**
     * Makes a group of 0.6 on this phone (docs/apps.md, "Making a group"):
     * a new root key, the engine writes this phone's record under it and
     * keeps the set, and the group runs at once. Answers the recovery
     * sheet, which the app shows once and keeps nowhere; [sheetKept] or
     * [sealOnCard] ends the creation.
     */
    suspend fun newGroup06(): RecoverySheet {
        check(!hasGroup) { "this phone is in a group already" }
        Log.i(TAG, "making a group of 0.6")
        val root = withContext(Dispatchers.IO) { newRootKey("") }
        return asking(R.string.reason_add, prompts = Prompts(1)) {
            call(Request(host_group_key = HostGroupKey(key = point(root.publicKeyDER).toByteString())))
            val opened = call(Request(process_open = ProcessOpen(create_group = ProcessOpen.CreateGroup(name = validName(deviceName))))).process_open
                ?: throw Failure(Failure.Kind.UNREACHABLE)
            val st = opened.state
            st?.failed?.let { throw Engine.Failure(it.error ?: cbb.api.v1.Error(message = "the group was not made")) }
            val sheet = st?.show_recovery ?: throw Failure(Failure.Kind.UNREACHABLE)
            creating = opened.process
            newDeviceMode()
            joined()
            Log.i(TAG, "made the group")
            RecoverySheet(sheet.qr, sheet.text.flatMap { it.split(" ") }.joinToString("-"))
        }
    }

    /** The person kept the new group's recovery sheet, or chose to have no copy: the creation ends. */
    fun sheetKept() {
        val p = creating ?: return
        creating = null
        runCatching { call(Request(process_answer = ProcessAnswer(process = p, saved = true))) }
            .onFailure { Log.w(TAG, "ending the group's creation", it) }
        // Let go of the process, and of the recovery key with it.
        runCatching { call(Request(process_close = ProcessClose(process = p))) }
            .onFailure { Log.w(TAG, "closing the group's creation", it) }
    }

    /**
     * Opens this phone's home window on a group of 0.6 (docs/protocol.md,
     * "Pairing in 0.6"): the member port listens, the window is announced
     * by NSD, and shown gets the QR code and the six digits. A device that
     * dials proves the digits; nobody is asked. Returns the name of the
     * device that joined; the window closes when it does, when its time is
     * up, after three wrong codes, or when the caller is cancelled.
     */
    suspend fun openWindow(shown: (qr: String, digits: String) -> Unit): String {
        if (!hasGroup || !isAdmin) throw Failure(Failure.Kind.NO_GROUP)
        if (activity == null) throw Failure(Failure.Kind.NO_SCREEN)
        // The device that joins gets its record signed with the group's key, while the window is open.
        val sign = allow(Signing(R.string.reason_add, null, Prompts(1)))
        val (opened, port) = try {
            withContext(Dispatchers.IO) {
                val port = listen() ?: throw Failure(Failure.Kind.UNREACHABLE)
                val hosts = LocalAddresses.current()
                if (hosts.isEmpty()) throw Failure(Failure.Kind.NO_NETWORK)
                val o = call(Request(process_open = ProcessOpen(add_device = ProcessOpen.AddDevice(addrs = hosts)))).process_open
                    ?: throw Failure(Failure.Kind.UNREACHABLE)
                o to port
            }
        } catch (e: Exception) {
            disallow(sign)
            throw e
        }
        val p = opened.process
        var announced: NsdPublisher? = null
        try {
            var st = opened.state ?: throw Failure(Failure.Kind.UNREACHABLE)
            var version = st.version
            while (true) {
                st.show_code?.let { c ->
                    if (announced == null) {
                        val a = c.announce
                        val txt = Discovery.windowTXT(groupTag ?: "", a?.fingerprint ?: "", a?.window ?: "")
                        announced = NsdPublisher(context, me ?: "", a?.port?.takeIf { it > 0 } ?: port, txt).also { it.start() }
                        Log.i(TAG, "the window is open on port $port")
                        shown(c.qr, c.digits)
                    }
                }
                st.done?.let { return it.device?.name ?: "" }
                st.failed?.let { f ->
                    if (!f.retry) throw Engine.Failure(f.error ?: cbb.api.v1.Error(message = "the window failed"))
                    Log.w(TAG, "a device did not join through the window: ${f.error?.code}")
                }
                st.closed?.let { throw Failure(Failure.Kind.TIMED_OUT) }
                st = withContext(Dispatchers.IO) { next(p, version) }
                version = st.version
            }
        } finally {
            disallow(sign)
            withContext(NonCancellable + Dispatchers.IO) {
                closeProcess(p)
                announced?.stop()
            }
        }
    }

    /**
     * Joins a group of 0.6 by a home window's QR code, or by the six digits
     * the person typed (qr empty: the one window NSD finds): this phone
     * dials, proves the digits, and the group runs once it is in.
     */
    suspend fun joinByWindow(qr: String, digits: String = "") {
        if (hasGroup) return
        val code = qr.ifEmpty { findHomeWindow(digits) }
        offeringAdminKey {
            val opened = withContext(Dispatchers.IO) {
                call(Request(process_open = ProcessOpen(join = ProcessOpen.Join(qr = code, name = validName(deviceName))))).process_open
            } ?: throw Failure(Failure.Kind.UNREACHABLE)
            follow(opened.process, opened.state, invite = false) {}
        }
    }

    /**
     * Runs a join with this phone's admin key handed to the engine, so that
     * the phone offers it to the group as it joins and the root can make it
     * an admin (D-141). The person allows the key once first, which covers
     * the join's signatures (Keys.KEEP_SECONDS); one who declines joins all
     * the same, offering none.
     */
    private suspend fun offeringAdminKey(join: suspend () -> Unit) {
        val handed = activity != null && withContext(Dispatchers.IO) {
            runCatching {
                val key = authorized(Keys.ADMIN, R.string.reason_offer_admin)
                key.signDigest(ByteArray(32))
                call(Request(host_group_key = HostGroupKey(key = point(key.publicKeyDER).toByteString())))
            }.onFailure { Log.i(TAG, "joining without an admin key", it) }.isSuccess
        }
        if (!handed) return join()
        val s = allow(Signing(R.string.reason_offer_admin, null, Prompts()))
        try {
            join()
        } catch (e: Throwable) {
            withContext(NonCancellable + Dispatchers.IO) { runCatching { call(Request(host_group_key = HostGroupKey())) } }
            throw e
        } finally {
            disallow(s)
        }
    }

    /**
     * Joins a group of 0.6 from afar by a remote invitation's text
     * (docs/protocol.md, section 12): this phone dials the hub through the
     * invitation's guest tunnel and shows its fingerprint (shown) for the
     * inviting admin to compare; once admitted, the group runs. A hub that
     * never answered is HUB_UNREACHABLE.
     */
    suspend fun joinByInvite(text: String, shown: (String) -> Unit) {
        if (hasGroup) return
        offeringAdminKey {
            val opened = withContext(Dispatchers.IO) {
                call(Request(process_open = ProcessOpen(join = ProcessOpen.Join(invite = text, name = validName(deviceName), consent = true)))).process_open
            } ?: throw Failure(Failure.Kind.UNREACHABLE)
            follow(opened.process, opened.state, invite = true, shown)
        }
    }

    /** Follows a joining process to its end: on done the group runs here; by an invitation, a hub that never answered is HUB_UNREACHABLE. */
    private suspend fun follow(p: String, first: ProcessState?, invite: Boolean, shown: (String) -> Unit) {
        try {
            var st = first ?: throw Failure(Failure.Kind.UNREACHABLE)
            var answered = false
            var fingerprint = ""
            while (true) {
                st.show_fingerprint?.let { if (it.fingerprint != fingerprint) shown(it.fingerprint.also { f -> fingerprint = f }) }
                answered = answered || st.connecting != null || st.confirm != null || st.sent_to_root != null
                st.done?.let {
                    withContext(Dispatchers.IO) {
                        newDeviceMode()
                        joined()
                    }
                    return
                }
                st.failed?.let { f ->
                    val e = Engine.Failure(f.error ?: cbb.api.v1.Error(message = "joining failed"))
                    if (!f.retry) throw if (invite && !answered) Failure(Failure.Kind.HUB_UNREACHABLE, e) else e
                }
                st.closed?.let { throw Failure(Failure.Kind.TIMED_OUT) }
                val v = st.version
                st = withContext(Dispatchers.IO) { next(p, v) }
            }
        } finally {
            withContext(NonCancellable + Dispatchers.IO) { closeProcess(p) }
        }
    }

    /** The process p's next state after version, or the same after a second. */
    private fun next(p: String, version: Long): ProcessState =
        call(Request(process_next = ProcessNext(process = p, version = version, timeout_ms = 1000))).process_state
            ?: throw Failure(Failure.Kind.UNREACHABLE)

    private fun closeProcess(p: String) {
        runCatching { call(Request(process_close = ProcessClose(process = p))) }.onFailure { Log.w(TAG, "closing the process $p", it) }
    }

    /**
     * Opens the member port for the home window: the computers' port when
     * it is free, else any; null, with the reason in the log, when it
     * cannot listen.
     */
    private fun listen(): Int? =
        runCatching { call(Request(host_listen = HostListen(port = MEMBER_PORT))).host_listen?.port }
            .recoverCatching { call(Request(host_listen = HostListen(port = 0))).host_listen?.port }
            .onFailure { Log.w(TAG, "the phone cannot listen for members", it) }.getOrNull()

    /**
     * The QR code text of the one home window NSD finds (p=1 with its ID
     * and key hash), with the six digits the person typed from its screen.
     */
    private suspend fun findHomeWindow(digits: String): String {
        val windows = AtomicReference<Set<FoundMember>>(emptySet())
        val b = NsdBrowser(context) { members -> windows.set(members.filter { it.pairing && it.windowID != null && it.fingerprint != null }.toSet()) }
        try {
            b.start()
            withTimeoutOrNull(BROWSE_MS) {
                while (windows.get().isEmpty()) delay(100)
            } ?: throw Failure(Failure.Kind.NO_WINDOW)
            delay(PAIRING_SETTLE_MS)
            val found = windows.get()
            if (found.size > 1) throw Failure(Failure.Kind.TWO_WINDOWS)
            val w = found.first()
            val a = b.address(w.device) ?: throw Failure(Failure.Kind.NO_WINDOW)
            val host = a.address.hostAddress?.substringBefore('%') ?: throw Failure(Failure.Kind.NO_WINDOW)
            return Discovery.windowLink(hostPort(host, a.port), w.fingerprint!!, w.windowID!!, digits.filter { it.isDigit() })
        } finally {
            b.stop()
        }
    }

    /**
     * Checks a remote invitation's text before the person joins by it: text
     * that is no invitation throws Engine.Failure with the code
     * join/not_invite. Any device joins by an invitation.
     */
    fun readInvite(text: String) {
        call(Request(process_read_invite = ProcessReadInvite(invite = text)))
    }

    // Inviting from afar

    /** An open remote invitation: its text, as a file of one line holds it, when it expires, and how to cancel it. */
    class Invitation(val text: String, val expires: Instant, val cancel: () -> Unit)

    /**
     * Opens a remote invitation through a hub of the group
     * (docs/protocol.md, section 12, "Through the hub"), for one device, for
     * lifetimeS seconds. ask asks the user whether to admit a device that
     * proved it knows the secret, showing its name and fingerprint; on yes
     * the user unlocks the group's key. ended gets the admitted device's
     * name, or why the invitation ended without one.
     */
    fun invite(lifetimeS: Int, ask: suspend (Asking) -> Boolean, ended: (Result<String>) -> Unit): Invitation {
        if (!hasGroup || !isAdmin) throw Failure(Failure.Kind.NOT_ADMIN)
        val opened = call(Request(process_open = ProcessOpen(invite = ProcessOpen.Invite(expires_s = lifetimeS)))).process_open
            ?: throw Failure(Failure.Kind.UNREACHABLE)
        val p = opened.process
        var st = opened.state ?: throw Failure(Failure.Kind.UNREACHABLE)
        while (st.show_code == null) {
            st.failed?.let { throw Engine.Failure(it.error ?: cbb.api.v1.Error(message = "the invitation did not open")) }
            st = next(p, st.version)
        }
        val code = st.show_code!!
        val first = st
        Thread({
            var s = first
            // The invitation's own permission to sign, once the user admitted a device.
            var mine: Signing? = null
            try {
                while (true) {
                    s.confirm?.let { c ->
                        // The window waits for the user, up to the 5 minutes the device waits.
                        val yes = runBlocking { ask(Asking("", c.name, c.os, c.fingerprint)) && activity != null }
                        if (yes && mine == null) mine = allow(Signing(R.string.reason_add, null, Prompts()))
                        // The version of the question asked, so that a late answer never answers the
                        // next device's.
                        call(Request(process_answer = ProcessAnswer(process = p, confirm = yes, version = s.version)))
                    }
                    s.done?.let {
                        ended(Result.success(it.device?.name ?: ""))
                        return@Thread
                    }
                    s.failed?.let { f ->
                        if (!f.retry) {
                            ended(Result.failure(Engine.Failure(f.error ?: cbb.api.v1.Error(message = "the invitation ended"))))
                            return@Thread
                        }
                    }
                    if (s.closed != null) {
                        ended(Result.failure(Failure(Failure.Kind.TIMED_OUT)))
                        return@Thread
                    }
                    s = next(p, s.version)
                }
            } catch (e: Exception) {
                ended(Result.failure(e))
            } finally {
                mine?.let(::disallow)
                closeProcess(p)
            }
        }, "invitation").apply { isDaemon = true }.start()
        val expires = if (code.expires_ms > 0) Instant.ofEpochMilli(code.expires_ms) else Instant.now().plusSeconds(lifetimeS.toLong())
        return Invitation(code.invite, expires) { Thread { closeProcess(p) }.start() }
    }

    // Internet

    /**
     * Sync over the internet as the member runs it: the hub the phone reaches
     * and the link to the group's relay; null outside a group.
     */
    val awayState06: Away?
        get() = if (!hasGroup) null else runCatching { call(Request(away_status = AwayStatus())).away }
            .onFailure { Log.w(TAG, "reading where sync over the internet stands", it) }.getOrNull()

    /** Whether the member reaches device now, on the local network or by any way. */
    fun reaches(device: String): Boolean = devices.any { it.id == device && it.online && !it.isSelf }

    /** Turns sync over the internet on or off in the member; on means the person agreed to reach a server on the internet. */
    fun setAwayFromHome(on: Boolean) {
        call(Request(away_set = AwaySet(on = on, consent = on)))
    }

    /**
     * Tells the group an activity of the app came to the front (on) or
     * stopped. It counts them: a finished activity may
     * stop after the next one started, and the app is in front while one is.
     */
    fun setForeground(on: Boolean) {
        foreground = synchronized(lock) {
            started = maxOf(0, started + if (on) 1 else -1)
            started > 0
        }
        if (foreground && offerWaits) engineEvents.execute { offerAdminKey() }
    }

    /** Why the phone does not sync (docs/apps.md, "Why it does not sync"): the member's reasons. Blocks. */
    fun why(): List<Why> {
        if (!hasGroup) return listOf(Why(code = "not_in_group", level = Why.Level.STOP))
        return runCatching { call(Request(devices_why = DevicesWhy())).devices_why?.why }.getOrNull().orEmpty()
    }

    init {
        open()
    }

    /** This phone's name for the other devices: the one in the system's settings, else the model. */
    val deviceName: String
        get() = SystemSettings.Global.getString(context.contentResolver, SystemSettings.Global.DEVICE_NAME)?.takeIf { it.isNotBlank() }
            ?: Build.MODEL

    // Admin actions

    /**
     * Removes a device from the group: a revocation signed with this
     * phone's root or admin key, sent to every connected computer, which
     * refuse the device from then on.
     */
    suspend fun remove(id: String) {
        admin(R.string.reason_remove) { call(Request(members_remove = MembersRemove(device = id.decodeHex()))) }
    }

    /** Whether the group removed this phone: its devices no longer list it. The app then offers to leave. */
    val removed: Boolean
        get() {
            if (!hasGroup) return false
            val list = devices
            return list.isNotEmpty() && list.none { it.isSelf }
        }

    /**
     * Takes this phone out of its group (D-83, docs/design.md, "Leaving the
     * group"): the engine stops and deletes the group's files, and the
     * phone deletes its keys, its member key among them, and the tunnel's
     * settings; the sync mode and the other settings stay. The phone joins
     * again as a new device. The main device leaves alone, or with
     * [removingAll] by removing every other device first, a watch too,
     * signed with its root key after the fingerprint; the engine refuses it
     * otherwise and names the others ([RootLeaves]). Gives the devices
     * removed that were not connected: they keep the group until each one
     * leaves it. The group keeps listing a phone that was no main device
     * until an admin removes it.
     */
    suspend fun leave(removingAll: Boolean = false): List<String> {
        if (!hasGroup && !before06) throw Failure(Failure.Kind.NO_GROUP)
        var missed = emptyList<String>()
        if (hasGroup) {
            val l = GroupLeave(remove_all = removingAll)
            try {
                if (removingAll) {
                    val left = asking(R.string.reason_leave_remove_all) { call(Request(group_leave = l)).group_leave }
                    missed = left?.removed.orEmpty().filter { it !in left?.reached.orEmpty() }
                } else {
                    withContext(Dispatchers.IO) { call(Request(group_leave = l)) }
                }
            } catch (e: Engine.Failure) {
                if (e.code == "group/root_leaves") throw RootLeaves(e.error.details.split("\n").filter { it.isNotEmpty() }, e)
                throw e
            }
        }
        val b = synchronized(lock) {
            browser.also {
                browser = null
                dialing = emptyMap()
                inGroup = false
            }
        }
        b?.stop()
        snapshot = null
        me = null
        file.delete()
        before06 = false
        // What a phone of a group from before 0.6 kept beside it goes too (D-126).
        File(file.parentFile, "credentials.json").delete()
        File(file.parentFile, "entries.json").delete()
        File(file.parentFile, "mute.json").delete()
        SealedFile(File(file.parentFile, "seal-secret"), "cbb.seal").delete()
        File(context.filesDir, "attest-status").deleteRecursively()
        runCatching { call(Request(host_group_key = HostGroupKey())) }.onFailure { Log.w(TAG, "clearing the group's key", it) }
        synchronized(lock) { engine.also { engine = null } }?.close()
        // The member key goes too: removing the phone's record revokes it,
        // so a phone that joined again with it would be refused.
        for (alias in listOf(Keys.ROOT, Keys.ADMIN, Keys.MEMBER)) {
            runCatching { Keys.remove(alias) }.onFailure { Log.w(TAG, "removing the key $alias", it) }
        }
        runCatching { Keys.clearPeriodKeys() }.onFailure { Log.w(TAG, "removing the period keys", it) }
        Log.i(TAG, "this phone left its group: its keys and the group's files are deleted")
        // A new member key for the next group: the engine opens again on it.
        open()
        return missed
    }

    /** Gives a device another name (docs/protocol.md, section 10): its record again, signed with this phone's root or admin key. */
    suspend fun rename(id: String, name: String) {
        admin(R.string.reason_rename) { call(Request(devices_display_name = DevicesDisplayName(device = id.decodeHex(), name = name))) }
    }

    /** Unfreezes an admin that another admin froze: a thaw record signed with this phone's root or admin key. */
    suspend fun unfreeze(id: String) {
        admin(R.string.reason_unfreeze) { call(Request(admins_thaw = AdminsThaw(device = id.decodeHex()))) }
    }

    /** Freezes an admin computer, as one does with a stolen one. */
    suspend fun freeze(id: String) {
        admin(R.string.reason_freeze) { call(Request(admins_freeze = AdminsFreeze(device = id.decodeHex()))) }
    }

    /** Makes a computer a hub, through the project's forwarder or at addrs on port; the computer answers. */
    suspend fun makeHub(id: String, addrs: List<String> = emptyList(), port: Int = 0) {
        admin(R.string.reason_make_hub) {
            try {
                call(Request(away_serve = AwayServe(device = id.decodeHex(), on = true, addrs = addrs, port = port)))
            } catch (e: Engine.Failure) {
                if (e.code == "commands/not_done" || e.code.startsWith("command/")) {
                    val word = e.code.removePrefix("command/").takeIf { e.code.startsWith("command/") && it != "refused" } ?: ""
                    throw CommandRefused(e.error.details.ifEmpty { e.error.message }, word, id)
                }
                throw e
            }
        }
    }

    /** Stops a computer being a hub with the hub command off; the computer answers. */
    suspend fun stopHub(id: String) {
        admin(R.string.reason_stop_hub) {
            try {
                // The person saw whether the group keeps another hub.
                call(Request(away_serve = AwayServe(device = id.decodeHex(), on = false, force = true)))
            } catch (e: Engine.Failure) {
                if (e.code == "commands/not_done" || e.code.startsWith("command/")) {
                    val word = e.code.removePrefix("command/").takeIf { e.code.startsWith("command/") && it != "refused" } ?: ""
                    throw CommandRefused(e.error.details.ifEmpty { e.error.message }, word, id)
                }
                throw e
            }
        }
    }

    /** Gives a phone that just made or joined a group the sync mode of a new device, shared (receive on a TV), unless it has one from an earlier group. */
    private fun newDeviceMode() {
        // A TV receives the group's copies and sends none of its own (docs/roadmap.md, item 25).
        if (!modeFile.exists()) setOwnMode(if (Tv.isTv(context)) "receive" else "shared")
    }

    /**
     * An action of this phone as an admin or the root: the engine writes the
     * record or sends the command, signed with this phone's root or admin key
     * after the fingerprint, the face or the screen lock with reason.
     */
    private suspend fun <T> admin(reason: Int, prompts: Prompts = Prompts(), block: () -> T): T {
        if (!hasGroup) throw Failure(Failure.Kind.UNREACHABLE)
        if (!isAdmin) throw Failure(Failure.Kind.NOT_ADMIN)
        return asking(reason, prompts = prompts, block = block)
    }

    /** Sends a command to device; one it refused or that did not reach it throws. */
    private suspend fun command(reason: Int, device: String, c: CommandSend) {
        val r = try {
            admin(reason) { call(Request(command_send = c.copy(device = device.decodeHex()))).command_send }
        } catch (e: Engine.Failure) {
            // The engine's word for a command the device did not do
            // (commands/not_done, or command/<word> with the catalogue's word).
            if (e.code == "commands/not_done" || e.code.startsWith("command/")) {
                val word = e.code.removePrefix("command/").takeIf { e.code.startsWith("command/") && it != "refused" } ?: ""
                throw CommandRefused(e.error.details.ifEmpty { e.error.message }, word, device)
            }
            throw e
        }
        when (r?.status) {
            CommandStatus.DONE -> {}
            CommandStatus.FAILED_TO_REACH -> throw NotConnected(r.reason.ifEmpty { "the device is not connected" })
            else -> throw CommandRefused(r?.reason?.ifEmpty { null } ?: "refused", r?.why.orEmpty(), device)
        }
    }

    /** Sets this phone's own sync mode and keeps it; with tell, the member hears at once whether it syncs. */
    fun setOwnMode(mode: String, tell: Boolean = true) {
        require(mode in Member.MODES) { "unknown sync mode $mode" }
        // A phone making its first group sets its mode before the group's
        // files, which make the folder, are written.
        modeFile.parentFile?.mkdirs()
        val tmp = File(modeFile.parentFile, "mode.tmp")
        tmp.writeText(mode + "\n")
        if (!tmp.renameTo(modeFile)) throw IOException("cannot save the sync mode")
        Log.i(TAG, "the sync mode is $mode now")
        if (tell && hasGroup) {
            runCatching { standing = call(Request(clip_sync = ClipSync(on = mode != "own"))).standing ?: standing }
                .onFailure { Log.w(TAG, "telling the engine the sync mode", it) }
        }
    }

    /**
     * Turns a connected computer's sync off (mode own) or on (any other
     * mode) (docs/protocol.md, section 15): a command signed with this
     * phone's root or admin key, which the computer answers.
     */
    suspend fun setMode(id: String, mode: String) {
        val c = if (mode == "own") CommandSend(sync_off = CommandSend.Mute()) else CommandSend(sync_on = CommandSend.Empty())
        command(R.string.reason_set_mode, id, c)
    }

    /**
     * Turns this phone's sync on, or off for forMS milliseconds, 0 for
     * until its user turns it on again (docs/apps.md, the house). Off,
     * nothing goes out or comes in. Needs no rights.
     */
    fun setSync(on: Boolean, forMS: Long = 0) {
        setOwnMode(if (on) "shared" else "own", tell = false)
        if (hasGroup) {
            runCatching { standing = call(Request(clip_sync = ClipSync(on = on, for_ms = if (on) 0 else forMS))).standing ?: standing }
                .onFailure { Log.w(TAG, "turning sync", it) }
        }
        onModeChanged?.invoke()
    }

    /**
     * Mutes a device for the whole group for forMS milliseconds, 0 for
     * until an admin unmutes it, or with on false ends its mute: a command
     * signed with this phone's root or admin key, passed on by a hub when
     * this phone is not connected to it. This phone's own mute changes at
     * once.
     */
    suspend fun setMuted(id: String, on: Boolean, forMS: Long = 0) {
        val c = if (on) CommandSend(mute = CommandSend.Mute(for_ms = forMS)) else CommandSend(unmute = CommandSend.Empty())
        command(if (on) R.string.reason_mute else R.string.reason_unmute, id, c)
        if (id == me) standing = runCatching { call(Request(clip_standing = ClipStanding())).standing }.getOrNull() ?: standing
    }

    /**
     * Puts text where a computer's focus is (design.md, "Remote paste"): a
     * paste command signed with this phone's root or admin key; the
     * computer answers once the text is in, or why not.
     */
    suspend fun paste(id: String, text: String, method: String, enter: Boolean, secret: Boolean) {
        command(R.string.reason_paste, id, CommandSend(paste = CommandSend.Paste(text = text, secret = secret, type = method == "type", enter = enter)))
    }

    /**
     * Pastes an image or files where a computer's focus is (docs/protocol.md,
     * section 15): they go to the group as a copy, then a paste command of
     * kind media names that copy; the computer fetches it, puts it in its
     * clipboard and presses the paste keys.
     */
    suspend fun pasteShared(id: String, shared: Files.Shared, enter: Boolean) {
        if (!hasGroup) throw Failure(Failure.Kind.NO_COMPUTERS)
        notMuted()
        val sent = withContext(Dispatchers.IO) { sendMedia(shared) }
        command(R.string.reason_paste, id, CommandSend(paste = CommandSend.Paste(copy = sent?.id ?: ByteString.EMPTY, enter = enter)))
    }

    /**
     * Runs a quick action on a computer (docs/protocol.md, section 15): an
     * action command names it; the computer defines what it does and runs
     * it only when its user turned it on there.
     */
    suspend fun runAction(id: String, name: String) {
        command(R.string.reason_action, id, CommandSend(action = CommandSend.Action(id = name)))
    }

    /** Turns every quick action off on a computer; only its user turns them on again. */
    suspend fun actionsOff(id: String) {
        command(R.string.reason_action, id, CommandSend(actions_off = CommandSend.Empty()))
    }

    /**
     * Makes a phone or a computer an admin (docs/protocol.md, section 10,
     * "Admins"): the root key certifies the admin key the device offers. A
     * key in a file is never an admin's (FileKey; D-151), nor a rootless
     * install's (Rootless).
     */
    suspend fun makeAdmin(id: String) {
        if (!isRoot) throw Failure(Failure.Kind.NOT_ADMIN)
        val d = withContext(Dispatchers.IO) { runCatching { call(Request(devices_list = DevicesList(offline = true))).devices_list?.devices }.getOrNull() }
            ?.firstOrNull { it.id.hex() == id }
        val phone = d?.kind == DeviceKind.PHONE
        if (!phone && d?.rootless == true) throw Rootless()
        if (d?.key == KeyLevel.KEY_FILES) throw FileKey()
        val prompts = Prompts()
        admin(R.string.reason_make_admin, prompts) {
            call(Request(admins_make = AdminsMake(device = id.decodeHex())))
        }
        refresh()
    }

    /**
     * Adds the group's watch with its key (docs/protocol.md, section 10,
     * "Watches"): the root key signs its device record with the role watch.
     * The Wear OS watch shows the group and signs nothing yet, which the
     * Apple Watch app does (D-140). Returns
     * what the watch keeps.
     */
    suspend fun addWatch(request: WatchState.KeyRequest): WatchState.Admission {
        if (!isRoot) throw Failure(Failure.Kind.ONLY_ROOT)
        val r = admin(R.string.reason_add_watch) {
            call(Request(devices_add_watch = DevicesAddWatch(key = request.key.toByteString(), name = request.name, os = "wearos"))).devices_add_watch
        }
        return WatchState.Admission(r?.device?.id?.hex() ?: request.device, ByteArray(0), groupTag ?: "")
    }

    /** The group's key level (KitRecords.KEY_LEVELS) on the root phone; null elsewhere. */
    val keyLevel: String?
        get() = if (!isRoot) null else when (snapshot?.key_level) {
            KeyLevel.KEY_PROVEN -> KitRecords.PROVEN
            else -> KitRecords.HARDWARE
        }

    /** How long a copy and a secret live, in milliseconds, as the group's records set them (D-129). */
    val ttlMS: Pair<Long, Long>
        get() {
            val g = snapshot
            return (g?.copy_ttl_ms?.takeIf { it > 0 } ?: KitRecords.DEFAULT_TTL_MS) to (g?.secret_ttl_ms?.takeIf { it > 0 } ?: KitRecords.DEFAULT_SECRET_TTL_MS)
        }

    /**
     * Sets how long a copy (ttlMS) or a secret (secretTtlMS) lives, the other
     * left as it is: a copies record, signed by the root or an admin
     * (docs/protocol.md, section 10, "The copies setting").
     */
    suspend fun setTtl(ttlMS: Long?, secretTtlMS: Long?) {
        admin(R.string.reason_ttl) { call(Request(group_lifetimes = GroupLifetimes(copy_ms = ttlMS, secret_ms = secretTtlMS))) }
        refresh()
    }

    /**
     * Requires attestation of the root's and admins' keys, or not
     * (docs/guide/keys.md; D-151): a settings record, signed with the root key.
     */
    suspend fun setKeyLevel(level: String) {
        if (!isRoot) throw Failure(Failure.Kind.ONLY_ROOT)
        // The engine refuses it too; asked here first, the screen says why
        // before the fingerprint. A phone's keys are in its hardware.
        if (!KitRecords.levelAllows(level, KitRecords.HARDWARE)) throw BelowKeyLevel()
        val l = if (level == KitRecords.PROVEN) KeyLevel.KEY_PROVEN else KeyLevel.KEY_HARDWARE
        admin(R.string.reason_key_level) { call(Request(group_key_level = GroupKeyLevel(level = l))) }
        refresh()
    }

    /**
     * Waits for a YubiKey plugged in or held to the phone, with nothing done
     * on it: true when it is on USB, false over NFC.
     */
    suspend fun findCard(): Boolean {
        val ui = activity as? android.app.Activity ?: throw Failure(Failure.Kind.NO_SCREEN)
        return YubiKeys.withCard(ui, {}) { c -> c is CardLink.Ccid }
    }

    /**
     * Runs block with the YubiKey held to the phone or plugged in as the
     * engine's card; the core's refusal becomes a RecoveryCard.Failure.
     */
    private suspend fun <T> onCard(plugged: () -> Unit, block: (transport: String) -> T): T {
        val ui = activity as? android.app.Activity ?: throw Failure(Failure.Kind.NO_SCREEN)
        return YubiKeys.withCard(ui, plugged) { c ->
            card = c
            try {
                block(if (c is CardLink.Ccid) "ccid_bulk" else "apdu")
            } catch (e: Engine.Failure) {
                throw RecoveryCard.Failure.of(e.error.message, e.error.details)
            } finally {
                card = null
            }
        }
    }

    /**
     * Seals the new group's recovery key onto a YubiKey held to the phone or
     * plugged in (NFC or USB-C; docs/protocol.md, "The recovery key on a
     * YubiKey (0.6)"): the core speaks PIV, behind the card's PIN, and puts
     * it in the card's first empty retired slot, named for this group. The
     * creation of the group ends with it.
     */
    suspend fun sealOnCard(pin: String, plugged: () -> Unit = {}) {
        val p = creating ?: throw Failure(Failure.Kind.NO_GROUP)
        onCard(plugged) { transport -> call(Request(process_answer = ProcessAnswer(process = p, card = ProcessAnswer.Card(pin = pin, transport = transport)))) }
        creating = null
    }

    /**
     * On a group of 0.6, sets the group's relay (docs/design.md, "Blind
     * relay"), where every device meets the others while sync away from
     * home is on: the root writes it into the group's settings. Both empty
     * meet at no relay.
     */
    /** The project's server (cbb.tools), named rather than given by its address and key. */
    val PROJECT = "default"

    suspend fun setGroupRelay(address: String, pin: String) {
        if (!isRoot) throw Failure(Failure.Kind.ONLY_ROOT)
        val relays = if (address.isBlank() && pin.isBlank()) {
            emptyList()
        } else if (address == PROJECT && pin == PROJECT) {
            // The project's relay, by name: the engine knows its address and key.
            listOf(PROJECT)
        } else {
            val ep = withContext(Dispatchers.IO) { HubState.resolve(address) } ?: throw IllegalArgumentException("not an address")
            listOf("$ep ${pin.trim()}")
        }
        admin(R.string.reason_relay) { call(Request(away_relays = AwayRelays(relays = relays, consent = true))) }
    }

    /** What the group's watch may do to a device: nothing while the Wear OS watch signs nothing from the wrist (D-140 is built on the Apple Watch first). */
    fun watchActions(@Suppress("UNUSED_PARAMETER") id: String): List<String> = emptyList()

    /** The body the watch signs: none yet on Wear OS (D-140). */
    fun watchBody(@Suppress("UNUSED_PARAMETER") ask: WatchState.Ask): ByteArray = throw IllegalStateException(NO_WRIST)

    /** Brings what the watch signed into the group: nothing yet on Wear OS (D-140). */
    suspend fun deliverFromWatch(@Suppress("UNUSED_PARAMETER") signed: WatchState.Signed): Unit = throw IllegalStateException(NO_WRIST)

    // Notices and changing the root (docs/apps.md, "Notices" and "Changing the main device")

    /** A change of the group's root the member told of: the devices' names, from and to. */
    data class RootChange(val from: String, val to: String, val seq: Long)

    /** The change of root the member told of last, until the person saw it. */
    @Volatile var rootChanged: RootChange? = null
        private set

    /** The member's notices about the group; empty outside a group. */
    val notices: List<Notice>
        get() = if (!hasGroup) emptyList() else runCatching { call(Request(group_notices = GroupNotices())).group_notices?.notices }
            .onFailure { Log.w(TAG, "reading the notices", it) }.getOrNull().orEmpty()

    /** Hides a notice that may be hidden. */
    fun dismissNotice(id: String) {
        call(Request(group_dismiss = GroupDismiss(id = id)))
    }

    fun rootChangeSeen() {
        rootChanged = null
        runCatching { call(Request(group_root_change_seen = GroupRootChangeSeen())) }.onFailure { Log.w(TAG, "noting that the change of root was seen", it) }
    }

    /** A device's name as the group's devices show it, else its ID. */
    private fun nameOf(id: String): String = devices.firstOrNull { it.id == id }?.name ?: id

    /** The change of root under way: its process; null when none is. */
    @Volatile private var changing: String? = null

    /**
     * Starts moving the group's root to this phone with the recovery key
     * (docs/design.md, "Changing the root"): answers the "who stays" list
     * the engine writes, every device staying.
     */
    suspend fun changePreview(recovery: RecoveryInput): ProcessState.Preview {
        cancelChangeRoot()
        val opened = withContext(Dispatchers.IO) { call(Request(process_open = ProcessOpen(change_root = ProcessOpen.ChangeRoot()))).process_open }
            ?: throw Failure(Failure.Kind.UNREACHABLE)
        val p = opened.process
        changing = p
        try {
            val answer = { a: ProcessAnswer -> call(Request(process_answer = a)) }
            when (recovery) {
                is RecoveryInput.Qr -> withContext(Dispatchers.IO) { answer(ProcessAnswer(process = p, sheet = ProcessAnswer.Sheet(qr = recovery.text))) }
                is RecoveryInput.Text -> withContext(Dispatchers.IO) { answer(ProcessAnswer(process = p, sheet = ProcessAnswer.Sheet(text = recovery.text))) }
                is RecoveryInput.Card -> onCard({}) { t -> answer(ProcessAnswer(process = p, card = ProcessAnswer.Card(pin = recovery.pin, transport = t))) }
            }
            return withContext(Dispatchers.IO) { preview(p) }
        } catch (e: Exception) {
            cancelChangeRoot()
            throw e
        }
    }

    /** The "who stays" list again with leaveOut unticked. */
    suspend fun changePreview(leaveOut: List<String>): ProcessState.Preview {
        val p = changing ?: throw Failure(Failure.Kind.UNREACHABLE)
        return withContext(Dispatchers.IO) {
            call(Request(process_answer = ProcessAnswer(process = p, leave_out = ProcessAnswer.LeaveOut(devices = leaveOut.map { it.decodeHex() }))))
            preview(p)
        }
    }

    /** The preview the change of root shows now. */
    private fun preview(p: String): ProcessState.Preview {
        val st = call(Request(process_next = ProcessNext(process = p, version = 0, timeout_ms = 0))).process_state
        st?.failed?.let { throw Engine.Failure(it.error ?: cbb.api.v1.Error(message = "the change of root failed")) }
        return st?.preview ?: throw Failure(Failure.Kind.UNREACHABLE)
    }

    /**
     * Moves the group's root to this phone as the last preview showed it: a
     * new root key in the Keystore behind the fingerprint or the screen
     * lock, and the engine signs the change with the recovery key and the
     * new root's first records with that key.
     */
    suspend fun changeRoot() {
        val p = changing ?: throw Failure(Failure.Kind.UNREACHABLE)
        val before = withContext(Dispatchers.IO) { handedKey() }
        try {
            asking(R.string.reason_change_root) {
                val root = newRootKey(groupTag ?: "")
                call(Request(host_group_key = HostGroupKey(key = point(root.publicKeyDER).toByteString())))
                call(Request(process_answer = ProcessAnswer(process = p, confirm = true)))
                val st = call(Request(process_next = ProcessNext(process = p, version = 0, timeout_ms = 0))).process_state
                st?.failed?.let { throw Engine.Failure(it.error ?: cbb.api.v1.Error(message = "the change of root failed")) }
            }
        } catch (e: Exception) {
            withContext(NonCancellable + Dispatchers.IO) {
                runCatching { call(Request(host_group_key = HostGroupKey(key = before))) }
            }
            throw e
        }
        changing = null
        withContext(Dispatchers.IO) {
            closeProcess(p)
            refresh()
            handGroupKey()
        }
    }

    /** Ends a change of root the person left. */
    fun cancelChangeRoot() {
        val p = changing ?: return
        changing = null
        Thread { closeProcess(p) }.start()
    }

    /** The point of the group key this phone handed the engine by its role. */
    private fun handedKey(): ByteString {
        val alias = when (snapshot?.role) {
            EngineHelloResult.Role.ROOT -> Keys.ROOT
            EngineHelloResult.Role.ADMIN -> Keys.ADMIN
            else -> return ByteString.EMPTY
        }
        return Keys.load(alias)?.let { point(it.publicKeyDER).toByteString() } ?: ByteString.EMPTY
    }

    // Syncing

    /** Starts finding the computers by NSD, once there is a group. */
    private fun startBrowsing() {
        val b = synchronized(lock) {
            if (!inGroup || browser != null) return
            val tag = groupTag
            NsdBrowser(context) { members ->
                synchronized(lock) { found = members }
                relay(tag)
            }.also {
                browser = it
                dialing = emptyMap()
            }
        }
        b.start()
        relay(groupTag)
    }

    /**
     * Hands the engine the members of the group the browser finds, never this
     * phone itself. The member checks each against the group's records when
     * it connects.
     */
    private fun relay(tag: String?) {
        val self = me
        val (want, before) = synchronized(lock) {
            if (!inGroup) return
            val b = browser
            val computers = groupComputers
            // A phone's open window takes only the device that pairs; a
            // computer of the group takes members while its window is open.
            val want = found.filter { (it.group == null || it.group == tag) && it.device != self && (!it.pairing || it.device in computers) }.associate { m ->
                m.device to b?.addresses(m.device).orEmpty().map { hostPort(it.address.hostAddress ?: it.hostString, it.port) }.distinct()
            }.filterValues { it.isNotEmpty() } + testMembers.filterKeys { it != self }.mapValues { listOf(it.value) }
            (want to dialing).also { dialing = want }
        }
        for ((d, addrs) in want) {
            if (before[d] != addrs) {
                runCatching { call(Request(host_found = HostFound(key = d, addrs = addrs, device = runCatching { d.decodeHex() }.getOrDefault(ByteString.EMPTY)))) }
                    .onFailure { Log.w(TAG, "dialing $d", it) }
            }
        }
        for (d in before.keys - want.keys) {
            runCatching { call(Request(host_lost = HostLost(key = d))) }.onFailure { Log.w(TAG, "telling the engine a device left the network", it) }
        }
    }

    /**
     * Has the engine dial device at address ("host:port") as if NSD had
     * found it: for the instrumented tests on an emulator, whose network
     * passes no mDNS. Only a debuggable build takes it.
     */
    fun dialInTests(device: String, address: String) {
        check(context.applicationInfo.flags and android.content.pm.ApplicationInfo.FLAG_DEBUGGABLE != 0) { "only a debuggable build dials a member the tests name" }
        synchronized(lock) { testMembers = testMembers + (device to address) }
        relay(groupTag)
    }

    /** Connects again, as after the user allowed the local network: the engine starts anew. */
    fun reconnect() {
        Log.i(TAG, "connecting to the group again")
        val (b, e) = synchronized(lock) {
            (browser to engine).also {
                browser = null
                engine = null
                dialing = emptyMap()
                inGroup = false
            }
        }
        b?.stop()
        e?.close()
        open()
    }

    /** The group's face toward the push service, from the member; null until the entry points name the service. */
    val pushFace: ByteArray?
        get() = if (!hasGroup) null else runCatching { call(Request(host_push_face = HostPushFace())).host_push_face?.face?.toByteArray()?.takeIf { it.isNotEmpty() } }
            .onFailure { Log.w(TAG, "reading the push face", it) }.getOrNull()

    /** The group's face toward the push service and each `push-renew` members sent: the group registers with the face, and again for each renewal. */
    private fun takeRenewals() {
        pushFace?.let { PushSetup.face(context, it) }
        val renewals = runCatching { call(Request(host_push_renewals = HostPushRenewals())).host_push_renewals?.renewals }
            .onFailure { Log.w(TAG, "reading the push renewals", it) }.getOrNull() ?: return
        for (r in renewals) PushSetup.renew(context, r.slot.toByteArray(), r.ahead)
        takeOpening()
    }

    /** What the push vault last got from [takeOpening], by its hash: the vault is written only when it changes. */
    private var openingSaved: Int? = null

    /**
     * What opens a copy in a push while the app is closed (the sealing
     * secrets, the devices as origins, the window and the group's
     * standing), into the push vault whenever it changed: a rotation of the
     * sealing key or a change of the group's devices shows here at the next
     * poll.
     */
    private fun takeOpening() {
        val o = runCatching { call(Request(host_push_opening = HostPushOpening())).host_push_opening }
            .onFailure { Log.w(TAG, "reading what opens a push", it) }.getOrNull() ?: return
        val hash = o.encode().contentHashCode()
        if (hash == openingSaved) return
        PushSetup.opening(
            context,
            o.sealing.map { Push.Sealing(it.epoch, it.secret.toByteArray()) },
            o.origins.map { Push.Origin(it.key.toByteArray(), it.rights, it.frozen) },
            o.window_ms,
            o.halted,
            o.too_old,
        )
        openingSaved = hash
    }

    /** The attestation of this phone's member key, which every peer gets (docs/protocol.md, section 17, "Evidence"), as the engine takes it. */
    private fun ownEvidence(): List<ByteString> = runCatching {
        Keys.evidence(context, Keys.MEMBER)?.let {
            listOf(Member.Evidence(Member.Evidence.ANDROID, Member.Evidence.MEMBER, it.groupTag.ifEmpty { null }, it.salt, it.chain).toJson().toString().encodeToByteArray().toByteString())
        }
    }.getOrNull().orEmpty()

    /**
     * Signs, with the root key, what came due while it could not ask the
     * user: the next period of the group's server credentials. Only when
     * the app opens, never at another moment.
     */
    suspend fun signDue() {
        if (activity == null || !isRoot) return
        val due = withContext(Dispatchers.IO) { awayState06?.period_due == true }
        if (!due) return
        try {
            asking(R.string.reason_period) { call(Request(host_period = HostPeriod())) }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            Log.w(TAG, "renewing the group's server credentials; the next start asks again", e)
        }
    }

    /** On the root phone, whether the group's server credentials expired; false elsewhere. */
    val periodOverdue06: Boolean get() = isRoot && awayState06?.period_overdue == true

    /**
     * The one button and the app's opening, by the member's rule (docs/design.md,
     * "The one button", D-128). The button swaps: what the phone's clipboard
     * holds goes to the group and the group's copy comes into the clipboard;
     * an empty clipboard, or one holding the group's copy, only takes.
     * Opening (opening = true) swaps nothing: a clipboard changed since the
     * app last saw it goes out, otherwise the phone takes the group's copy,
     * each only in a sync mode that sends or takes by itself.
     * board reads the clipboard. Returns what happened and what to put in
     * the clipboard; the phone sends before it takes, so nothing it held is
     * lost.
     */
    fun sync(opening: Boolean = false, secret: Boolean = false, board: () -> Clipboard.Board?): Pair<SyncResult, Got?> {
        if (!hasGroup) throw Failure(Failure.Kind.NO_COMPUTERS)
        val b = board()
        val key = b?.key.orEmpty()
        val changed = key.isNotEmpty() && boardSeen != key
        seen(key)
        // The button works in every mode; only what the phone takes by itself follows it.
        val s: ClipButtonResult = (if (opening) call(Request(clip_opened = ClipOpened(board = key, changed = changed))) else call(Request(clip_button = ClipButton(board = key)))).clip_button
            ?: ClipButtonResult()
        Log.i(TAG, "${if (opening) "opening" else "the button"}: sends ${s.sends}, takes ${s.copy?.id?.hex()?.take(12)}")
        // Opening is the phone syncing by itself, so it follows the sync
        // mode: in the mode send it takes nothing, in the mode receive it
        // sends nothing. The app's own write never goes out again, though a
        // core started since no longer knows it.
        val mode = syncMode
        val sends = s.sends && b != null && b !is Clipboard.Board.Own && (!opening || Member.sends(mode))
        if (sends) {
            notMuted()
            when (b) {
                // A secret when the copying app marked it so, or the user sent it as one.
                // Text goes without a connection: the member keeps it as the group's
                // copy and hands it to each peer as its connection opens.
                is Clipboard.Board.Text -> call(Request(clip_send = ClipSend(text = b.text, secret = b.secret || secret)))
                is Clipboard.Board.Image -> {
                    // An image waits for a computer, which fetches it from the phone.
                    if (!connected()) throw Failure(Failure.Kind.NO_COMPUTERS)
                    sendMedia(Files.Shared.Image(b.image))
                }
                is Clipboard.Board.Own -> {}
            }
        }
        val w = s.copy?.takeIf { !opening || Member.receives(mode) }
        if (w == null) {
            if (sends) return SyncResult.SENT to null
            if (!connected()) throw Failure(Failure.Kind.NO_COMPUTERS)
            return SyncResult.NOTHING_NEW to null
        }
        val got = take(w)
        return (if (sends) SyncResult.SWAPPED else SyncResult.FETCHED) to got
    }

    /** The image part of a copy, GIF before PNG before JPEG, or null for files and text. */
    private fun imagePart(c: Copy): MediaPart? =
        if (c.kind != CopyKind.MEDIA) null else IMAGE_TYPES.firstNotNullOfOrNull { t -> c.media.firstOrNull { it.type == t && it.path.isEmpty() } }

    /** Takes the group's copy w for the phone: its text, its image fetched, or its files saved. */
    private fun take(w: Copy): Got {
        if (w.kind == CopyKind.FILES) {
            if (!connected()) throw Failure(Failure.Kind.NO_COMPUTERS)
            val saved = Files.save(context, this, w)
            took(w)
            return Got.Files(saved.count, saved.gallery)
        }
        val image = imagePart(w)
        if (image == null) {
            took(w)
            seen(w.text)
            return Got.Text(w.text, kindOf(w), w.ttl_ms.takeIf { it > 0 })
        }
        if (!connected()) throw Failure(Failure.Kind.NO_COMPUTERS)
        val f = fetchImage(w, image, quiet = false) ?: throw Failure(Failure.Kind.NO_COMPUTERS)
        took(w)
        seen(Images.key(f))
        // The image the button fetched goes to the gallery's album too, as the Aurora app keeps it.
        runCatching { Files.toGallery(context, f, "CBB ${w.id.hex().take(12)}.${f.extension}", image.type) }
            .onFailure { Log.w(TAG, "putting the image in the gallery", it) }
        return Got.Image(f, w.text)
    }

    private fun took(c: Copy) {
        runCatching { call(Request(clip_took = ClipTook(copy = c.id))) }.onFailure { Log.w(TAG, "telling the engine the copy was taken", it) }
    }

    /**
     * Fetches the images or files of the copy c into the folder into and
     * returns its parts there, each checked against its hash, at most max
     * bytes in all. It throws when no connected device has it whole.
     */
    fun fetchMedia(c: Copy, into: File, max: Long): List<MediaPart> = try {
        call(Request(clip_media = ClipMedia(copy = c.id, into = into.path, max = max))).clip_media?.parts.orEmpty()
    } catch (e: Engine.Failure) {
        throw Unavailable(e.error.message, e)
    }

    /**
     * The clipboard as the app last saw it (D-128): Android has no change
     * count, so opening compares the clipboard with it to tell a copy made
     * since. It stays in memory only, since anything kept of a text on disk
     * would give a short secret back; after a start, the first opening sends
     * what the clipboard holds.
     */
    @Volatile
    private var boardSeen: String? = null

    /** Notes that the clipboard holds key, as the app read it or wrote it itself. */
    private fun seen(key: String) {
        if (key.isNotEmpty()) boardSeen = key
    }

    /** Throws [Muted] while an admin mutes this phone: its copies stay on it. */
    private fun notMuted() {
        if (mutedUntilMS != null) throw Muted()
    }

    /**
     * Whether a computer is connected, waiting up to CONNECT_WAIT_MS for
     * one: a connection the system dropped takes a moment to come back. On
     * the caller's IO thread.
     */
    private fun connected(): Boolean =
        runCatching { call(Request(host_wait = HostWait(timeout_ms = CONNECT_WAIT_MS.toInt()))).host_wait?.connected }.getOrNull() == true

    /** Whether a computer is connected now. */
    val online: Boolean
        get() = hasGroup && runCatching { call(Request(host_wait = HostWait(timeout_ms = 0))).host_wait?.connected }.getOrNull() == true

    /** The group's latest copy, as the member holds it; null before any. For the tests. */
    internal val latestCopy: Copy?
        get() = if (!hasGroup) null else runCatching { call(Request(clip_current = ClipCurrent())).clip_current?.copy }.getOrNull()

    /** The number of the current engine, so that a test can tell an engine opened while it ran. */
    internal val nodeNumber: Int get() = synchronized(lock) { engineCount }

    /** The devices and the engine's last log lines, for a failing test's message. */
    internal val nodeDiagnostics: String
        get() {
            val list = devices.joinToString { "${it.id.take(8)} ${it.role}${if (it.online) " online" else ""}" }
            return "engine #$nodeNumber: devices [$list], dialing ${synchronized(lock) { dialing.keys.map { it.take(8) } }}; log: ${synchronized(engineLog) { engineLog.takeLast(TRACE_LINES).joinToString(" | ") }}"
        }

    /** The current copy as this phone holds it and the engine's last lines, for the tests' messages. */
    internal val copyState: String
        get() {
            val e = latestCopy
            val what = e?.let { "${it.id.hex()} from ${it.origin?.id?.hex()}, ${it.kind}, unread ${it.unread}, ${it.media.size} parts" }
            return "current copy: $what; the engine's last lines: ${synchronized(engineLog) { engineLog.takeLast(8).joinToString(" | ") }}"
        }

    /** What the button fetched for the phone's clipboard: a text, or an image in the app's cache with its text. */
    sealed class Got {
        /** ttlMS: the lifetime its sender stamped (D-129), after which a secret leaves the clipboard. */
        data class Text(val text: String, val kind: Member.Kind, val ttlMS: Long? = null) : Got()

        data class Image(val file: File, val alt: String) : Got()

        /** Files saved in Downloads/CBB, or one image or video in the gallery's album "CBB" (gallery). */
        data class Files(val count: Int, val gallery: Boolean = false) : Got()
    }

    /**
     * A copy from another device (docs/design.md, "Sync model", D-128):
     * Home shows it as the last received, and while the app is on the
     * screen the phone listens like a computer and writes it to the
     * clipboard, whatever its age. In the background or closed the phone
     * writes nothing. Only in a sync mode that takes the group's copies,
     * and only while its sync is on.
     */
    private fun copyArrived(c: Copy) {
        val origin = c.origin?.id?.hex() ?: ""
        if (c.unread || origin == me || c.kind == CopyKind.FILES) return
        val image = imagePart(c)
        val kind = kindOf(c)
        if (image == null && (c.text.isEmpty() || c.kind == CopyKind.MEDIA)) return
        val ttl = c.ttl_ms.takeIf { it > 0 } ?: if (kind == Member.Kind.SECRET) KitRecords.DEFAULT_SECRET_TTL_MS else KitRecords.DEFAULT_TTL_MS
        val from = c.origin?.name?.ifEmpty { null } ?: nameOf(origin)
        lastReceived = Received(c.id.hex(), from, if (kind == Member.Kind.SECRET) "" else c.text, kind, image != null, System.currentTimeMillis() + ttl)
        onReceived?.invoke()
        if (!foreground || !Member.receives(syncMode)) return
        if (image != null) {
            // Fetched off the events' thread, which the next events wait for.
            onImage?.let { f ->
                Thread({
                    fetchImage(c, image)?.let {
                        f(it, c.text)
                        took(c)
                        seen(Images.key(it))
                    }
                }, "image").start()
            }
        } else {
            onCopy?.invoke(c.text, kind, c.ttl_ms.takeIf { it > 0 })
            took(c)
            seen(c.text)
        }
    }

    /** The kind of a copy as the clipboard writes it: a secret, or text (the text of images and files too). */
    private fun kindOf(c: Copy): Member.Kind = when (c.kind) {
        CopyKind.SECRET, CopyKind.SECRET_HIDDEN -> Member.Kind.SECRET
        else -> Member.Kind.TEXT
    }

    /**
     * The last copy that came from another device, for Home's line (D-128);
     * text is empty for a secret, which Home does not show. The line goes at
     * untilMS, when the copy's own lifetime ends (D-129).
     */
    data class Received(val id: String, val from: String, val text: String, val kind: Member.Kind, val image: Boolean, val untilMS: Long)

    @Volatile var lastReceived: Received? = null
        private set

    /** Hides the last received line, as its Copy did or a newer copy will replace it. */
    fun dismissReceived() {
        lastReceived = null
        onReceived?.invoke()
    }

    /**
     * Copy on the last received line: the group's copy goes into the
     * phone's clipboard (an image fetched first). Null when the group holds
     * a newer copy now, which its own line shows. On the caller's IO thread.
     */
    fun copyReceived(id: String): Got? {
        if (!hasGroup) throw Failure(Failure.Kind.NO_COMPUTERS)
        val c = latestCopy?.takeIf { it.id.hex() == id } ?: return null
        return take(c)
    }

    /** Sends what the user shared with the app: an image, or files, which the computers fetch from this phone. */
    fun sendShared(shared: Files.Shared): SyncResult {
        if (!hasGroup || !connected()) throw Failure(Failure.Kind.NO_COMPUTERS)
        notMuted()
        sendMedia(shared)
        return SyncResult.SENT
    }

    /** Sends an image or files: the computers fetch them from this phone. Answers the copy as sent. */
    private fun sendMedia(shared: Files.Shared): Copy? {
        val parts = when (shared) {
            is Files.Shared.Image -> listOf(MediaPart(type = shared.image.type, data_ = shared.image.bytes.toByteString()))
            is Files.Shared.Many -> shared.files.map { (path, bytes) -> MediaPart(path = path, data_ = bytes.toByteString()) }
        }
        return call(Request(clip_send_media = ClipSendMedia(parts = parts))).clip_send_media?.copy
    }

    /**
     * Fetches a received image into the app's cache; null, with the reason
     * in the log, when it cannot, or the error when not quiet.
     */
    private fun fetchImage(c: Copy, part: MediaPart, quiet: Boolean = true): File? =
        try {
            Images.fetch(context, this, c, part)
        } catch (x: Exception) {
            Log.w(TAG, "fetching an image", x)
            if (quiet) null else throw x
        }

    /**
     * Sends a text the phone's clipboard holds, unless it is the group's
     * current text already; as a secret when the user chose so.
     */
    fun send(text: String, secret: Boolean = false): SyncResult {
        if (!hasGroup || !connected()) throw Failure(Failure.Kind.NO_COMPUTERS)
        val cur = latestCopy
        if (cur != null && !cur.unread && (cur.kind == CopyKind.TEXT || cur.kind == CopyKind.SECRET) && cur.text == text) return SyncResult.NOTHING_NEW
        notMuted()
        call(Request(clip_send = ClipSend(text = text, secret = secret)))
        return SyncResult.SENT
    }

    /**
     * Gets each text a computer copied, as it arrives, to put on the
     * phone's clipboard; on the events' thread.
     */
    @Volatile var onCopy: ((String, Member.Kind, Long?) -> Unit)? = null

    /** Called on the events' thread when the last received copy changes. */
    @Volatile var onReceived: (() -> Unit)? = null

    /** Gets each image a computer copied, fetched into the app's cache, with its text; on a thread of its own. */
    @Volatile var onImage: ((File, String) -> Unit)? = null

    /** Called when an admin changed this phone's sync mode, on the events' thread. */
    @Volatile var onModeChanged: (() -> Unit)? = null

    /** Called on the events' thread when records arrived that change the group, for the notifications. */
    @Volatile var onRecords: (() -> Unit)? = null

    /** Something in the engine broke: what broke, for the bug report, which takes the engine's own recent lines; the engine starts the member again by itself. */
    @Volatile var onPanic: ((details: String) -> Unit)? = null

    companion object {
        private const val TAG = "cbb"

        /** The engine's group file in its folder, there while the phone is in a group of 0.6. */
        private const val GROUP_FILE = "group.cbor"
        private const val FOLDER_KEY_FILE = "folder-key"
        private const val FOLDER_KEY_ALIAS = "cbb.folder"

        /** The preference that says the member key was made outside any group and no group knows it yet. */
        private const val KEY_UNUSED = "member.unused"

        /** The preference that keeps the clipboard's hash as the app last saw it. */

        /** How often the phone reads the push face and renewals the member keeps. */
        private const val PUSH_POLL_MS = 15_000L

        /** How many of the engine's log lines the tests' messages keep. */
        private const val ENGINE_LOG_LINES = 200
        private const val TRACE_LINES = 60

        /** The image types a copy carries, best first. */
        private val IMAGE_TYPES = listOf("image/gif", "image/png", "image/jpeg")

        /** How long joining browses for a home window, and then for a second one. */
        const val BROWSE_MS = 10_000L
        const val PAIRING_SETTLE_MS = 2_000L

        /** How long the button waits for a computer to connect before it says none is. */
        const val CONNECT_WAIT_MS = 5_000L

        /** The member port the phone takes members on on the local network, as the computers'; another when it is taken. */
        const val MEMBER_PORT = 8764

        fun defaultFile(context: Context) = File(context.filesDir, "cbb/group.json")

        /**
         * Whether the root phone adds a Wear OS watch: not on 0.6, whose
         * watch app does not run on the records of 0.6 yet (D-140 is built on
         * the Apple Watch first).
         */
        const val WEAR_JOINS = false

        /** Why a watch does nothing to a device on 0.6. */
        const val NO_WRIST = "on 0.6 a watch shows the group and signs nothing from the wrist"

        /** The engine's code for a device name the records do not accept. */
        const val INVALID_NAME = "api/args"

        /** host:port, with an IPv6 host in brackets. */
        fun hostPort(host: String, port: Int): String {
            val h = host.substringBefore('%')
            return if (h.contains(':')) "[$h]:$port" else "$h:$port"
        }

        /** The public point of a P-256 key, the last 65 bytes of its SubjectPublicKeyInfo, as the engine names keys. */
        fun point(spki: ByteArray): ByteArray = spki.copyOfRange(spki.size - 65, spki.size)

        /** A name that the records accept: 1 to 64 bytes without control characters, or "Android". */
        fun validName(s: String): String {
            val out = StringBuilder()
            var i = 0
            while (i < s.length) {
                val cp = s.codePointAt(i)
                i += Character.charCount(cp)
                if (Character.getType(cp) == Character.CONTROL.toInt()) continue
                val ch = String(Character.toChars(cp))
                if ((out.toString() + ch).toByteArray().size > 64) break
                out.append(ch)
            }
            return out.toString().ifEmpty { "Android" }
        }

        /**
         * Runs block on Dispatchers.IO and calls close when the caller is
         * cancelled or times out, which ends the blocking read in block.
         */
        suspend fun <T> closingOnCancel(close: () -> Unit, block: () -> T): T = coroutineScope {
            val done = AtomicBoolean(false)
            val watch = launch {
                try {
                    awaitCancellation()
                } finally {
                    if (!done.get()) close()
                }
            }
            try {
                withContext(Dispatchers.IO) { block() }
            } finally {
                done.set(true)
                watch.cancel()
            }
        }
    }
}
