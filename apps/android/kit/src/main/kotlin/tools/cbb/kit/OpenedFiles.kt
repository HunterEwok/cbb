// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.MediaPart
import java.io.File
import java.io.IOException
import java.util.UUID

/**
 * Files that another device sent here, opened for the person to save or share
 * (docs/apps.md, "Files on phones and tablets"). The engine keeps them sealed;
 * here they lie open until [close] or the app's next start.
 */
class OpenedFiles(root: File) {
    private val folder = File(root, UUID.randomUUID().toString()).apply { if (!mkdirs()) throw IOException("cannot make $this") }

    /** Where the engine puts them (clip.media): a folder that is not there yet. */
    val into = File(folder, "files")

    /** What the engine opened, each with the file it is in. */
    var parts: List<MediaPart> = emptyList()
        private set

    /** The files among them that lie in [into], and only these. */
    val files: List<MediaPart> get() = parts.filter { !it.dir && File(it.file_).canonicalFile.startsWith(into.canonicalFile) }

    fun opened(parts: List<MediaPart>) {
        this.parts = parts
    }

    /** Erases them. */
    fun close() {
        folder.deleteRecursively()
    }

    companion object {
        /** Erases all that an app that ended left open. */
        fun closeAll(root: File) {
            root.deleteRecursively()
        }
    }
}
