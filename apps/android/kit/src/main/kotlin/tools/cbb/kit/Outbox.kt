// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.MediaPart
import cbb.api.v1.ScreenFiles
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.util.UUID

/**
 * Files that wait on this device to go to another one (docs/apps.md, "Files
 * on phones and tablets"): Share and the pickers copy them here, each choice
 * of the person in a folder of its own, and the app sends it from here. What
 * was sent goes at once, and what nobody sent, after a day.
 */
class Outbox(private val dir: File, private val most: Long = MAX_SIZE, private val now: () -> Long = System::currentTimeMillis) {
    /** Why a choice of files does not go. */
    sealed class Failure(message: String, cause: Throwable? = null) : IOException(message, cause) {
        /** There is no file and no folder among them. */
        class Nothing : Failure("no files")

        class TooLarge(val size: Long) : Failure("$size bytes or more")

        class TooMany : Failure("more than $MAX_PARTS files and folders")

        /** A path, or all of them together, is longer than a copy takes. */
        class LongPath(path: String) : Failure("a path of ${path.length} characters")

        class Unread(name: String, cause: Throwable? = null) : Failure("$name cannot be read", cause)
    }

    /** A file or a folder of another app, as its provider shows it. */
    interface Source {
        val name: String
        val dir: Boolean

        fun open(): InputStream

        /** What is in a folder. */
        fun children(): List<Source>
    }

    /** One choice of files, whole. */
    class Lot internal constructor(internal val folder: File, val parts: List<MediaPart>) {
        /** Names the lot for as long as it is there. */
        val id: String get() = folder.name
        val size: Long get() = parts.sumOf { it.size }
    }

    /** Begins a lot, which waits here only once it is whole (Draft.finish). */
    fun draft(): Draft {
        dir.mkdirs()
        // Named by time, for their order and their age.
        return Draft("%013d-%s".format(now(), UUID.randomUUID()))
    }

    /** The lots that wait, the oldest first. */
    fun lots(): List<Lot> = names().filter { !it.startsWith(".") }.sorted().mapNotNull { lot(File(dir, it)) }

    private fun lot(folder: File): Lot? {
        val files = try {
            ScreenFiles.ADAPTER.decode(File(folder, LIST).readBytes())
        } catch (_: IOException) {
            return null
        }
        return Lot(folder, files.parts.map { if (it.dir) it else it.copy(file_ = File(folder, it.file_).path) })
    }

    /** Erases a lot: it was sent, or the person does not want to send it. */
    fun remove(lot: Lot) {
        lot.folder.deleteRecursively()
    }

    /** Erases what waited too long, and what was never copied whole. */
    fun clean() {
        for (name in names()) {
            val began = name.removePrefix(".").substringBefore('-').toLongOrNull()
            val age = if (began == null) Long.MAX_VALUE else now() - began
            // A time to come is of a clock that was wrong.
            if (age > (if (name.startsWith(".")) COPYING else KEPT) || age < -KEPT) File(dir, name).deleteRecursively()
        }
    }

    private fun names(): List<String> = dir.list()?.toList().orEmpty()

    /**
     * A lot while its files are copied into it, on one thread. One that is not
     * finished is dropped ([drop]).
     */
    inner class Draft internal constructor(
        /** The name that its lot will have (Lot.id). */
        val id: String,
    ) {
        private val folder = File(dir, ".$id").apply { if (!mkdir()) throw IOException("cannot make $this") }
        private val parts = mutableListOf<MediaPart>()
        private val names = mutableSetOf<String>()
        private var size = 0L
        private var paths = 0
        private var failed: Exception? = null

        /** Copies a file, or a folder with all that is in it, in pieces. */
        fun add(source: Source) {
            try {
                put(source, FileNames.free(source.name, names))
            } catch (e: Exception) {
                failed = e
                throw e
            }
        }

        private fun put(source: Source, path: String) {
            paths += path.encodeToByteArray().size
            if (!FileNames.fits(path) || paths > MAX_PATHS) throw Failure.LongPath(path)
            if (parts.size >= MAX_PARTS) throw Failure.TooMany()
            if (!source.dir) {
                val name = parts.size.toString()
                parts += MediaPart(path = path, size = copy(source, File(folder, name)), file_ = name)
                return
            }
            parts += MediaPart(path = path, dir = true)
            val inside = reading(source) { source.children() }.sortedBy { it.name }
            // Two names may become one, as "a:b" and "a_b" do.
            val taken = mutableSetOf<String>()
            for (child in inside) put(child, path + "/" + FileNames.free(child.name, taken))
        }

        private fun copy(source: Source, to: File): Long {
            val from = reading(source) { source.open() }
            var here = 0L
            from.use {
                to.outputStream().use { out ->
                    val buffer = ByteArray(64 shl 10)
                    while (true) {
                        val n = reading(source) { from.read(buffer) }
                        if (n < 0) break
                        here += n
                        if (size + here > most) throw Failure.TooLarge(size + here)
                        out.write(buffer, 0, n)
                    }
                }
            }
            size += here
            return here
        }

        /** A provider of another app throws what it likes. */
        private fun <T> reading(source: Source, work: () -> T): T = try {
            work()
        } catch (e: Exception) {
            throw Failure.Unread(source.name, e)
        }

        /**
         * The lot, whole: it waits in the outbox from now on. After an add
         * that failed there is none, so that nobody sends a part of what the
         * person chose.
         */
        fun finish(): Lot {
            failed?.let { throw it }
            if (parts.isEmpty()) throw Failure.Nothing()
            File(folder, LIST).writeBytes(ScreenFiles(lot = id, parts = parts).encode())
            val whole = File(dir, id)
            if (!folder.renameTo(whole)) throw IOException("cannot make $whole")
            return lot(whole) ?: throw IOException("cannot read $whole")
        }

        /** Erases what was copied, unless the lot is whole. */
        fun drop() {
            folder.deleteRecursively()
        }
    }

    companion object {
        /** The largest copy, all its files together, as in the core. */
        const val MAX_SIZE = 1L shl 30

        /** The most files and folders of a copy, and the most bytes of all their paths. */
        const val MAX_PARTS = 10_000
        const val MAX_PATHS = 2 shl 20

        /** How long files wait to be sent, and how long the copying of some may take before it counts as broken off. */
        const val KEPT = 24 * 3_600_000L
        const val COPYING = 3_600_000L

        /** What a lot's folder says it holds. */
        private const val LIST = "files"
    }
}
