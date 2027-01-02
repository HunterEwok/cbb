// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

QtObject {
    property string method
    property var capabilities: []
    property bool registerName: false
    signal triggered(var resources)
}
