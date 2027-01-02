// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// A button under another, in the middle of its page. danger: it has
// consequences.
Button {
    property bool danger: false

    anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
    preferredWidth: Theme.buttonWidthLarge
    width: Math.min(implicitWidth, parent ? parent.width - 2 * Theme.horizontalPageMargin : implicitWidth)
    color: danger ? Theme.errorColor : Theme.primaryColor
}
