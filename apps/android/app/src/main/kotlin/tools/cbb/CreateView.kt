// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import cbb.api.v1.CreateScreen
import cbb.api.v1.Screen
import tools.cbb.kit.Screens.CR

/**
 * The screen CR until the recovery key is there (docs/scenario.md): this
 * device makes a group. The recovery key has a view of its own
 * (RecoverySheetDialog).
 */
@Composable
internal fun CreateView(screen: Screen, problem: AppModel.Note?, press: Pressed) {
    Column(Modifier, verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium)) {
        Problem(CR.name, problem)
        Waits(screen)
        when (screen.create?.step) {
            CreateScreen.Step.BEGIN -> LogicButton(screen, CR.create, stringResource(R.string.create_group), Look.ACCENT) { press(CR.create) }
            CreateScreen.Step.KEYS_IN_FILE -> KeysInFile(screen, CR.keysInFile, press)
            else -> {}
        }
    }
}
