// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import SwiftUI

/// The steps of a device that joins (docs/scenario.md, AD and JN): on the
/// group's main device they add one, on a phone in no group they join one
/// (AppModel.join). The camera reads the other device's code, "Show QR Code"
/// shows this phone's own, and the field takes what the other one shows; a
/// phone without a camera begins with its own code. Before the person did one
/// of them nobody finds this phone. The screen that goes leaves the joining.
struct JoiningSteps: View {
    let adds: Bool
    /// The device is in the group.
    let done: () -> Void

    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette
    @Environment(\.themeStyle) private var style
    @State private var camera = QRScanner.available
    @State private var typed = ""
    /// The joining, from the first code to the end.
    @State private var run: Task<Void, Never>?
    /// The code the camera read last, taken once, and why it is of no use.
    @State private var seen = ""
    @State private var passed: String?
    /// The paired watch that shows its code, until the person answers, and
    /// while it is added.
    @State private var watch: WatchState.JoinCode?
    @State private var addingWatch = false

    private var step: Joining.Step { run == nil ? .begins : model.joining.step }
    private var why: String? { passed ?? (run == nil ? nil : model.joiningWhy) }
    private var own: Cbb_Api_V1_ProcessOpen.OneOf_Kind { adds ? Joining.add() : Joining.join() }
    private var isTyped: Bool { !typed.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }

    var body: some View {
        VStack(spacing: Tokens.spacingLarge) {
            if let watch {
                let name = watch.name.isEmpty ? String(localized: "the watch", bundle: .app) : watch.name
                if addingWatch {
                    ProgressView { Text("Waiting for \(name)…") }
                } else {
                    asks(name, yes: { addWatch(watch) }, no: { self.watch = nil })
                }
            } else {
                switch step {
                case let .asks(name, kind, key): asks(name, says: DeviceSays(kind: kind, key: key), yes: { model.joiningRun?.answer(true) }, no: stop)
                case .looks: ProgressView { Text("Looking for the device…") }
                case let .adds(name): ProgressView { Text("Waiting for \(name)…") }
                case .waits: ProgressView { Text("Confirm on the main device.") }
                case .begins where run != nil: ProgressView()
                case .begins, .shows, .failed: takes
                case .over, .done: EmptyView()
                }
            }
            if let why {
                Text(verbatim: why).foregroundStyle(palette.danger).multilineTextAlignment(.center)
            }
            if watch == nil, step == .over {
                Button(String(localized: "Try again", bundle: .app)) {
                    if camera { stop() } else { begin(own) }
                }
                .buttonStyle(AccentButtonStyle())
            }
            if step == .shows, !adds, why != nil {
                Button(String(localized: "Show new digits", bundle: .app)) { model.joiningRun?.newDigits() }
                    .buttonStyle(AccentButtonStyle())
            }
        }
        // The code and the digits let whoever sees them join.
        .shielded()
        .onAppear {
            // A message from before the screen opened is not about it.
            model.message = nil
            if !camera, run == nil, model.linkedJoiner == nil, model.linkedMain == nil { begin(own) }
        }
        // A code a link opened (AppModel.open) begins as a scanned one.
        .onChange(of: adds ? model.linkedJoiner : model.linkedMain, initial: true) { _, code in
            guard let code else { return }
            if adds { model.linkedJoiner = nil } else { model.linkedMain = nil }
            scanned(code)
        }
        .onDisappear { stop() }
    }

    /// The camera or this phone's own code, and the field.
    @ViewBuilder private var takes: some View {
        if camera {
            QRScanner { text in scanned(text) }
                .clipShape(RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
                .frame(height: 360)
            Text(adds ? "Scan the code the new device shows: on it, choose Join a group." : "Add the device on the group's main device.")
                .multilineTextAlignment(.center)
                .foregroundStyle(palette.textDim)
        } else if step == .shows {
            code
        }
        if camera || step == .failed {
            Button(String(localized: "Show QR Code", bundle: .app)) {
                camera = false
                begin(own)
            }
            .buttonStyle(GlassButtonStyle())
        }
        if !camera, QRScanner.available {
            Button(String(localized: "Scan QR Code", bundle: .app)) {
                stop()
                camera = true
            }
            .buttonStyle(GlassButtonStyle())
        }
        let label = adds ? String(localized: "The digits or the code of the new device", bundle: .app)
            : String(localized: "The code of the main device", bundle: .app)
        TextField(label, text: $typed, axis: .vertical)
            .font(.system(.body, design: .monospaced))
            .textInputAutocapitalization(.never)
            .autocorrectionDisabled()
            .padding(Tokens.spacingMedium)
            .glassCard()
        Button(adds ? String(localized: "Add", bundle: .app) : String(localized: "Join a group", bundle: .app)) {
            let text = typed
            typed = ""
            taken(text)
        }
        .buttonStyle(AccentButtonStyle())
        .disabled(!isTyped)
    }

    /// This phone's own code; a new one's digits too, unless they are of no
    /// use any more.
    @ViewBuilder private var code: some View {
        if let image = QRImage.make(model.joining.qr) {
            Image(uiImage: image)
                .interpolation(.none)
                .resizable()
                .scaledToFit()
                .frame(maxWidth: 260)
                .padding(Tokens.spacingMedium)
                .background(Color.white, in: RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
                .accessibilityLabel(Text("QR code to join the group"))
        }
        let digits = model.joining.digits
        if !digits.isEmpty, why == nil {
            Text(verbatim: model.joining.digitsShown)
                .font(.system(.largeTitle, design: .monospaced).weight(.bold))
                .accessibilityLabel(Text(verbatim: digits.map(String.init).joined(separator: " ")))
        }
        Text(adds ? "On the new device, choose Join a group, then scan this code there. If it shows digits, type them here."
            : "On the group's main device, choose Add a device, then scan this code or type these digits. Keep this screen open.")
            .multilineTextAlignment(.center)
            .foregroundStyle(palette.textDim)
    }

    private func asks(_ name: String, says: DeviceSays? = nil, yes: @escaping () -> Void, no: @escaping () -> Void) -> some View {
        VStack(spacing: Tokens.spacingMedium) {
            Text("Add \(name)?").font(.title2.weight(.semibold)).multilineTextAlignment(.center)
            if let says { says.foregroundStyle(palette.textDim).multilineTextAlignment(.center) }
            Button(String(localized: "Add", bundle: .app), action: yes).buttonStyle(AccentButtonStyle())
            Button(String(localized: "Cancel", bundle: .app), role: .cancel, action: no).buttonStyle(GlassButtonStyle())
        }
    }

    /// Goes on with `kind`, in the joining there is or a new one.
    private func begin(_ kind: Cbb_Api_V1_ProcessOpen.OneOf_Kind) {
        passed = nil
        if run != nil, let joining = model.joiningRun {
            joining.go(kind)
        } else {
            run = Task { if await model.join(kind) { done() } }
        }
    }

    /// Leaves the joining; the camera reads anew.
    private func stop() {
        run?.cancel()
        run = nil
        (seen, passed, watch) = ("", nil, nil)
    }

    /// A code the camera read, or a link brought: taken once.
    private func scanned(_ text: String) {
        let code = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard watch == nil, code != seen else { return }
        seen = code
        if adds, let w = WatchState.JoinCode(code) {
            passed = nil
            watch = w
            return
        }
        do { begin(try Joining.scanned(code, adds: adds)) } catch { passed = model.passed(error) }
    }

    /// What the person typed or pasted. Six digits are those of the paired
    /// watch, which has no camera.
    private func taken(_ text: String) {
        let digits = text.filter { !$0.isWhitespace }
        if adds, WatchLink.shared.watchApp, digits.count == 6, digits.allSatisfy({ $0.isASCII && $0.isNumber }) {
            if let c = WatchLink.shared.watchCode(digits: digits) {
                (passed, watch) = (nil, c)
            } else {
                passed = String(localized: "The watch does not show these digits. On the watch, open CBB and tap Join a group.", bundle: .app)
            }
        } else {
            begin(adds ? Joining.add(text) : Joining.join(text))
        }
    }

    /// Adds the paired watch, through this phone.
    private func addWatch(_ code: WatchState.JoinCode) {
        addingWatch = true
        Task {
            let added = await model.addWatch(code: code.nonce)
            addingWatch = false
            if added { done() } else { (watch, passed) = (nil, model.message) }
        }
    }
}
