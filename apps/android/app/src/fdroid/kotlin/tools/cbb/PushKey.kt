// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.util.Log
import androidx.core.content.edit
import tools.cbb.kit.Releases

/**
 * The public key (VAPID, RFC 8292) under which this phone registers at its
 * distributor: the one with which the project's push service signs its posts
 * (docs/wake.md). The distributor then takes posts from nobody else, and some
 * give no endpoint without it. The signed keys.json lists it
 * (docs/protocol.md, section 16), so that it can change without a new app.
 */
internal object PushKey {
    private const val TAG = "cbb"

    /** The push service's address, by which keys.json lists its key. */
    private const val SERVICE = "cbb.tools"
    private const val KEY = "vapid.key"
    private const val ASKED = "vapid.asked"
    private const val SEEN = "vapid.keys_seq"
    private const val DAY_MS = 24L * 3600 * 1000

    private fun prefs(c: Context) = c.getSharedPreferences("push", Context.MODE_PRIVATE)

    /**
     * The key, asked for once a day; null while the project lists none. What
     * was read before holds when the file does not come or does not check out.
     * It waits for the network: not on the main thread.
     */
    fun current(
        c: Context,
        nowMS: Long = System.currentTimeMillis(),
        roots: List<Releases.Key>? = null,
        file: () -> Releases.File = ApkUpdate::keys,
    ): String? {
        val p = prefs(c)
        if (nowMS - p.getLong(ASKED, Long.MIN_VALUE / 2) !in 0..<DAY_MS) {
            try {
                val (keys, seen) = Releases.vapid(ToolsEngine.of(c), file(), SERVICE, roots, nowMS, Releases.Seen(keysSeq = p.getLong(SEEN, 0)))
                p.edit {
                    putString(KEY, keys.firstOrNull())
                    putLong(SEEN, seen.keysSeq)
                    putLong(ASKED, nowMS)
                }
            } catch (e: Exception) {
                Log.w(TAG, "push: the push service's key is not read; the one before holds", e)
            }
        }
        return p.getString(KEY, null)
    }

    /** A distributor wants a key that this phone does not have: it is asked for again at the next start. */
    fun missed(c: Context) = prefs(c).edit { remove(ASKED) }
}
