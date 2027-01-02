// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.util.Log
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

/**
 * The entry to the app (docs/apps.md, "Entering the app"): each time it comes
 * to the front it asks for the fingerprint, the face or the screen lock, and
 * shows no screen before. [asks]: whether this device has anything to ask
 * with; without, the app opens at once. [ask] asks the person and throws when
 * they did not confirm. Times are those of a clock that never goes back.
 */
internal class Entry(private val scope: CoroutineScope, private val asks: () -> Boolean, private val ask: suspend () -> Unit) {
    /** Whether the lock covers the app. */
    var locked by mutableStateOf(false)
        private set

    /** The person was not asked yet since the app came to the front. */
    private var first = false
    private var asking = false

    /** When the app opened a screen of another app for an answer; null else. */
    private var errand: Long? = null

    /** When the person left the app that they had entered; null before they entered it. */
    private var out: Long? = null

    fun leavesFor(now: Long) {
        errand = now
    }

    /** The app is no longer in front. */
    fun left(now: Long) {
        // The screen of the system that asks may cover the app too.
        if (asking) return
        out = if (locked) null else now
    }

    /** The app comes to the front, for the first time or again. */
    fun comes(now: Long) {
        if (asking) return
        val back = errand != null && out?.let { now - it < ERRAND_MS } == true
        errand = null
        out = null
        locked = !back && asks()
        first = locked
    }

    /** Asks at once as the app comes, and after a cancel only when the person presses [Unlock]. */
    fun asksFirst() {
        if (!first) return
        first = false
        enter()
    }

    fun enter() {
        if (asking || !locked) return
        asking = true
        scope.launch {
            try {
                ask()
                locked = false
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Log.i("cbb", "the app stays locked", e)
            } finally {
                asking = false
            }
        }
    }

    private companion object {
        /** How long a choice of files may take before the app asks again. */
        const val ERRAND_MS = 120_000L
    }
}

/**
 * The lock over the app and over the pages that were open when the person left
 * it, in a window of its own for that; the back gesture leaves the app.
 */
@Composable
internal fun LockOver(entry: Entry) {
    val activity = LocalActivity.current
    Dialog(
        onDismissRequest = { activity?.moveTaskToBack(true) },
        properties = DialogProperties(dismissOnClickOutside = false, usePlatformDefaultWidth = false, decorFitsSystemWindows = false),
    ) { LockScreen(entry::enter) }
}

@Composable
internal fun LockScreen(unlock: () -> Unit) {
    AppBackground {
        Column(
            Modifier.fillMaxSize(),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(Tokens.spacingLarge, Alignment.CenterVertically),
        ) {
            Text("🔒", style = MaterialTheme.typography.displaySmall, modifier = Modifier.clearAndSetSemantics {})
            AccentButton(stringResource(R.string.unlock), unlock, Modifier.width(220.dp).testTag("unlock"))
        }
    }
}
