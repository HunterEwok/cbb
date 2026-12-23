// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBKit
import CBBModel
import SwiftUI

/// Moving the group's main device to this phone with the recovery key
/// (docs/apps.md, "Changing the main device"): the key from the sheet's QR
/// code, its typed text or a YubiKey that holds it, then the list of who
/// stays, which the core
/// writes and the person only unticks, then Face ID. Each unticked device
/// is removed in the same act; the old main device starts unticked.
struct ChangeRootView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.palette) private var palette
    @State private var recovery: RecoveryInput?
    @State private var typed = RecoveryGrid()
    @State private var preview: ChangePreview?
    @State private var leaveOut: Set<String> = []
    @State private var overWaiting = false
    @State private var loading = false
    @State private var askingCard = false
    @State private var pin = ""
    /// Why the last step failed, from the model's message: the sheet
    /// covers Home, where the message shows otherwise.
    @State private var failure: String?
    /// What to do with the YubiKey while the phone reads it.
    @State private var note: String?

    var body: some View {
        NavigationStack {
            Form {
                if let failure {
                    Section {
                        Text(failure)
                            .foregroundStyle(palette.danger)
                            .fixedSize(horizontal: false, vertical: true)
                            .accessibilityIdentifier("change-root-failure")
                    }
                }
                if let note {
                    Section {
                        Text(note)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                if let preview {
                    list(preview)
                } else {
                    key
                }
            }
            .navigationTitle(Text("Move the group to this phone"))
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button { dismiss() } label: { Text("Cancel") }
                }
            }
            .disabled(loading || model.busy)
            .alert(Text("Use the YubiKey with the recovery key"), isPresented: $askingCard) {
                YubiKeyPinField(pin: $pin)
                Button { useCard() } label: { Text("Use the YubiKey") }.disabled(!YubiKeyPinField.fits(pin))
                Button(role: .cancel) { pin = "" } label: { Text("Cancel") }
            } message: {
                Text("Type the YubiKey's PIN, then hold the YubiKey to the phone or plug it into the USB-C port until it is done.")
            }
        }
        .onDisappear { model.cancelChangeRoot() }
    }

    /// The recovery key: the sheet's QR code, or its text typed.
    @ViewBuilder private var key: some View {
        Section {
            if QRScanner.available {
                QRScanner { text in start(.qr(text)) }
                    .frame(height: 260)
                    .listRowInsets(EdgeInsets())
            }
            // The same grid as on the sheet (MV1).
            RecoveryKeyField($typed)
            Button { start(.text(typed.text)) } label: { Text("Next") }
                .disabled(typed.isEmpty)
            if YubiKeyNfc.available {
                Button { askingCard = true } label: { Text("Use a YubiKey instead") }
            }
        } footer: {
            Text("Scan the code on the group's recovery sheet, or type its text. The key stays on this phone only for this change.")
        }
    }

    /// Who stays, with a tick for each device the person may leave out.
    @ViewBuilder private func list(_ p: ChangePreview) -> some View {
        Section {
            ForEach(p.rows) { row in
                Toggle(isOn: Binding(get: { !leaveOut.contains(row.id) }, set: { stays in toggle(row.id, stays) })) {
                    VStack(alignment: .leading) {
                        Text(verbatim: row.device.name)
                        Self.outcome(row).font(.footnote).foregroundStyle(palette.textDim)
                    }
                }
            }
        } header: {
            Text("Who stays in the group")
        } footer: {
            Text("\(online) of \(model.devices.count) devices are connected now. The others learn of the change when they connect. An unticked device is removed, and joins again only as a new device.")
        }
        if p.waiting {
            Section {
                Toggle(isOn: $overWaiting) { Text("Replace it") }
            } footer: {
                Text("A change of the main device is already on its way, and its records have not all arrived. Connect to your devices first; write over it only if that change will never arrive, for example because the phone that made it is lost.")
            }
        }
        Section {
            Button { change() } label: { Text("Make this phone the main device") }
                .disabled(p.waiting && !overWaiting)
        } footer: {
            Text("This cannot be undone. Face ID confirms it, and the group's devices follow this phone as soon as they connect.")
        }
    }

    private var online: Int { model.devices.filter(\.online).count }

    /// What the change does to a device, in words.
    static func outcome(_ row: ChangePreview.Row) -> Text {
        switch row.outcome {
        case "out": Text("Removed")
        case "admin_kept": Text("Stays, and stays an admin")
        case "admin_lost": Text("Stays, no longer an admin: make it an admin again later")
        case "frozen": Text("Stays, frozen until you unfreeze it")
        default: Text("Stays")
        }
    }

    /// Reads the key: the first preview, with the old main device unticked.
    private func start(_ r: RecoveryInput) {
        guard recovery == nil, !loading else { return }
        (loading, failure) = (true, nil)
        Task {
            let old = model.devices.first(where: \.isRoot).map { [$0.id] } ?? []
            if let p = await model.changePreview(r, leaveOut: old, note: { note = $0 }) {
                (recovery, leaveOut, preview, failure) = (r, Set(old), p, nil)
            } else {
                failure = model.message
            }
            (loading, note) = (false, nil)
        }
    }

    /// Opens the recovery key on a YubiKey, after its PIN and a touch, as
    /// from the sheet.
    private func useCard() {
        let pin = pin
        self.pin = ""
        start(.card(pin: pin))
    }

    /// The person ticked or unticked a device: the core writes the list again.
    private func toggle(_ device: String, _ stays: Bool) {
        guard let recovery else { return }
        if stays { leaveOut.remove(device) } else { leaveOut.insert(device) }
        let out = Array(leaveOut)
        Task {
            if let p = await model.changePreview(recovery, leaveOut: out) { (preview, failure) = (p, nil) } else { failure = model.message }
        }
    }

    private func change() {
        guard let recovery else { return }
        let out = Array(leaveOut)
        Task {
            if await model.changeRoot(recovery, leaveOut: out, overWaiting: overWaiting) { dismiss() } else { failure = model.message }
        }
    }
}

/// Restores the group with its recovery key on this phone in no group
/// (docs/scenario.md, ST9 and MV9): the sheet's QR code or its typed text,
/// then the engine finds a device of the group on the local network and
/// takes the group from it. This phone becomes its main device behind
/// Face ID, and every device stays; a lost one is removed from Home after.
struct RestoreGroupView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.palette) private var palette
    @State private var typed = RecoveryGrid()
    @State private var failure: String?
    @State private var running: Task<Void, Never>?
    /// The QR code that failed last, so that the camera, which still sees
    /// it, does not try it again and again.
    @State private var failedQR: String?

    var body: some View {
        NavigationStack {
            Form {
                if let failure {
                    Section {
                        Text(failure)
                            .foregroundStyle(palette.danger)
                            .fixedSize(horizontal: false, vertical: true)
                            .accessibilityIdentifier("restore-failure")
                    }
                }
                if running != nil {
                    Section {
                        HStack(spacing: Tokens.spacingMedium) {
                            ProgressView()
                            Text("Looking for a device of the group on this network…")
                        }
                    }
                } else {
                    Section {
                        if QRScanner.available {
                            QRScanner { text in
                                if text != failedQR { start(.qr(text)) }
                            }
                            .frame(height: 260)
                            .listRowInsets(EdgeInsets())
                        }
                        // The same grid as on the sheet (MV1).
                        RecoveryKeyField($typed)
                        Button { start(.text(typed.text)) } label: { Text("Restore the group") }
                            .disabled(typed.isEmpty)
                    } footer: {
                        Text("Scan the code on the group's recovery sheet, or type its text. This phone becomes the group's main device, and every device stays. A device of the group must be on, on the same network as this phone.")
                    }
                }
            }
            .navigationTitle(Text("Restore a group"))
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button {
                        running?.cancel()
                        dismiss()
                    } label: { Text("Cancel") }
                }
            }
        }
        .onDisappear { running?.cancel() }
    }

    private func start(_ r: RecoveryInput) {
        guard running == nil else { return }
        failure = nil
        running = Task {
            let done = await model.restoreGroup(r)
            running = nil
            if done {
                dismiss()
            } else if !Task.isCancelled {
                failure = model.message
                if case let .qr(t) = r { failedQR = t }
            }
        }
    }
}
