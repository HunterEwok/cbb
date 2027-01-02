// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

// Why the last step of the screen did not work.
Para {
    property var screen

    objectName: screen ? screen.name + ".problem" : ""
    kind: "error"
    text: screen ? screen.said || "" : ""
}
