// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import SwiftUI

/// What a new device says about itself, under the question whether to add it:
/// its kind and where its key is. The app on the watch and the Mac show the
/// same line. It is the device's own word, so the line says so.
struct DeviceSays: View {
    let kind: Cbb_Api_V1_DeviceKind
    let key: Cbb_Api_V1_KeyLevel

    var body: some View {
        Text("The device says: \(Self.kind(kind)) · \(Self.key(key))")
    }

    static func kind(_ k: Cbb_Api_V1_DeviceKind) -> Text {
        switch k {
        case .computer: Text("Computer")
        case .phone: Text("Phone")
        case .watch: Text("Watch")
        case .small: Text("Board")
        default: Text("Kind unknown")
        }
    }

    static func key(_ k: Cbb_Api_V1_KeyLevel) -> Text {
        switch k {
        case .keyFiles: Text("Keys in a file")
        case .keyHardware: Text("Keys in hardware")
        default: Text("Key location unknown")
        }
    }
}
