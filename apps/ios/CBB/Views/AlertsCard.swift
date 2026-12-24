// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import SwiftUI

/// What Home shows above the devices about the group itself: that it is closed, a
/// change of root, and the member's notices.
struct AlertsCard: View {
    var body: some View {
        ClosedCard()
        RootChangedCard()
        NoticesCard()
    }
}

