// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import "logic.js" as Logic

// What the screen waits for.
Waiting {
    property var screen

    objectName: screen ? screen.name + ".wait" : ""
    text: Logic.waitText(Logic.waits(screen))
}
