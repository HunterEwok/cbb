// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.15

Item {
    enum Fill { Stretch, PreserveAspectFit, PreserveAspectCrop }
    property var source
    property int fillMode
    property bool autoOrientation
}
