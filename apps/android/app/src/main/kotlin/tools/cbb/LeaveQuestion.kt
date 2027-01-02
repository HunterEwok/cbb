// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import androidx.annotation.StringRes
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import cbb.api.v1.LeaveScreen
import cbb.api.v1.Screen
import tools.cbb.kit.Screens.LV
import tools.cbb.kit.can

/**
 * The question of the screen LV (docs/scenario.md): this device leaves the
 * group, or ends it for every device as its main one. The shared logic says
 * which question it is (docs/screens.md).
 */
internal class LeaveQuestion(val screen: Screen, private val context: Context) {
    private val leave = screen.leave ?: LeaveScreen()
    private val names get() = listed(context, leave.others)

    /** The button that says yes; null where nothing is asked. */
    val button: String? get() = screen.buttons.firstOrNull()?.name

    @get:StringRes
    val title: Int get() = when (leave.step) {
        LeaveScreen.Step.CLOSE -> R.string.close_group_question
        LeaveScreen.Step.BEHIND -> R.string.leave_behind_title
        else -> R.string.leave_question
    }

    @get:StringRes
    val action: Int get() = when (leave.step) {
        LeaveScreen.Step.CLOSE -> R.string.close_group
        LeaveScreen.Step.BEHIND -> R.string.leave_behind
        LeaveScreen.Step.LEAVE -> if (leave.closed) R.string.leave_group else R.string.leave
        else -> R.string.leave_group
    }

    val message: String get() = when {
        leave.step == LeaveScreen.Step.CLOSE ->
            context.getString(R.string.close_group_text, names)
        leave.step == LeaveScreen.Step.BEHIND -> behind.joinToString("\n\n")
        leave.closed ->
            context.getString(R.string.leave_closed_text)
        else ->
            context.getString(R.string.leave_text)
    }

    /**
     * What leaving without closing means, by paragraph. The recovery key
     * comes first, unless nobody kept one.
     */
    private val behind: List<String> get() = listOfNotNull(
        context.getString(R.string.leave_behind_key),
        if (leave.recovery) context.getString(R.string.leave_behind_recovery) else null,
        context.getString(R.string.leave_behind_text, names),
    )

    /** Why the group is as it was. */
    @get:StringRes
    val failed: Int get() = if (leave.step == LeaveScreen.Step.CLOSE) R.string.group_not_closed_yet else R.string.device_did_not_leave

    companion object {
        /** What covers every other screen while the engine does it; null else. */
        @StringRes
        fun covering(screen: Screen?): Int? = when (screen?.waits) {
            Screen.Wait.What.LEAVES -> R.string.leaving_now
            Screen.Wait.What.CLOSES -> R.string.closing_now
            else -> null
        }
    }
}

/**
 * Asks the questions of LV, one after the other, over every screen
 * (AppModel.askToLeave).
 */
@Composable
internal fun LeaveDialog(model: AppModel) {
    val screen = model.screens[LV.name] ?: return
    LeaveDialog(screen, model.leaves, model.problem(screen), { model.leaves = AppModel.Leaves.NO }, model::leave)
}

@Composable
internal fun LeaveDialog(screen: Screen, leaves: AppModel.Leaves, problem: AppModel.Note?, dismiss: () -> Unit, leave: (button: String) -> Unit) {
    val question = LeaveQuestion(screen, LocalContext.current)
    val button = question.button
    when (leaves) {
        AppModel.Leaves.NO -> Unit
        AppModel.Leaves.FAILED -> {
            val palette = LocalPalette.current
            AlertDialog(
                onDismissRequest = dismiss,
                title = { Text(stringResource(question.failed)) },
                text = { Problem(LV.name, problem) },
                confirmButton = { TextButton(onClick = dismiss) { Text(stringResource(R.string.root_changed_ok)) } },
                containerColor = palette.surface,
                titleContentColor = palette.text,
                textContentColor = palette.textDim,
            )
        }
        AppModel.Leaves.ASKS -> if (button != null) {
            Question(stringResource(question.title), question.message, stringResource(question.action), dismiss = dismiss, tag = button, able = screen.can(button)) { leave(button) }
        }
    }
}
