// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.net.Uri
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode

/**
 * The button never reads back what the app itself wrote into the clipboard
 * (docs/design.md, "The one button"): an image the app put there is the
 * group's copy, not an unreadable clipboard; another address of the app's
 * own files stays refused. The images are written as Clipboard.writeImage
 * writes them, by an address of the app's FileProvider.
 */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35])
@ConscryptMode(ConscryptMode.Mode.OFF)
class OwnWriteTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val cm = context.getSystemService(ClipboardManager::class.java)

    private fun own(path: String): Uri = Uri.parse("content://${context.packageName}.files/$path")

    private fun writeImage(uri: Uri, key: String) {
        cm.setPrimaryClip(ClipData("cbb", arrayOf("image/png"), ClipData.Item(uri)))
        Clipboard.wrote(context, cm, key, uri)
    }

    @Test
    fun anImageTheAppWroteIsItsOwn() {
        writeImage(own("received/own.png"), "\u0000image:aa")
        assertEquals(Clipboard.Board.Own("\u0000image:aa"), Clipboard.readForSync(context))
    }

    @Test
    fun aCopyMadeSinceIsReadAgain() {
        writeImage(own("received/own2.png"), "\u0000image:bb")
        cm.setPrimaryClip(ClipData.newPlainText("", "copied since"))
        assertEquals(Clipboard.Board.Text("copied since"), Clipboard.readForSync(context))
    }

    @Test
    fun anotherAddressOfTheAppsFilesStaysRefused() {
        writeImage(own("received/own3.png"), "\u0000image:cc")
        cm.setPrimaryClip(ClipData("", arrayOf("image/png"), ClipData.Item(own("invites/invite.cbb"))))
        assertThrows(Clipboard.Unreadable::class.java) { Clipboard.readForSync(context) }
    }
}
