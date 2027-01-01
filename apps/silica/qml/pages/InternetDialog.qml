// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// The question before this phone syncs over the internet for the first time
// (HM8).
AskDialog {
    objectName: S.HM.agree
    able: Logic.can(app.screens.HM, S.HM.agree)
    title: T.t("turn_sync_over")
    body: T.t("away_dialog_text")
    yes: T.t("away_turn_on")
    onAccepted: app.screens.press(S.HM.agree, S.HM.screen, {})
    onRejected: app.screens.press(S.HM.decline, S.HM.screen, {})
}
