// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import Sailfish.Pickers 1.0

// The system's choice of one file, handed to picked as its path.
FilePickerPage {
    property var picked

    onSelectedContentPropertiesChanged: {
        if (selectedContentProperties && selectedContentProperties.filePath && picked)
            picked(selectedContentProperties.filePath)
    }
}
