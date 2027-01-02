// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.15

QtObject {
    enum Urgency { Low, Normal, Critical }
    property string appName
    property string appIcon
    property string summary
    property string body
    property string previewSummary
    property string previewBody
    property int urgency
    property int replacesId: 0
    property int expireTimeout: -1
    signal clicked()
    signal closed(int reason)
    function publish() {
        if (replacesId === 0)
            replacesId = phone.note()
        phone.published(replacesId, body)
    }
    function close() {
        phone.closed(replacesId)
        replacesId = 0
    }
}
