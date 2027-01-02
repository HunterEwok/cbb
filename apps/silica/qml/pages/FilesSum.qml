// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// What a person reads of some files: the first of their names, how many and
// how large.
Column {
    property var sum: ({})

    width: parent ? parent.width : 0

    Para {
        kind: "hint"
        maximumLineCount: 1
        truncationMode: TruncationMode.Fade
        wrapMode: Text.NoWrap
        text: (parent.sum.names || []).slice(0, 5).join(", ")
    }
    Para {
        kind: "hint"
        text: T.t("files_count", parent.sum.files || 0) + " · " + T.size(parent.sum.size)
    }
}
