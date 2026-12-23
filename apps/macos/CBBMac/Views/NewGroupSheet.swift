// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import AppKit
import CBBAPI
import CBBModel
import SwiftUI

/// The recovery sheet of a group made here (MacModel.createGroup): its four
/// lines and its QR code, shown only this once, to print or save as a PDF.
/// The group runs once the user says the sheet is kept (MacModel.sheetKept).
struct NewGroupSheet: View {
    let sheet: MacModel.NewSheet
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @State private var askingDone = false

    var body: some View {
        VStack(alignment: .leading, spacing: Tokens.spacingLarge) {
            Text("Save the group's recovery key").font(.title2.weight(.semibold))
            Text("Only with it can the group move to another main device if this device is lost. It is shown only now.")
                .foregroundStyle(palette.textDim)
                .fixedSize(horizontal: false, vertical: true)
            RecoveryPage(sheet: sheet)
                .frame(maxWidth: .infinity)
            Text("Print this sheet or save it as a PDF now. It shows only this once.")
                .font(.callout)
                .fixedSize(horizontal: false, vertical: true)
            HStack {
                Button { print() } label: { Label { Text("Print") } icon: { Image(systemName: "printer") } }
                Spacer()
                Button { askingDone = true } label: { Text("I kept it") }.keyboardShortcut(.defaultAction)
            }
        }
        .padding(Tokens.spacingLarge)
        .frame(width: 480)
        .background(AppBackground())
        .interactiveDismissDisabled()
        .alert(Text("Did you keep the sheet?"), isPresented: $askingDone) {
            Button { Task { await model.sheetKept() } } label: { Text("I kept it") }
            Button(role: .cancel) {} label: { Text("Back") }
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
