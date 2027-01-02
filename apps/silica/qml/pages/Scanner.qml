// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import QtMultimedia 5.6
import Sailfish.Silica 1.0
import "text.js" as T

// Reads a QR code with the camera: found gets its text, once for each code.
// The camera is on with "on", or after the button; first: it is on as the page
// comes.
Column {
    id: scanner
    property bool able: true
    property bool first: false
    property bool on: first
    // The page that it is on, as the camera works only while the page shows.
    property var page
    property string last

    signal found(string code)

    objectName: "scanner"
    width: parent ? parent.width : 0
    spacing: Theme.paddingMedium

    function read(image) {
        var codes = app.scan(image)
        for (var i = 0; i < codes.length; i++) {
            if (!scanner.able || codes[i] === scanner.last)
                continue
            scanner.last = codes[i]
            scanner.found(codes[i])
            return
        }
    }

    Camera {
        id: camera
        cameraState: scanner.on && scanner.visible && scanner.able && Qt.application.state === Qt.ApplicationActive
                     && (!scanner.page || scanner.page.status === PageStatus.Active) ? Camera.ActiveState : Camera.UnloadedState
        captureMode: Camera.CaptureViewfinder
        focus.focusMode: Camera.FocusContinuous
        // A phone without one, or a person who said no: the pages offer the
        // other ways.
        onError: app.camera = false
    }

    Timer {
        interval: 400
        repeat: true
        running: camera.cameraState === Camera.ActiveState
        onTriggered: viewfinder.grabToImage(function(result) { scanner.read(result.image) })
    }

    WideButton {
        objectName: "scanner.on"
        visible: !scanner.on
        enabled: scanner.able
        text: T.t("scan_qr")
        onClicked: {
            scanner.last = ""
            scanner.on = true
        }
    }
    VideoOutput {
        id: viewfinder
        visible: scanner.on && camera.errorCode === Camera.NoError
        x: Theme.horizontalPageMargin
        width: parent.width - 2 * x
        height: width
        source: camera
        fillMode: VideoOutput.PreserveAspectCrop
        autoOrientation: true
    }
    Para {
        kind: "error"
        visible: scanner.on && camera.errorCode !== Camera.NoError
        text: T.t("camera_not_started", camera.errorString)
    }
}
