// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.15

QtObject {
    enum State { UnloadedState, LoadedState, ActiveState }
    enum Mode { CaptureViewfinder, CaptureStillImage, CaptureVideo }
    enum Error { NoError, CameraError }
    enum Focus { FocusManual, FocusAuto, FocusContinuous }
    property int cameraState: Camera.ActiveState
    property int captureMode
    property int errorCode: Camera.NoError
    property string errorString
    property CameraFocus focus: CameraFocus {}
    signal error(int errorCode, string errorString)
    function fails(why) {
        errorString = why
        errorCode = Camera.CameraError
        error(errorCode, why)
    }
}
