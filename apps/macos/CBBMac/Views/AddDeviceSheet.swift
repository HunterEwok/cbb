// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import CoreImage
import CoreImage.CIFilterBuiltins
import SwiftUI

/// Adding a device: on the root or an admin the sheet opens a pairing
/// window (MacModel.openWindow) and shows its six digits, which a new
/// computer types, and its QR code, which a new phone scans (D-119).
/// Closing the sheet closes the window; a device that joins closes the
/// sheet. The device joins as a plain member. A device far away gets an
/// invitation.
struct AddDeviceSheet: View {
    @Environment(\.dismiss) private var dismiss
    @Environment(\.palette) private var palette
    @EnvironmentObject private var model: MacModel
    /// Each "Open again" opens the window anew (AD7, AD8).
    @State private var opened = 0
    /// The window ended without a device: three wrong codes, or its time
    /// ran out.
    @State private var ended = false
    /// The camera reads a joining device's code, on a Mac with one (AD1).
    @State private var scanning = false
    /// The joining device whose code was scanned, which the window takes alone.
    @State private var joiner = ""

    var body: some View {
        VStack(alignment: .leading, spacing: Tokens.spacingLarge) {
            Text("Add a device").font(.title2.weight(.semibold))
            if model.isAdmin {
                if scanning {
                    QRScanner { text in scanned(text) }
                        .frame(height: 260)
                        .clipShape(RoundedRectangle(cornerRadius: 8))
                    Text("Scan the code the new device shows: on it, choose Join a group.")
                        .foregroundStyle(palette.textDim)
                        .fixedSize(horizontal: false, vertical: true)
                } else {
                    window
                }
                // Only on a Mac with a camera: computers show the window by
                // default (Capabilities).
                if QRScanner.available, joiner.isEmpty {
                    Button { scanning.toggle() } label: { Text(scanning ? "Show QR Code" : "Scan QR Code") }
                }
                Button {
                    dismiss()
                    Task { await model.invite() }
                } label: { Text("Device far away? Send an invitation") }
                    .buttonStyle(.link)
                    .font(.callout)
            } else {
                Text("This device is no admin of the group: add the device on the phone or on an admin computer.")
                    .foregroundStyle(palette.textDim)
                    .fixedSize(horizontal: false, vertical: true)
            }
            HStack {
                Spacer()
                Button(role: .cancel) { dismiss() } label: { Text("Cancel") }.keyboardShortcut(.cancelAction)
            }
        }
        .padding(Tokens.spacingLarge)
        .frame(width: 460)
        .background(AppBackground())
        // A device that joined closes the sheet; a window that ended
        // without one offers to open again (AD7, AD8).
        .task(id: opened) {
            guard model.isAdmin else { return }
            ended = false
            if model.pairing {
                model.closeWindow()
                while model.pairing, !Task.isCancelled { try? await Task.sleep(for: .milliseconds(50)) }
            }
            if Task.isCancelled { return }
            if await model.openWindow(joiner: joiner) { dismiss() } else if !Task.isCancelled { ended = true }
        }
        .onDisappear { model.closeWindow() }
    }

    /// A scanned joining device's code: the open window gives way to one
    /// for that device alone; any other code is passed over.
    private func scanned(_ text: String) {
        let code = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard joiner.isEmpty, code.lowercased().hasPrefix("cbb://joiner?") else { return }
        joiner = code
        scanning = false
        opened += 1
    }

    @ViewBuilder private var window: some View {
        if let w = model.window, let digits = w.digits {
            VStack(spacing: Tokens.spacingMedium) {
                if let image = QRCode.image(w.qr) {
                    Image(nsImage: image)
                        .interpolation(.none)
                        .resizable()
                        .frame(width: 240, height: 240)
                        .padding(12)
                        .background(.white, in: RoundedRectangle(cornerRadius: 8))
                        .accessibilityLabel(Text("QR code"))
                }
                Text(verbatim: digits)
                    .font(.system(size: 34, weight: .semibold, design: .monospaced))
                    .textSelection(.enabled)
                    .accessibilityLabel(Text("The six digits: \(digits)"))
                Text("On the new computer, choose Join a group and type these six digits. A new phone scans this code.")
                    .multilineTextAlignment(.center)
                    .fixedSize(horizontal: false, vertical: true)
                TimelineView(.periodic(from: .now, by: 1)) { context in
                    let minutes = max(0, Int((w.ends.timeIntervalSince(context.date) / 60).rounded(.up)))
                    Text("The code is valid for \(minutes) more min.").font(.caption).foregroundStyle(palette.textDim)
                }
                if let refused = w.refused, !refused.isEmpty {
                    Text("A device did not pair: \(refused)").font(.caption).foregroundStyle(palette.textDim)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            .frame(maxWidth: .infinity)
        } else if ended {
            VStack(spacing: Tokens.spacingMedium) {
                Text(verbatim: model.message ?? String(localized: "The pairing window closed."))
                    .foregroundStyle(palette.textDim)
                    .multilineTextAlignment(.center)
                    .fixedSize(horizontal: false, vertical: true)
                Button { opened += 1 } label: { Text("Open again") }
                    .buttonStyle(AccentButtonStyle())
            }
            .frame(maxWidth: .infinity)
        } else {
            HStack(spacing: Tokens.spacingMedium) {
                ProgressView().controlSize(.small)
                Text("Opening the pairing window…").foregroundStyle(palette.textDim)
            }
        }
    }
}

/// QR codes the app draws: a pairing window's, an invitation's.
enum QRCode {
    /// The QR code of text, one pixel a module; the view scales it up
    /// without smoothing.
    static func image(_ text: String) -> NSImage? {
        let filter = CIFilter.qrCodeGenerator()
        filter.message = Data(text.utf8)
        filter.correctionLevel = "M"
        guard let output = filter.outputImage,
              let cg = CIContext().createCGImage(output, from: output.extent) else { return nil }
        return NSImage(cgImage: cg, size: NSSize(width: output.extent.width, height: output.extent.height))
    }
}
