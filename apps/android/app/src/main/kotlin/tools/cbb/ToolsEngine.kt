// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.util.Log
import java.io.File
import tools.cbb.kit.Engine

/**
 * The process's engine of no group (Engine.tools; docs/api.md, "The engine
 * without a key"), on a folder of its own in the app's files that are not
 * backed up: push keys, registrations and bodies, bug reports and release
 * files go through it, also when the push receiver runs without the app's
 * group. It opens on first use and stays open for the process.
 */
object ToolsEngine {
    private const val TAG = "cbb"

    @Volatile
    private var one: Engine? = null

    fun of(c: Context): Engine =
        one ?: synchronized(this) {
            one ?: Engine.tools(File(c.applicationContext.noBackupFilesDir, "engine-tools").apply { mkdirs() }.path) { Log.i(TAG, "engine tools: $it") }
                .also { one = it }
        }
}
