// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

Dialog {
    property string title
    property ListModel selectedContent: ListModel {}
    canAccept: selectedContent.count > 0
}
