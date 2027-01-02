// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

// The line about the person's last action.
Para {
    objectName: "note"
    kind: app.failed ? "error" : ""
    text: app.message
}
