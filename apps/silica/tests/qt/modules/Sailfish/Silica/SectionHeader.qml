// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

Label {
    x: Theme.horizontalPageMargin
    width: (parent ? parent.width : 0) - 2 * x
    height: Theme.itemSizeExtraSmall
    horizontalAlignment: Text.AlignRight
    color: Theme.highlightColor
}
