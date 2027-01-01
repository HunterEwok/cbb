// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import SwiftUI

/// Whether the devices that admins bring come in without the question on the
/// group's main device, which alone sets it.
enum AdminsAlone: Equatable {
    case asks, alone
    /// The owner key is in this device's chip, which opens it for nobody else.
    case never

    init(_ group: Cbb_Api_V1_GroupSnapshotResult) {
        self = group.ownerKey == "chip" ? .never : group.adminsAlone ? .alone : .asks
    }
}

/// Its switch in Settings. The iPhone app and the Mac app share this file.
struct AdminsAloneSection: View {
    let now: AdminsAlone
    let set: (Bool) -> Void

    var body: some View {
        Section {
            Toggle(isOn: Binding(get: { now == .alone }, set: { set($0) })) { Text("Add without asking") }
                .disabled(now == .never)
                .accessibilityIdentifier("admins-alone")
        } header: {
            Text("Admins")
        } footer: {
            if now == .never {
                Text("Not available: the group's key is in the security chip of this device.")
            } else {
                Text("CBB asks you once about each admin. After that, the admin's device can open the group's key and adds devices by itself.")
            }
        }
    }
}
