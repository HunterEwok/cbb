// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Share 1.0

// Gives a text or files to another app, through the system's share page.
Item {
    function text(text, name) {
        action.mimeType = "text/plain"
        action.resources = [{ "data": text, "name": name, "type": "text/plain" }]
        action.trigger()
    }
    function files(paths) {
        // The system reads the kind of each file itself.
        action.mimeType = paths.length === 1 ? "" : "*/*"
        action.resources = paths
        action.trigger()
    }

    ShareAction { id: action }
}
