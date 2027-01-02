// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import "logic.js" as Logic

// Why nothing can be pressed while the engine is out of reach.
Para {
    property var screen

    objectName: screen ? screen.name + ".away" : ""
    kind: "hint"
    text: Logic.waits(screen) === "ENGINE" ? Logic.waitText("ENGINE") : ""
}
