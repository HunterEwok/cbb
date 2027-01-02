// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import java.io.IOException
import java.io.InputStream
import tools.cbb.kit.Outbox

/**
 * A file, or a folder that the person chose in the system's picker, of another
 * app: what that app's own provider hands over, and nothing else
 * ([Files.foreign]).
 */
internal class PickedFile private constructor(
    private val context: Context,
    private val uri: Uri,
    override val name: String,
    /** The ID of the folder in its provider's tree; null for a file. */
    private val folder: String?,
) : Outbox.Source {
    override val dir: Boolean get() = folder != null

    override fun open(): InputStream = context.contentResolver.openInputStream(uri) ?: throw IOException("its provider opens nothing")

    override fun children(): List<Outbox.Source> {
        val inside = DocumentsContract.buildChildDocumentsUriUsingTree(uri, folder)
        val columns = arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID, DocumentsContract.Document.COLUMN_DISPLAY_NAME, DocumentsContract.Document.COLUMN_MIME_TYPE)
        val rows = context.contentResolver.query(inside, columns, null, null, null) ?: throw IOException("its provider lists nothing")
        return rows.use { c ->
            buildList {
                while (c.moveToNext()) {
                    val id = c.getString(0)
                    val isFolder = c.getString(2) == DocumentsContract.Document.MIME_TYPE_DIR
                    add(PickedFile(context, DocumentsContract.buildDocumentUriUsingTree(uri, id), c.getString(1) ?: id, if (isFolder) id else null))
                }
            }
        }
    }

    companion object {
        /** The files behind the URIs that Share, a picker or a drop gave. */
        fun files(context: Context, uris: List<Uri>): List<PickedFile> = uris.map { uri ->
            check(context, uri)
            PickedFile(context, uri, nameOf(context, uri), null)
        }

        /** The folder behind the URI of a tree, with all that is in it. */
        fun folder(context: Context, tree: Uri): PickedFile {
            check(context, tree)
            val id = DocumentsContract.getTreeDocumentId(tree)
            val uri = DocumentsContract.buildDocumentUriUsingTree(tree, id)
            return PickedFile(context, uri, nameOf(context, uri), id)
        }

        private fun check(context: Context, uri: Uri) {
            if (!Files.foreign(context, uri)) throw Outbox.Failure.Unread("${uri.scheme}://${uri.authority}", IOException("not a file another app shares"))
        }

        /** What its provider calls it. Without a name of its own it is a file all the same. */
        private fun nameOf(context: Context, uri: Uri): String {
            val given = try {
                context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
            } catch (e: Exception) {
                throw Outbox.Failure.Unread("${uri.scheme}://${uri.authority}", e)
            }
            return given?.ifEmpty { null } ?: uri.lastPathSegment?.substringAfterLast('/')?.ifEmpty { null } ?: "file"
        }
    }
}

/** Copies what the person chose into the outbox. */
internal fun Outbox.Draft.add(files: List<Outbox.Source>) = files.forEach(::add)

/** Why a choice of files does not go, in the app's words. */
internal fun outboxText(e: Outbox.Failure): Int = when (e) {
    is Outbox.Failure.Nothing -> R.string.there_files_send
    is Outbox.Failure.TooLarge -> R.string.files_larger_than
    is Outbox.Failure.TooMany -> R.string.these_more_than
    is Outbox.Failure.LongPath -> R.string.names_files_folders
    is Outbox.Failure.Unread -> R.string.files_not_read
}
