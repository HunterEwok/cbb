// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import SwiftUI

/// Joining a group from the app (D-154): this Mac's own code, which a phone
/// of the group scans on its Add a device screen (MacModel.showOwnCode), and
/// beside it the six digits of a pairing window open on a device of the
/// group, or that window's link (MacModel.joinGroup). Either way this Mac
/// dials the window (D-119).
struct JoinSheet: View {
    @Environment(\.dismiss) private var dismiss
    @Environment(\.palette) private var palette
    @EnvironmentObject private var model: MacModel
    @State private var digits = ""
    /// The own code ended without a join: out of time, or the system's
    /// prompt closed; the digits are left.
    @State private var ownGone = false
    /// The camera reads a pairing window's code, on a Mac with one (JN).
    @State private var scanning = false

    var body: some View {
        VStack(alignment: .leading, spacing: Tokens.spacingLarge) {
            Text("Join a group").font(.title2.weight(.semibold))
            if scanning {
                QRScanner { text in
                    let link = text.trimmingCharacters(in: .whitespacesAndNewlines)
                    guard link.lowercased().hasPrefix("cbb://pair?") else { return }
                    scanning = false
                    dismiss()
                    Task { await model.joinGroup(link) }
                }
                .frame(height: 220)
                .clipShape(RoundedRectangle(cornerRadius: 8))
            } else {
                ownCode
            }
            // Only on a Mac with a camera: computers show their own code by
            // default (Capabilities).
            if QRScanner.available {
                Button { scanning.toggle() } label: { Text(scanning ? "Show QR Code" : "Scan QR Code") }
            }
            Text("Joining through a computer? Open a pairing window there and type its six digits or paste its link here.")
                .foregroundStyle(palette.textDim)
                .fixedSize(horizontal: false, vertical: true)
            TextField(text: $digits, prompt: Text(verbatim: "123 456")) { Text("Six digits or the window's link") }
                .font(.system(.title2, design: .monospaced))
                .multilineTextAlignment(.center)
                .textFieldStyle(.roundedBorder)
                .accessibilityLabel(Text("Six digits or the window's link"))
            HStack {
                Spacer()
                Button(role: .cancel) { dismiss() } label: { Text("Cancel") }.keyboardShortcut(.cancelAction)
                Button {
                    let text = digits
                    dismiss()
                    Task { await model.joinGroup(text) }
                } label: { Text("Join") }
                    .keyboardShortcut(.defaultAction)
                    .disabled(!Self.joinable(digits) || model.busy)
            }
        }
        .padding(Tokens.spacingLarge)
        .frame(width: 420)
        .background(AppBackground())
        .task {
            await model.showOwnCode()
            if model.inGroup { dismiss() } else { ownGone = true }
        }
        .onDisappear { Task { await model.stopOwnCode() } }
    }

    /// Six digits, or a pairing window's link.
    static func joinable(_ text: String) -> Bool {
        MacModel.shownCode(text) != nil
            || text.trimmingCharacters(in: .whitespacesAndNewlines).lowercased().hasPrefix("cbb://pair?")
    }

    @ViewBuilder private var ownCode: some View {
        if let code = model.ownCode, let image = QRCode.image(code) {
            VStack(spacing: Tokens.spacingMedium) {
                Image(nsImage: image)
                    .interpolation(.none)
                    .resizable()
                    .frame(width: 200, height: 200)
                    .padding(12)
                    .background(.white, in: RoundedRectangle(cornerRadius: 8))
                    .accessibilityLabel(Text("This computer's code"))
                Text("On a phone of the group, tap Add a device and scan this code.")
                    .multilineTextAlignment(.center)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .frame(maxWidth: .infinity)
        } else if !ownGone {
            HStack(spacing: Tokens.spacingMedium) {
                ProgressView().controlSize(.small)
                Text("This computer's code").foregroundStyle(palette.textDim)
            }
        }
    }
}
