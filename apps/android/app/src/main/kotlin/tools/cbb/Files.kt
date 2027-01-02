// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.ClipData
import android.content.ContentResolver
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Environment
import android.provider.MediaStore
import android.webkit.MimeTypeMap
import androidx.core.content.FileProvider
import cbb.api.v1.Copy
import cbb.api.v1.MediaPart
import java.io.File
import java.io.IOException
import tools.cbb.kit.Blob
import tools.cbb.kit.Content

/**
 * Files between the phone and the group (docs/design.md, "Images and
 * files"): what the user shares with the app goes to the computers, and
 * the files a computer copied are saved in Downloads, in a folder
 * "CBB", when the button fetches them; one image or video goes to the
 * gallery's album "CBB" (Pictures/CBB or Movies/CBB) instead, as
 * Telegram and WhatsApp put what they receive, and as the Aurora app does. Android apps rarely
 * put files on the clipboard, so neither side uses it for files.
 */
object Files {
    /** Where saved files go, under Downloads, Pictures and Movies. */
    const val FOLDER = "CBB"

    /** What [save] did: how many files it saved, and whether the one it saved went to the gallery. */
    data class Saved(val count: Int, val gallery: Boolean)

    /** The MIME type of a file by its name's extension, or null. */
    fun typeOf(name: String): String? = MimeTypeMap.getSingleton().getMimeTypeFromExtension(name.substringAfterLast('.', "").lowercase())

    /** Whether a file of type goes to the gallery: an image or a video. */
    fun forGallery(type: String?): Boolean = type != null && (type.startsWith("image/") || type.startsWith("video/"))

    /**
     * Puts f, an image or a video of type, in the gallery's album "CBB"
     * (Pictures/CBB or Movies/CBB) under name; a name taken there gets a
     * number from Android.
     */
    fun toGallery(context: Context, f: File, name: String, type: String) {
        val video = type.startsWith("video/")
        val values = ContentValues().apply {
            put(MediaStore.MediaColumns.DISPLAY_NAME, name)
            put(MediaStore.MediaColumns.MIME_TYPE, type)
            put(MediaStore.MediaColumns.RELATIVE_PATH, (if (video) Environment.DIRECTORY_MOVIES else Environment.DIRECTORY_PICTURES) + "/" + FOLDER)
            put(MediaStore.MediaColumns.IS_PENDING, 1)
        }
        val collection = if (video) MediaStore.Video.Media.EXTERNAL_CONTENT_URI else MediaStore.Images.Media.EXTERNAL_CONTENT_URI
        insert(context, collection, values, f, "the gallery")
    }

    /** Copies f to Downloads/CBB under path, with its folders. A name taken there gets a number from Android. */
    private fun toDownloads(context: Context, f: File, path: String) {
        val name = path.substringAfterLast('/')
        val dir = path.substringBeforeLast('/', "")
        val values = ContentValues().apply {
            put(MediaStore.Downloads.DISPLAY_NAME, name)
            put(MediaStore.Downloads.RELATIVE_PATH, listOf(Environment.DIRECTORY_DOWNLOADS, FOLDER, dir).filter { it.isNotEmpty() }.joinToString("/"))
            typeOf(name)?.let { put(MediaStore.Downloads.MIME_TYPE, it) }
            put(MediaStore.Downloads.IS_PENDING, 1)
        }
        insert(context, MediaStore.Downloads.EXTERNAL_CONTENT_URI, values, f, "Downloads")
    }

    /** Saves open files (docs/scenario.md, FL2): all of them in Downloads/CBB with their folders, or in the gallery's album "CBB". */
    fun save(context: Context, files: List<MediaPart>, gallery: Boolean) {
        for (p in files) {
            val f = File(p.file_)
            if (gallery) toGallery(context, f, p.path.substringAfterLast('/'), p.type.takeIf(::forGallery) ?: typeOf(p.path) ?: throw IOException("no image or video")) else toDownloads(context, f, p.path)
        }
    }

    /** The system's sheet with the open files, for another app. */
    fun share(context: Context, files: List<MediaPart>): Intent {
        val uris = files.map { FileProvider.getUriForFile(context, "${context.packageName}.files", File(it.file_)) }
        val types = files.map { it.type.ifEmpty { typeOf(it.path) ?: ANY } }.distinct()
        // One type, or what several have in common.
        val type = types.singleOrNull() ?: types.map { it.substringBefore('/') }.distinct().singleOrNull()?.let { "$it/*" } ?: ANY
        val send = if (uris.size == 1) {
            Intent(Intent.ACTION_SEND).putExtra(Intent.EXTRA_STREAM, uris[0])
        } else {
            Intent(Intent.ACTION_SEND_MULTIPLE).putParcelableArrayListExtra(Intent.EXTRA_STREAM, ArrayList(uris))
        }
        send.clipData = ClipData.newRawUri("", uris[0]).apply { uris.drop(1).forEach { addItem(ClipData.Item(it)) } }
        return Intent.createChooser(send.setType(type).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION), null)
    }

    private const val ANY = "*/*"

    /** Writes f to a new item of collection with values, pending until it is whole; where names the place in errors. */
    private fun insert(context: Context, collection: Uri, values: ContentValues, f: File, where: String) {
        val cr = context.contentResolver
        val uri = cr.insert(collection, values) ?: throw IOException("$where took no file")
        try {
            (cr.openOutputStream(uri) ?: throw IOException("$where took no file")).use { out -> f.inputStream().use { it.copyTo(out) } }
            cr.update(uri, ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }, null, null)
        } catch (x: Exception) {
            cr.delete(uri, null, null)
            throw x
        }
    }

    /**
     * Whether uri is one another app hands over through its own provider,
     * which grants the read: content:// only. This app reads a URI with its
     * own rights, so a file:// URI, or one of this app's own providers,
     * could name the app's own files (the group's, its settings) and send
     * them to the group.
     */
    fun foreign(context: Context, uri: Uri): Boolean {
        if (!uri.scheme.equals(ContentResolver.SCHEME_CONTENT, ignoreCase = true)) return false
        val own = context.packageName
        // An authority may carry the user it is for, as "10@authority",
        // and a provider may list several, separated by ';'.
        val authorities = uri.authority?.substringAfter('@')?.split(';') ?: return false
        return authorities.none { it.isEmpty() || it == own || it.startsWith("$own.") }
    }

    /** The folder in the cache the node opens a fetched copy into, emptied after each. */
    const val FETCHED = "fetched"

    /**
     * Fetches the images or files of the copy e through the node into a new
     * folder of the cache and returns its parts there, each checked against
     * its hash. It throws when the copy is over the limit, is not sealed to
     * this phone, or no connected device has it whole.
     */
    fun fetch(context: Context, group: LiveGroup, e: Copy): List<MediaPart> {
        if (e.media.isEmpty()) throw IllegalArgumentException("the copy holds no images or files")
        val size = e.media.sumOf { it.size }
        if (size > Images.MAX_COPY) throw Content.TooLarge(size, Images.MAX_COPY)
        if (e.unread) throw Content.Unread()
        val out = File(File(context.cacheDir, FETCHED).apply { deleteRecursively(); mkdirs() }, e.id.hex())
        return group.fetchMedia(e, out, Blob.sizeOf(Images.MAX_COPY))
    }

    /**
     * Fetches every file of e from the computers and saves it in
     * Downloads/CBB, with its folders, or one image or video in the
     * gallery's album "CBB". A name taken there gets a number from Android.
     */
    fun save(context: Context, group: LiveGroup, e: Copy): Saved {
        var saved = 0
        // The copy's sealed blob holds the bytes of all its files, fetched
        // and opened before any is saved.
        val parts = try {
            fetch(context, group, e)
        } catch (x: Exception) {
            File(context.cacheDir, FETCHED).deleteRecursively()
            throw x
        }
        val files = parts.filter { !it.dir && it.path.isNotEmpty() && it.file_.isNotEmpty() }
        val one = files.singleOrNull()
        val oneType = one?.let { it.type.takeIf(::forGallery) ?: typeOf(it.path) }
        val gallery = one != null && forGallery(oneType)
        for (p in files) {
            val path = p.path
            val f = File(p.file_)
            try {
                val name = path.substringAfterLast('/')
                if (gallery) {
                    toGallery(context, f, name, oneType!!)
                } else {
                    toDownloads(context, f, path)
                }
                saved++
            } finally {
                f.delete()
            }
        }
        File(context.cacheDir, FETCHED).deleteRecursively()
        return Saved(saved, gallery)
    }
}
