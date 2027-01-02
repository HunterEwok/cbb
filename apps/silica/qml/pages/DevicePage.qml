// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// A device's card as a page of its own, for a phone.
Page {
    id: page
    property alias deviceId: card.deviceId

    DeviceCard {
        id: card
        anchors.fill: parent
        onClosed: closer.close()
    }
    Closer {
        id: closer
        page: page
    }
}
