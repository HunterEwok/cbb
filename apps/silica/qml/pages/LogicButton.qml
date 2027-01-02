// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import "logic.js" as Logic

// A button of the shared logic, which its name of docs/scenario.md is also the
// name of for the tests. fits: what the person typed has the form.
WideButton {
    property var screen
    property string name
    property bool fits: true

    objectName: name
    enabled: fits && Logic.can(screen, name)
}
