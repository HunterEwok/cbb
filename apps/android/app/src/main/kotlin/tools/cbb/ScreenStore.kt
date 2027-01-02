// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.util.Log
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.setValue
import cbb.api.v1.Screen
import cbb.api.v1.ScreenOpen
import cbb.api.v1.ScreenPress
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.launch
import tools.cbb.kit.Engine
import tools.cbb.kit.ScreenLogic
import tools.cbb.kit.button

/**
 * The open screens of the shared logic (docs/screens.md), for the views. All
 * of it runs on the main thread, in [scope], which outlives every view.
 * [confirming] runs the work of the press of a button with what the person's
 * face, finger or code opened for it, and throws when they did not confirm.
 */
internal class ScreenStore(
    private val logic: ScreenLogic,
    private val scope: CoroutineScope,
    private val confirming: suspend (button: String, work: suspend () -> Unit) -> Unit = { _, work -> work() },
) {
    private val shown = mutableStateMapOf<String, Screen>()
    private val refusals = mutableStateMapOf<String, Exception>()

    /**
     * How many times a defect of the logic closed the screens. The view of a
     * screen goes when it changes.
     */
    var defects by mutableIntStateOf(0)
        private set

    /** Runs after a screen changed. */
    var changed: (Screen) -> Unit = {}

    /** Runs after a defect of the logic closed the screens; the log has it. */
    var broke: (Engine.Failure) -> Unit = {}

    /** Runs after the person did not confirm a button of a screen. */
    var refused: (screen: String, why: Exception) -> Unit = { _, _ -> }

    /** The screens that open now, and the view that each open one is of. */
    private val opening = mutableSetOf<String>()
    private val views = mutableMapOf<String, Any>()

    /** The screens that wait for their view, which Android makes again. */
    private val turning = mutableMapOf<String, ScreenOpen>()

    init {
        logic.changed = { name ->
            val screen = logic.screens[name]
            if (screen == null) {
                shown.remove(name)
            } else {
                shown[name] = screen
                changed(screen)
                // The person pressed it already, by what they gave before.
                if (screen.now.isNotEmpty()) pressing(screen.now, name)
            }
        }
        logic.broke = {
            defects++
            broke(it)
        }
    }

    /** Only what [showcase] gave shows, and nothing opens, closes or is pressed. */
    private var frozen = false

    /** Shows these screens with no logic behind them, for the pictures of the stores (AppModel.showcase). */
    fun showcase(screens: List<Screen>) {
        frozen = true
        shown.clear()
        screens.forEach { shown[it.name] = it }
    }

    /** The screen as it stands; null while it is not open. */
    operator fun get(name: String): Screen? = shown[name]

    /** Why the last press did not go to the logic: the person did not confirm it. */
    fun unconfirmed(screen: String): Exception? = refusals[screen]

    fun opens(name: String): Boolean = name in opening

    suspend fun open(screen: String) = open(ScreenOpen(screen = screen))

    /** With [view] the screen is that view's, which closes it as it goes. */
    suspend fun open(open: ScreenOpen, view: Any? = null) {
        if (frozen) return
        val name = open.screen
        shown.remove(name)
        refusals.remove(name)
        if (view == null) views.remove(name) else views[name] = view
        opening += name
        try {
            logic.open(open)
        } finally {
            opening -= name
        }
    }

    /** Returns once the engine answered all that followed from the press. */
    suspend fun press(button: String, on: String, with: ScreenPress = ScreenPress()) {
        val pressed = shown[on]?.button(button) ?: return
        if (!pressed.can || frozen) return
        refusals.remove(on)
        if (!pressed.confirm) return logic.press(button, on, with)
        try {
            confirming(button) { logic.press(button, on, with) }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            Log.w("cbb", "$button was not confirmed", e)
            refusals[on] = e
            refused(on, e)
        }
    }

    /** The same, for a view, which does not wait. */
    fun pressing(button: String, on: String, with: ScreenPress = ScreenPress()) {
        scope.launch { press(button, on, with) }
    }

    suspend fun close(screen: String) {
        if (frozen) return
        shown.remove(screen)
        refusals.remove(screen)
        views.remove(screen)
        logic.close(screen)
    }

    /** A view that shows the screen came. It goes on with one that was open before Android made the view again. */
    fun came(open: ScreenOpen, view: Any) {
        if (turning.remove(open.screen) == open && shown[open.screen] != null) {
            views[open.screen] = view
        } else {
            scope.launch(start = CoroutineStart.UNDISPATCHED) { open(open, view) }
        }
    }

    /** The view goes, and the screen with it unless another view opened it since. */
    fun went(open: ScreenOpen, view: Any, turns: Boolean) {
        if (views[open.screen] !== view) return
        if (turns) turning[open.screen] = open else scope.launch { if (views[open.screen] === view) close(open.screen) }
    }
}

/** Opens a screen of the shared logic for as long as this shows. */
@Composable
internal fun Opens(screens: ScreenStore, open: ScreenOpen) {
    val activity = LocalActivity.current
    DisposableEffect(screens, open) {
        val view = Any()
        screens.came(open, view)
        onDispose { screens.went(open, view, turns = activity?.isChangingConfigurations == true) }
    }
}
