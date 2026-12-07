// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import SwiftUI

/// "Add a device" on 0.6 (docs/apps.md, "Screens"; D-154): the camera reads
/// the code a joining device shows, the person confirms its name, and a
/// window opens for that device alone, which it finds and dials. Show QR
/// Code opens the home window instead, its QR code and six digits on screen, for
/// a device that shows no code (a computer pairing by digits, an old
/// version); a phone without a camera starts there. A phone without a group
/// makes one first and shows its recovery sheet. Leaving the sheet closes
/// the window.
struct WindowView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.palette) private var palette
    @Environment(\.themeStyle) private var style
    /// The window shows its QR code and digits (Show QR Code, or no camera).
    @State private var digits = !QRScanner.available
    /// A scanned joining device's code and name, until the person answers.
    @State private var asked: Scanned?
    /// The device whose window is open, while it dials.
    @State private var adding: Scanned?
    /// Each "Open again" opens the window anew (AD7, AD8).
    @State private var opened = 0
    /// The window ended without a device: three wrong codes, or its time
    /// ran out.
    @State private var ended = false
    /// The last code scanned that is no joining device's (AD11), said once.
    @State private var foreign: String?
    /// The six digits a watch shows, which stand for scanning its code.
    @State private var watchDigits = ""

    private struct Scanned: Identifiable, Equatable {
        let code: String
        let name: String
        /// The nonce of a watch's code: the watch joins through this
        /// iPhone, its own, not through a window.
        var watch: String?
        var id: String { code }
    }

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(spacing: Tokens.spacingLarge) {
                    if let adding {
                        ProgressView { Text("Waiting for \(adding.name)…") }
                            .task(id: adding) {
                                let added = if let nonce = adding.watch {
                                    await model.addWatch(code: nonce)
                                } else {
                                    await model.addByWindow(joiner: adding.code)
                                }
                                if added { dismiss() } else { self.adding = nil }
                            }
                    } else if digits {
                        window
                    } else {
                        QRScanner { text in scanned(text) }
                            .clipShape(RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
                            .frame(height: 360)
                        Text("Scan the code the new device shows: on it, choose Join a group.")
                            .multilineTextAlignment(.center)
                            .foregroundStyle(palette.textDim)
                        Button(String(localized: "Show QR Code", bundle: .app)) { digits = true }
                            .buttonStyle(GlassButtonStyle())
                        // A watch has no camera: its six digits typed here
                        // stand for its code (JN).
                        if WatchLink.shared.watchApp {
                            TextField(text: $watchDigits, prompt: Text(verbatim: "123 456")) { Text("The watch's six digits") }
                                .keyboardType(.numberPad)
                                .font(.system(.title3, design: .monospaced))
                                .multilineTextAlignment(.center)
                                .accessibilityLabel(Text("The watch's six digits"))
                                .onChange(of: watchDigits) { _, typed in typedWatch(typed) }
                        }
                    }
                    if let message = model.message {
                        Text(message).foregroundStyle(palette.danger).multilineTextAlignment(.center)
                    }
                }
                .padding(Tokens.spacingLarge)
            }
            .sheetBackground()
            .navigationTitle(Text("Add a device"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            }
            .alert(Text(verbatim: asked.map { String(localized: "Add \($0.name)?", bundle: .app) } ?? ""),
                   isPresented: Binding(get: { asked != nil }, set: { if !$0 { asked = nil } }), presenting: asked) { a in
                Button(String(localized: "Add", bundle: .app)) { adding = a }
                Button(String(localized: "Cancel", bundle: .app), role: .cancel) {}
            } message: { _ in
                Text("Add it only if its screen shows this code now.")
            }
            // The code and the digits let whoever sees them join.
            .shielded()
            // The window opens from the screen itself, so that nothing on it,
            // such as an earlier message, keeps it from opening.
            .task(id: [digits ? 1 : 0, opened]) {
                guard digits, adding == nil else { return }
                ended = false
                if await model.addByWindow() { dismiss() } else if !Task.isCancelled { ended = true }
            }
            // A joining device's code a link opened asks as a scanned one;
            // a message from before the screen opened is not about it.
            .onAppear {
                model.message = nil
                if let j = model.linkedJoiner {
                    model.linkedJoiner = nil
                    scanned(j)
                }
            }
            .fullScreenCover(item: Binding(get: { model.newSheet.map(ShownSheet.init) }, set: { if $0 == nil { model.sheetKept() } })) { s in
                RecoverySheetView(sheet: s.sheet, group: model.group.groupTag, made: Date()) { model.sheetKept() }
            }
        }
    }

    /// A scanned code: a joining device's or a watch's asks first; any
    /// other says once why it does not fit.
    private func scanned(_ text: String) {
        guard asked == nil, adding == nil else { return }
        let code = text.trimmingCharacters(in: .whitespacesAndNewlines)
        if foreign != nil, AppModel.joinerName(text) != nil || WatchState.JoinCode(code) != nil {
            foreign = nil
            model.message = nil
        }
        if let name = AppModel.joinerName(text) {
            asked = Scanned(code: code, name: name.isEmpty ? String(localized: "the device", bundle: .app) : name)
        } else if let w = WatchState.JoinCode(code) {
            asked = Scanned(code: code, name: w.name.isEmpty ? String(localized: "the watch", bundle: .app) : w.name, watch: w.nonce)
        } else if foreign != code {
            // Not a device that joins (AD11): said once, the camera stays.
            foreign = code
            model.message = String(localized: "This is not the code of a device that joins. On the new device, choose Join a group.", bundle: .app)
        }
    }

    /// Six digits typed for the paired watch: they ask as its scanned code
    /// would, or say that no watch shows them.
    private func typedWatch(_ typed: String) {
        let d = typed.filter(\.isNumber)
        guard d.count == 6, asked == nil, adding == nil else { return }
        if let c = WatchLink.shared.watchCode(digits: d) {
            watchDigits = ""
            model.message = nil
            asked = Scanned(code: c.text, name: c.name.isEmpty ? String(localized: "the watch", bundle: .app) : c.name, watch: c.nonce)
        } else {
            model.message = String(localized: "The watch does not show these digits. On the watch, open CBB and tap Join a group.", bundle: .app)
        }
    }

    /// The home window: its QR code and six digits.
    @ViewBuilder private var window: some View {
        if let qr = model.windowQr, let image = QRImage.make(qr) {
            Image(uiImage: image)
                .interpolation(.none)
                .resizable()
                .scaledToFit()
                .frame(maxWidth: 260)
                .padding(Tokens.spacingMedium)
                .background(Color.white, in: RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
                .accessibilityLabel(Text("QR code to join the group"))
            if let digits = model.windowDigits, digits.count == 6 {
                Text(verbatim: "\(digits.prefix(3)) \(digits.suffix(3))")
                    .font(.system(.largeTitle, design: .monospaced).weight(.bold))
                    .accessibilityLabel(Text(verbatim: digits.map(String.init).joined(separator: " ")))
            }
            Text("On the new phone, open CBB, tap Join a group and scan this code. A device without a camera, such as a computer, asks for these six digits. Keep this screen open.")
                .multilineTextAlignment(.center)
                .foregroundStyle(palette.textDim)
            ProgressView { Text("Waiting for the new device…") }
        } else if ended {
            Button { opened += 1 } label: { Text("Open again") }
                .buttonStyle(AccentButtonStyle())
                .accessibilityIdentifier("window-open-again")
        } else if model.message == nil {
            ProgressView { Text("Connecting to the device…") }
        }
    }

    private struct ShownSheet: Identifiable {
        let sheet: RecoverySheet
        var id: String { sheet.qr }
    }
}

/// Joining a group of 0.6 (D-154): the screen opens on the camera, which
/// reads the QR code of a pairing window (a computer's), or the person types
/// the six digits under it (or pastes the code's text), and this phone dials
/// that window and proves the digits. "Show QR Code" shows this phone's own
/// code instead, which a phone of the group scans on its Add a device
/// screen; that phone opens a window for this one, which this phone finds
/// and dials. Without a camera the own code shows at once.
struct JoinByWindowView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette
    @Environment(\.themeStyle) private var style
    @State private var typed = ""
    @State private var scanning = false
    @State private var own: Task<Void, Never>?
    @State private var joining: Task<Void, Never>?

    var body: some View {
        ScrollView {
            VStack(spacing: Tokens.spacingLarge) {
                Text("Join a group")
                    .font(.system(.title, design: .monospaced).weight(.bold))
                    .foregroundStyle(palette.accent)
                if joining != nil {
                    ProgressView { Text("Connecting to the device…") }
                } else if scanning {
                    QRScanner { text in join(text) }
                        .clipShape(RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
                        .frame(height: 360)
                    Button(String(localized: "Show QR Code", bundle: .app)) {
                        scanning = false
                        showOwnCode()
                    }
                    .buttonStyle(GlassButtonStyle())
                } else {
                    ownCode
                    if QRScanner.available {
                        Button(String(localized: "Scan QR Code", bundle: .app)) {
                            own?.cancel()
                            scanning = true
                        }
                        .buttonStyle(GlassButtonStyle())
                    }
                }
                if joining == nil {
                    // The digits, for when scanning fails or there is no camera.
                    TextField(String(localized: "Six digits or the code's text", bundle: .app), text: $typed, axis: .vertical)
                        .font(.system(.body, design: .monospaced))
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .padding(Tokens.spacingMedium)
                        .glassCard()
                    Button(String(localized: "Join a group", bundle: .app)) { join(typed) }
                        .buttonStyle(AccentButtonStyle())
                        .disabled(typed.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                }
                if let message = model.message {
                    Text(message).foregroundStyle(palette.danger).multilineTextAlignment(.center)
                }
                Button("Cancel") {
                    own?.cancel()
                    joining?.cancel()
                    model.cancelJoin()
                }
                .buttonStyle(GlassButtonStyle())
            }
            .frame(maxWidth: Tokens.readableWidth)
            .padding(Tokens.spacingLarge)
            .frame(maxWidth: .infinity)
        }
        // What the person types or pastes is the window's code, and this
        // phone's own code lets the phone that scans it open its window.
        .shielded()
        .onAppear {
            // A window's link a link opened dials at once (AppModel.open).
            if let w = model.linkedWindow {
                model.linkedWindow = nil
                join(w)
            } else if QRScanner.available {
                // With a camera the screen opens on it (JN6); the own code
                // shows only by "Show QR Code" (JN4).
                scanning = true
            } else {
                showOwnCode()
            }
        }
        .onDisappear {
            own?.cancel()
            joining?.cancel()
        }
    }

    /// This phone's own code, for a phone of the group to scan.
    @ViewBuilder private var ownCode: some View {
        if let code = model.ownCode, let image = QRImage.make(code) {
            Image(uiImage: image)
                .interpolation(.none)
                .resizable()
                .scaledToFit()
                .frame(maxWidth: 240)
                .padding(Tokens.spacingMedium)
                .background(Color.white, in: RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
                .accessibilityLabel(Text("This phone's code"))
            Text("On a phone of the group, tap Add a device and scan this code. Keep both phones on the same network.")
                .multilineTextAlignment(.center)
                .foregroundStyle(palette.textDim)
        } else if own != nil {
            ProgressView()
        }
    }

    /// Shows this phone's own code until a window for it is found, the
    /// screen goes, or a join by a window's code starts.
    private func showOwnCode() {
        guard own == nil, joining == nil else { return }
        own = Task {
            _ = await model.joinByOwnCode()
            own = nil
        }
    }

    /// Dials the window of the scanned code or the typed digits, one at a
    /// time, after giving up this phone's own code.
    private func join(_ text: String) {
        guard joining == nil else { return }
        own?.cancel()
        joining = Task {
            if let o = own { await o.value }
            if !(await model.joinByWindow(text)) {
                joining = nil
                if !scanning { showOwnCode() }
            } else {
                joining = nil
            }
        }
    }
}
