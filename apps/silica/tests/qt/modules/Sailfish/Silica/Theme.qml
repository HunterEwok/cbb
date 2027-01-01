// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

pragma Singleton
import QtQuick 2.6

QtObject {
    readonly property real pixelRatio: 1
    readonly property color primaryColor: "#ffffff"
    readonly property color secondaryColor: "#b0b0b0"
    readonly property color highlightColor: "#8fd0ff"
    readonly property color secondaryHighlightColor: "#6f9fc0"
    readonly property color highlightBackgroundColor: "#3080c0"
    readonly property color highlightDimmerColor: "#101820"
    readonly property color errorColor: "#ff6060"
    readonly property real highlightBackgroundOpacity: 0.3
    readonly property int horizontalPageMargin: 24
    readonly property int paddingSmall: 6
    readonly property int paddingMedium: 12
    readonly property int paddingLarge: 24
    readonly property int fontSizeTiny: 16
    readonly property int fontSizeExtraSmall: 18
    readonly property int fontSizeSmall: 20
    readonly property int fontSizeMedium: 24
    readonly property int fontSizeLarge: 28
    readonly property int fontSizeExtraLarge: 34
    readonly property int fontSizeHuge: 42
    readonly property int iconSizeSmall: 32
    readonly property int iconSizeSmallPlus: 40
    readonly property int iconSizeMedium: 64
    readonly property int itemSizeExtraSmall: 56
    readonly property int itemSizeSmall: 70
    readonly property int itemSizeMedium: 84
    readonly property int itemSizeLarge: 100
    readonly property int itemSizeExtraLarge: 120
    readonly property int itemSizeHuge: 160
    readonly property int buttonWidthLarge: 350
    function rgba(c, opacity) {
        return Qt.rgba(c.r, c.g, c.b, opacity)
    }
}
