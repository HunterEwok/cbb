// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Nemo.Notifications 1.0
import "../pages/text.js" as T

// Shows the group's events (src/events.h) as the system's notifications.
// Loaded apart, so that a system without the module still runs the app.
Item {
    id: notifier
    objectName: "notifier"
    // The person pressed one: the app comes to the front.
    signal pressed()

    // Those of files, by the files' ID.
    property var files: ({})

    function show(note, text) {
        note.body = text
        note.previewBody = text
        note.publish()
    }

    Component {
        id: one
        Notification {
            // The files that it tells of, or nothing.
            property string lot
            appName: T.t("app_name")
            summary: T.t("app_name")
            previewSummary: T.t("app_name")
            urgency: Notification.Normal
            onClicked: {
                notifier.pressed()
                if (lot !== "")
                    app.files.press(lot)
            }
        }
    }
    property var event: one.createObject(notifier)

    Connections {
        target: app.events
        onPosted: {
            notifier.event.replacesId = 0
            notifier.show(notifier.event, text)
        }
        onFilesPosted: {
            var all = notifier.files
            if (!all[id])
                all[id] = one.createObject(notifier, { lot: id })
            notifier.show(all[id], text)
        }
        onFilesGone: {
            var all = notifier.files
            if (!all[id])
                return
            all[id].close()
            all[id].destroy()
            delete all[id]
        }
    }
}
