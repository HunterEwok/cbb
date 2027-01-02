// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

QtObject {
    property string title
    property string mimeType
    property var resources: []
    property int times: 0
    function trigger() {
        times++
    }
}
