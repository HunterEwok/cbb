// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

Text {
    property int truncationMode
    property bool highlighted
    color: highlighted ? Theme.highlightColor : Theme.primaryColor
    font.pixelSize: Theme.fontSizeMedium
}
