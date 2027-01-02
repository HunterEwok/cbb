// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.util.Log
import androidx.core.content.FileProvider
import cbb.api.v1.Error
import java.io.ByteArrayOutputStream
import java.io.File
import tools.cbb.kit.Engine

/**
 * An invitation as a file of one line, which the system's sheet shares and
 * another device opens (docs/scenario.md, IN3 and JI1).
 */
internal object InvitationFile {
    /** The text of a file that the person chose. It is one short line: a big file is none. */
    fun read(context: Context, uri: Uri): String {
        val bytes = try {
            (context.contentResolver.openInputStream(uri) ?: throw java.io.IOException("nothing opens $uri")).use { readUpTo(it, MOST + 1) }
        } catch (e: Exception) {
            throw Engine.Failure(Error(code = "join/file", kind = Error.Kind.FAILED, message = "The file did not read.", details = e.toString()))
        }
        if (bytes.size > MOST) throw Engine.Failure(Error(code = "join/not_invite", kind = Error.Kind.REFUSED, message = "The file is no invitation.", details = "more than $MOST bytes"))
        return bytes.decodeToString().trim()
    }

    /** Opens the system's sheet with the invitation: its file, or its text where the file is not written. */
    fun share(context: Context, text: String) {
        val send = Intent(Intent.ACTION_SEND)
        try {
            val file = File(folder(context).apply { mkdirs() }, "cbb.cbbinvite").apply { writeText(text + "\n") }
            val uri = FileProvider.getUriForFile(context, "${context.packageName}.files", file)
            send.setType("application/octet-stream").putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            send.clipData = ClipData.newRawUri("", uri)
        } catch (e: Exception) {
            Log.e("cbb", "the file of the invitation", e)
            send.setType("text/plain").putExtra(Intent.EXTRA_TEXT, text)
        }
        context.startActivity(Intent.createChooser(send, context.getString(R.string.invite_share)))
    }

    /** The invitation is over, and its file goes. */
    fun remove(context: Context) {
        folder(context).deleteRecursively()
    }

    private fun folder(context: Context) = File(context.cacheDir, "invites")

    private fun readUpTo(input: java.io.InputStream, max: Int): ByteArray {
        val out = ByteArrayOutputStream()
        val chunk = ByteArray(1024)
        while (out.size() < max) {
            val n = input.read(chunk, 0, minOf(chunk.size, max - out.size()))
            if (n < 0) break
            out.write(chunk, 0, n)
        }
        return out.toByteArray()
    }

    private const val MOST = 4096
}
