// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import SwiftUI

/// What Home shows above the devices about the group itself: this
/// phone removed, a change of root, and the member's notices.
struct AlertsCard: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        if model.removed {
            RemovedCard()
        }
        RootChangedCard()
        NoticesCard()
    }
}

