// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Share 1.0

// CBB in the system's share menu (the desktop entry's X-Share Methods text,
// secret and files): a text shared to it goes to the group as this phone's
// copy, or as a secret with Send as a secret; images and files ask for their
// device (docs/scenario.md, SF). Loaded apart, so that a system without Sailfish.Share still runs
// the app.
Item {
    id: target
    objectName: "shares"
    // Files ask for their device: the app comes to the front.
    signal asks()

    function sendTexts(resources, secret) {
        for (var i = 0; i < resources.length; i++) {
            var r = resources[i]
            if (!r || typeof r.data !== "string" || r.data === "")
                continue
            if (r.type === undefined || r.type === ShareResource.StringDataType)
                app.member.sendText(r.data, secret)
        }
    }

    // For the tests, which press the entries as the system does.
    readonly property var providers: [texts, secrets, files]

    ShareProvider {
        id: texts
        method: "text"
        capabilities: ["text/plain"]

        onTriggered: sendTexts(resources, false)
    }

    ShareProvider {
        id: secrets
        method: "secret"
        capabilities: ["text/plain"]

        onTriggered: sendTexts(resources, true)
    }

    ShareProvider {
        id: files
        method: "files"
        capabilities: ["image/*", "video/*", "audio/*", "application/*", "text/*"]

        onTriggered: {
            var paths = []
            for (var i = 0; i < resources.length; i++) {
                var r = resources[i]
                if (r && typeof r.filePath === "string" && r.filePath !== "")
                    paths.push(r.filePath)
                else if (typeof r === "string" && r !== "")
                    paths.push(r.replace(/^file:\/\//, ""))
            }
            target.asks()
            app.shareFiles(paths)
        }
    }
}
