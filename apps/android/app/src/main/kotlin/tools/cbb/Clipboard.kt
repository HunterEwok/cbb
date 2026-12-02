// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.ClipData
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.os.PersistableBundle
import androidx.core.content.FileProvider
import tools.cbb.kit.Member
import java.io.File

/**
 * The phone's clipboard. Android lets an app read it only while the app has
 * the input focus; writing works at any time (docs/apps.md, "Android: the
 * clipboard without taps").
 */
object Clipboard {
    /** How long a secret is usable after its copy. */
    const val SECRET_TTL_MS = 60_000L

    /** Counts the changes of the clipboard that the app learns of; a secret's timer compares it. */
    @Volatile
    private var changes = 0L

    /**
     * Notes that the clipboard changed: CopyWatcher saw a copy. A secret
     * written before then is no longer the clipboard's, so it stays.
     */
    @Synchronized
    fun changed() {
        changes++
    }

    /** The text on the clipboard, or null when there is none or the app may not read it now. */
    fun read(context: Context): String? {
        val cm = context.getSystemService(ClipboardManager::class.java)
        return runCatching { cm.primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.text?.toString() }.getOrNull()
    }

    /**
     * Whether the clipboard's copy is marked sensitive
     * (`android.content.extra.IS_SENSITIVE`), as password managers and the
     * keyboards' password fields mark it, and as this app marks a received
     * secret. Automatic sending leaves such a copy on the phone, as the
     * computers leave the password managers' marks; the button still sends
     * it, since the user asks for it, and sends it as a secret.
     */
    fun sensitive(context: Context): Boolean {
        val cm = context.getSystemService(ClipboardManager::class.java)
        return runCatching { cm.primaryClipDescription?.let(::sensitive) == true }.getOrDefault(false)
    }

    /** Whether a clip's description carries the sensitive mark. */
    fun sensitive(d: ClipDescription): Boolean =
        d.extras?.getBoolean(SENSITIVE) == true

    /** The extra that marks a copy sensitive (ClipDescription.EXTRA_IS_SENSITIVE on Android 13). */
    const val SENSITIVE = "android.content.extra.IS_SENSITIVE"

    /**
     * The text on the clipboard for automatic sending: null when there is
     * none, the app may not read it now, or the copy is marked sensitive.
     */
    fun readForAutoSend(context: Context): String? {
        val cm = context.getSystemService(ClipboardManager::class.java)
        return runCatching {
            cm.primaryClip?.takeIf { it.itemCount > 0 && !sensitive(it.description) }?.getItemAt(0)?.text?.toString()
        }.getOrNull()
    }

    /**
     * The clipboard holds something the app could not read as text: it may
     * not read it now, or it is not text. The button leaves it as it is
     * rather than put an older text over it.
     */
    class Unreadable(detail: String, cause: Throwable? = null) : Exception(detail, cause)

    /**
     * What the button found on the clipboard: a text, an image as the group
     * carries it, or what the app itself wrote there, which it does not
     * read back.
     */
    sealed class Board {
        /** A text; [secret] when the copy is marked sensitive, so that it goes to the group as a secret. */
        data class Text(val text: String, val secret: Boolean = false) : Board()

        class Image(val image: Images.Copied) : Board()

        /** The app's own write, by the key the core compares it by; it never goes out again. */
        data class Own(val ownKey: String) : Board()

        /** What the button compares with the group's copy. */
        val key: String
            get() = when (this) {
                is Text -> text
                is Image -> image.key
                is Own -> ownKey
            }
    }

    /**
     * What the app itself wrote into the clipboard last (docs/design.md,
     * "The one button"): the key the core compares it by, with the time
     * Android stamped on a text's clip or an image's address. A text's key
     * stays in memory only; an image's, a hash, keeps across starts.
     */
    @Volatile
    private var ownText: Pair<String, Long>? = null

    private fun ownPrefs(context: Context) = context.getSharedPreferences("board_own", Context.MODE_PRIVATE)

    /** Notes the app's own write right after it: a text as Android stamped it, an image by its address. */
    internal fun wrote(context: Context, cm: ClipboardManager, key: String, uri: Uri?) {
        if (uri == null) {
            ownText = key to (runCatching { cm.primaryClipDescription?.timestamp }.getOrNull() ?: 0L)
            ownPrefs(context).edit().clear().apply()
        } else {
            ownText = null
            ownPrefs(context).edit().putString(OWN_KEY, key).putString(OWN_URI, uri.toString()).apply()
        }
    }

    /**
     * The key of the app's own write when the clipboard still holds it: a
     * text by the stamp Android gave that write; an image by its address,
     * which only this app hands out, for a file it never writes again.
     * Null otherwise.
     */
    private fun ownKey(context: Context, clip: ClipData): String? {
        val uri = clip.getItemAt(0).uri?.toString()
        if (uri == null) {
            val stamp = clip.description.timestamp
            return ownText?.let { (key, s) -> key.takeIf { s != 0L && s == stamp } }
        }
        val p = ownPrefs(context)
        return p.getString(OWN_KEY, null)?.takeIf { p.getString(OWN_URI, null) == uri }
    }

    private const val OWN_KEY = "key"
    private const val OWN_URI = "uri"

    /**
     * What is on the clipboard for the button, or null when it is empty;
     * throws Unreadable when it holds something else. What the app itself
     * wrote there is not read again (Board.Own). An image is read whole,
     * so call it off the main thread.
     */
    fun readForSync(context: Context): Board? {
        val cm = context.getSystemService(ClipboardManager::class.java)
        val clip = try {
            cm.primaryClip
        } catch (e: Exception) {
            throw Unreadable("the clipboard could not be read", e)
        } ?: return null
        if (clip.itemCount == 0) return null
        ownKey(context, clip)?.let { return Board.Own(it) }
        val item = clip.getItemAt(0)
        val d = clip.description
        // Only an image another app's provider hands over (Files.foreign).
        val uri = item.uri?.takeIf { Files.foreign(context, it) }
        val type = uri?.let { u -> runCatching { context.contentResolver.getType(u) }.getOrNull() }
            ?: (0 until d.mimeTypeCount).map { d.getMimeType(it) }.firstOrNull { it.startsWith("image/") }
        if (uri != null && type != null && type.startsWith("image/")) {
            val image = try {
                context.contentResolver.openInputStream(uri)?.let { Images.read(type, it) }
            } catch (e: Exception) {
                throw Unreadable("the image on the clipboard could not be read", e)
            } ?: throw Unreadable("the image on the clipboard is too large or not one Android can read: $type")
            return Board.Image(image)
        }
        item.text?.let { return Board.Text(it.toString(), secret = sensitive(d)) }
        throw Unreadable("items=${clip.itemCount} types=${(0 until d.mimeTypeCount).map { d.getMimeType(it) }}")
    }

    /**
     * Puts a received image on the clipboard, through the app's
     * FileProvider, so the app the user pastes into may read it; alt, its
     * plain-text alternative, goes with it.
     */
    fun writeImage(context: Context, file: File, alt: String) {
        val cm = context.getSystemService(ClipboardManager::class.java)
        val uri = FileProvider.getUriForFile(context, "${context.packageName}.files", file)
        val type = Images.type(file.extension)
        val clip = if (alt.isEmpty()) {
            ClipData(ClipDescription("cbb", arrayOf(type)), ClipData.Item(uri))
        } else {
            ClipData(ClipDescription("cbb", arrayOf(type, ClipDescription.MIMETYPE_TEXT_PLAIN)), ClipData.Item(alt, null, uri))
        }
        cm.setPrimaryClip(clip)
        changed()
        wrote(context, cm, Images.key(file), uri)
    }

    /**
     * Puts a text on the clipboard; a secret is marked sensitive, so the
     * system shows no preview of it, and goes after its remaining minute
     * while it is still there.
     */
    fun write(context: Context, text: String, kind: Member.Kind, ttlMS: Long? = null) {
        val cm = context.getSystemService(ClipboardManager::class.java)
        val clip = ClipData.newPlainText("cbb", text)
        if (kind == Member.Kind.SECRET) {
            clip.description.extras = PersistableBundle().apply { putBoolean(SENSITIVE, true) }
        }
        cm.setPrimaryClip(clip)
        changed()
        wrote(context, cm, text, null)
        val written = changes
        if (kind == Member.Kind.SECRET) {
            Handler(Looper.getMainLooper()).postDelayed({
                // Only the secret itself goes. While the app may read the
                // clipboard, by its text; otherwise (the service writes
                // most secrets in the background) unless the app learned
                // of a change since (a copy CopyWatcher saw, or another
                // text it wrote), so that it does not stay for good.
                val now = read(context)
                if (if (now != null) now == text else changes == written) cm.clearPrimaryClip()
            }, ttlMS ?: SECRET_TTL_MS)
        }
    }
}
