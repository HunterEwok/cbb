// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import AppKit
import CBBAPI
import CBBModel
import SwiftUI

/// The recovery sheet of a group being made here (MacModel.createGroup), or of
/// one that moves here (MoveSheet): its four lines and its QR code, shown only
/// this once, to print or save as a PDF. The group is made, or moves, once the
/// user says the sheet is kept, or leaves without it after a warning.
struct NewGroupSheet: View {
    let sheet: MacModel.NewSheet
    /// The group moves here with the key.
    var moves = false
    /// Why the move did not go on.
    var problem: String?
    /// Writes the key to a YubiKey with this PIN; false when it did not. Nil
    /// where no YubiKey takes it.
    var seal: ((String) async -> Bool)?
    /// Leaves with nothing changed; nil where that is no choice.
    var cancel: (() -> Void)?
    /// Ends the making or the move, with whether the user kept the key.
    let done: (Bool) async -> Void
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @State private var askingDone = false
    @State private var askingUnsaved = false
    @State private var askingPin = false
    @State private var pin = ""
    /// The key is on a YubiKey.
    @State private var onCard = false

    var body: some View {
        VStack(alignment: .leading, spacing: Tokens.spacingLarge) {
            Text("Save the group's recovery key").font(.title2.weight(.semibold))
            Text("Only with it can the group move to another main device if this device is lost. It is shown only now.")
                .foregroundStyle(palette.textDim)
                .fixedSize(horizontal: false, vertical: true)
            if moves, !onCard {
                Text("This is the group's new recovery key. The group moves to this device when you are done here.")
                    .fixedSize(horizontal: false, vertical: true)
            }
            RecoveryPage(sheet: sheet)
                .frame(maxWidth: .infinity)
            Text("Print this sheet or save it as a PDF now. It shows only this once.")
                .font(.callout)
                .fixedSize(horizontal: false, vertical: true)
            // What went wrong when the group could not be made.
            if let problem {
                Text(verbatim: problem)
                    .font(.callout)
                    .foregroundStyle(palette.danger)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("MV.problem")
            } else if let message = model.message {
                Text(verbatim: message)
                    .font(.callout)
                    .fixedSize(horizontal: false, vertical: true)
            }
            HStack {
                Button { print() } label: { Label { Text("Print") } icon: { Image(systemName: "printer") } }
                if seal != nil {
                    Button { askingPin = true } label: { Label { Text("Write to YubiKey") } icon: { Image(systemName: "key") } }
                        .disabled(onCard)
                }
                Spacer()
                if model.busy { ProgressView().controlSize(.small) }
            }
            .disabled(model.busy)
            HStack {
                if let cancel { Button(role: .cancel) { cancel() } label: { Text("Cancel") }.accessibilityIdentifier("MV7") }
                Spacer()
                if onCard {
                    Button { Task { await done(true) } } label: { Text("Done") }.keyboardShortcut(.defaultAction)
                } else {
                    Button { askingUnsaved = true } label: { Text("Leave without saving") }
                    Button { askingDone = true } label: { Text("I kept it") }.keyboardShortcut(.defaultAction)
                }
            }
            .disabled(model.busy)
        }
        .padding(Tokens.spacingLarge)
        .frame(width: 480)
        .background(AppBackground())
        .interactiveDismissDisabled()
        .alert(Text("Write to YubiKey"), isPresented: $askingPin) {
            SecureField(text: $pin) { Text("The YubiKey's PIN") }
            Button {
                let typed = pin
                pin = ""
                Task { if await seal?(typed) == true { onCard = true } }
            } label: { Text("Continue") }
                .disabled(!(6...8).contains(pin.utf8.count))
            Button(role: .cancel) { pin = "" } label: { Text("Cancel") }
        } message: {
            Text("Plug the YubiKey in and type its PIN. Touch it when it blinks.")
        }
        .alert(Text("Did you keep the sheet?"), isPresented: $askingDone) {
            Button { Task { await done(true) } } label: { Text("I kept it") }
            Button(role: .cancel) {} label: { Text("Back") }
        }
        .alert(Text("Leave without saving the recovery key?"), isPresented: $askingUnsaved) {
            Button(role: .destructive) { Task { await done(false) } } label: { Text("Leave without saving") }
            Button(role: .cancel) {} label: { Text("Back") }
        } message: {
            Text("Without it, losing this device means making a new group and joining every device to it again.")
        }
    }

    /// The system's print panel for the page, which can also save it as a
    /// PDF; nothing of it is written anywhere else.
    private func print() {
        let page = NSHostingView(rootView: RecoveryPage(sheet: sheet).padding(48).background(.white).environment(\.colorScheme, .light))
        page.frame = NSRect(x: 0, y: 0, width: 540, height: 720)
        let info = NSPrintInfo.shared.copy() as? NSPrintInfo ?? NSPrintInfo()
        info.horizontalPagination = .fit
        info.verticalPagination = .fit
        NSPrintOperation(view: page, printInfo: info).run()
    }
}

/// The sheet itself: the four lines in a fixed font and the QR code.
private struct RecoveryPage: View {
    let sheet: MacModel.NewSheet

    var body: some View {
        VStack(spacing: Tokens.spacingMedium) {
            if let image = QRCode.image(sheet.qr) {
                Image(nsImage: image)
                    .interpolation(.none)
                    .resizable()
                    .frame(width: 200, height: 200)
                    .padding(12)
                    .background(.white, in: RoundedRectangle(cornerRadius: 8))
                    .accessibilityLabel(Text("QR code"))
            }
            VStack(alignment: .leading, spacing: 4) {
                ForEach(Array(sheet.lines.enumerated()), id: \.offset) { _, line in
                    Text(verbatim: line).font(.system(.body, design: .monospaced))
                }
            }
            .textSelection(.disabled)
        }
    }
}
