// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import SwiftUI
import VisionKit

/// "Add a device" (docs/scenario.md, AD): a sheet on the group's main
/// device. A phone without a group makes one first and shows its recovery
/// sheet. Leaving the sheet leaves the joining.
struct AddDeviceView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            ScrollView {
                JoiningSteps(adds: true) { dismiss() }
                    .padding(Tokens.spacingLarge)
            }
            .sheetBackground()
            .navigationTitle(Text("Add a device"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            }
            .fullScreenCover(item: Binding(get: { model.newSheet.map(ShownSheet.init) }, set: { _ in })) { s in
                RecoverySheetView(sheet: s.sheet, made: Date(), seal: { await model.sealOnCard(pin: $0) }, done: { await model.sheetKept($0) })
            }
        }
    }

    private struct ShownSheet: Identifiable {
        let sheet: RecoverySheet
        var id: String { sheet.qr }
    }
}

/// VisionKit's live QR code scanner.
struct QRScanner: UIViewControllerRepresentable {
    let found: (String) -> Void

    @MainActor static var available: Bool { DataScannerViewController.isSupported && DataScannerViewController.isAvailable }

    func makeUIViewController(context: Context) -> DataScannerViewController {
        let vc = DataScannerViewController(recognizedDataTypes: [.barcode(symbologies: [.qr])],
                                           qualityLevel: .balanced, isHighlightingEnabled: true)
        vc.delegate = context.coordinator
        try? vc.startScanning()
        return vc
    }

    func updateUIViewController(_ vc: DataScannerViewController, context: Context) {}

    func makeCoordinator() -> Coordinator { Coordinator(found: found) }

    final class Coordinator: NSObject, DataScannerViewControllerDelegate {
        let found: (String) -> Void
        init(found: @escaping (String) -> Void) { self.found = found }

        func dataScanner(_ scanner: DataScannerViewController, didAdd items: [RecognizedItem], allItems: [RecognizedItem]) {
            for case let .barcode(code) in items {
                if let text = code.payloadStringValue { found(text) }
            }
        }
    }
}
