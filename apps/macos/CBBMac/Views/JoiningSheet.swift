// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import CoreImage
import CoreImage.CIFilterBuiltins
import SwiftUI

/// The sheet of a device that joins (docs/scenario.md, AD and JN): on the
/// group's main device it adds one, on a Mac in no group it joins one
/// (MacModel.join). It shows this Mac's code, and takes the other device's,
/// typed or scanned. Closing it leaves the joining; a device that joined
/// closes it.
struct JoiningSheet: View {
    let adds: Bool

    @Environment(\.dismiss) private var dismiss
    @Environment(\.palette) private var palette
    @EnvironmentObject private var model: MacModel
    @State private var typed = ""
    /// The camera reads the other device's code, on a Mac with one.
    @State private var scanning = false
    /// Why the code before the camera is of no use.
    @State private var passed: String?

    private var step: Joining.Step { model.joining.step }
    /// This Mac's own code shows, or the person gives another one of the
    /// other device.
    private var takes: Bool { step == .shows || step == .failed }
    private var isTyped: Bool { !typed.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }

    var body: some View {
        VStack(alignment: .leading, spacing: Tokens.spacingLarge) {
            Text(adds ? "Add a device" : "Join a group").font(.title2.weight(.semibold))
            if adds, !model.isRoot {
                Text("Add the device on the group's main device.")
                    .foregroundStyle(palette.textDim)
                    .fixedSize(horizontal: false, vertical: true)
            } else {
                steps
            }
            if adds, model.isRoot, takes {
                Button {
                    dismiss()
                    Task { await model.invite() }
                } label: { Text("Device far away? Send an invitation") }
                    .buttonStyle(.link)
                    .font(.callout)
            }
            buttons
        }
        .padding(Tokens.spacingLarge)
        .frame(width: 460)
        .background(AppBackground())
        .task {
            guard !adds || model.isRoot else { return }
            let code = model.joiningCode
            model.joiningCode = ""
            if await model.join(adds ? Joining.add() : Joining.join(code)) { dismiss() }
        }
    }

    @ViewBuilder private var steps: some View {
        switch step {
        case .begins: waits(Text(verbatim: ""))
        case .looks: waits(Text("Looking for the device…"))
        case let .adds(name): waits(Text("Waiting for \(name)…"))
        case .waits: waits(Text("Confirm on the main device."))
        case let .asks(name, kind, key):
            Text("Add \(name)?").font(.title3).fixedSize(horizontal: false, vertical: true)
            DeviceSays(kind: kind, key: key).foregroundStyle(palette.textDim).fixedSize(horizontal: false, vertical: true)
        case .shows where scanning: camera
        case .shows: code
        case .failed, .over, .done: EmptyView()
        }
        if let why = scanning && takes ? passed : model.joiningWhy {
            Text(verbatim: why).foregroundStyle(palette.danger)
                .textSelection(.enabled)
                .fixedSize(horizontal: false, vertical: true)
        }
        if adds, strange { network }
        if step == .shows, !adds, model.joiningWhy != nil, !scanning {
            Button { model.joiningRun?.newDigits() } label: { Text("Show new digits") }
        }
        if step == .failed {
            Button { model.joiningRun?.go(own) } label: { Text("Show QR Code") }
        }
        if takes {
            // Only on a Mac with a camera: a computer shows its own code first.
            if step == .shows, QRScanner.available {
                Button {
                    passed = nil
                    scanning.toggle()
                } label: { Text(scanning ? "Show QR Code" : "Scan QR Code") }
            }
            if adds {
                field(Text("The digits or the code of the new device"))
            } else {
                DisclosureGroup {
                    field(Text("The code of the main device"))
                } label: { Text("The code of the main device").foregroundStyle(palette.textDim) }
            }
        }
    }

    /// New devices on a network of this Mac do not find it.
    private var strange: Bool {
        step == .shows && !model.joining.strange.isEmpty
            || (model.joining.why as? ApiFailure)?.code == "join/strange_network"
    }

    /// The person may trust the network; a new code has its address too.
    private var network: some View {
        VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
            // As a failure, it says so already.
            if step == .shows {
                Text("This computer is on a network that is none of the group's. New devices there cannot find it.")
            }
            Text("If you trust this network, mark it as trusted.").foregroundStyle(palette.textDim)
            Button {
                Task {
                    if await model.homeNetwork() { model.joiningRun?.go(own) }
                }
            } label: { Text("Trust this network") }
        }
        .font(.callout)
        .fixedSize(horizontal: false, vertical: true)
    }

    private var buttons: some View {
        HStack {
            Spacer()
            Button(role: .cancel) { dismiss() } label: { Text("Cancel") }.keyboardShortcut(.cancelAction)
            if case .asks = step {
                Button { model.joiningRun?.answer(true) } label: { Text("Add") }.keyboardShortcut(.defaultAction)
            } else if step == .over {
                Button { model.joiningRun?.go(own) } label: { Text("Try again") }.keyboardShortcut(.defaultAction)
            } else if takes, adds || isTyped {
                Button {
                    model.joiningRun?.go(adds ? Joining.add(typed) : Joining.join(typed))
                    typed = ""
                } label: { Text(adds ? "Add" : "Join") }
                    .keyboardShortcut(.defaultAction)
                    .disabled(!isTyped)
            }
        }
    }

    /// What shows this Mac's own code.
    private var own: Cbb_Api_V1_ProcessOpen.OneOf_Kind { adds ? Joining.add() : Joining.join() }

    private func waits(_ text: Text) -> some View {
        HStack(spacing: Tokens.spacingMedium) {
            ProgressView().controlSize(.small)
            text.foregroundStyle(palette.textDim)
        }
    }

    private func field(_ label: Text) -> some View {
        TextField(text: $typed, prompt: label) { label }
            .font(.system(.body, design: .monospaced))
            .textFieldStyle(.roundedBorder)
            .autocorrectionDisabled()
            .accessibilityLabel(label)
    }

    private var camera: some View {
        QRScanner { text in
            do {
                model.joiningRun?.go(try Joining.scanned(text, adds: adds))
                scanning = false
            } catch {
                // Once for each code, not for each look at it.
                let says = MacModel.summary(error).0
                if passed?.hasPrefix(says) != true { passed = MacModel.describe(error) }
            }
        }
        .frame(height: 260)
        .clipShape(RoundedRectangle(cornerRadius: 8))
    }

    private var code: some View {
        VStack(spacing: Tokens.spacingMedium) {
            if let image = QRCode.image(model.joining.qr) {
                Image(nsImage: image)
                    .interpolation(.none)
                    .resizable()
                    .frame(width: 220, height: 220)
                    .padding(12)
                    .background(.white, in: RoundedRectangle(cornerRadius: 8))
                    .accessibilityLabel(Text("QR code"))
            }
            // Digits that are of no use any more do not show.
            if !model.joining.digits.isEmpty, model.joiningWhy == nil {
                Text(verbatim: model.joining.digitsShown)
                    .font(.system(size: 34, weight: .semibold, design: .monospaced))
                    .textSelection(.enabled)
            }
            Text(adds ? "On the new device, choose Join a group, then scan this code there. If it shows digits, type them here."
                : "On the group's main device, choose Add a device, then scan this code or type these digits. Keep this screen open.")
                .multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
            if let ends = model.joining.ends {
                TimelineView(.periodic(from: .now, by: 1)) { context in
                    let minutes = max(0, Int((ends.timeIntervalSince(context.date) / 60).rounded(.up)))
                    Text("The code is valid for \(minutes) more min.").font(.caption).foregroundStyle(palette.textDim)
                }
            }
        }
        .frame(maxWidth: .infinity)
    }
}

/// QR codes the app draws: of a device that joins, of an invitation.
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
