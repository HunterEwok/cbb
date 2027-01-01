// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// What Home shows above the devices about the group itself: that it is closed,
/// and the notices.
struct AlertsCard: View {
    /// Opens the card of a device, by its ID in hex.
    let open: (String) -> Void

    var body: some View {
        ClosedCard()
        GroupNotices(open: open)
    }
}
