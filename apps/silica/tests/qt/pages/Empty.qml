// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// An app with an empty page, over which a test shows one of the app's own.
ApplicationWindow {
    initialPage: Component { Page {} }

    // Shows one of the app's own views, which is no page, with these.
    property Component host: Component {
        Page {
            property string view
            property var given: ({})
            SilicaFlickable {
                anchors.fill: parent
                contentHeight: column.height
                Column {
                    id: column
                    width: parent.width
                    Loader {
                        width: parent.width
                        Component.onCompleted: setSource(view, given)
                    }
                }
            }
        }
    }
}
