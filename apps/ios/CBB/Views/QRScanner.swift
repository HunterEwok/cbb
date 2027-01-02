// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI
import VisionKit

/// VisionKit's live QR code scanner. When the person says no to the first
/// question, a struck-out camera takes the place of the picture.
struct QRScanner: View {
    @Environment(\.usesCamera) private var uses
    @State private var refused = false

    let found: (String) -> Void

    @MainActor static var available: Bool { DataScannerViewController.isSupported && DataScannerViewController.isAvailable }

    var body: some View {
        if refused || !uses { NoCamera() } else { CameraPicture(found: found) { refused = true } }
    }
}

/// The camera's picture, and the codes in it.
private struct CameraPicture: UIViewControllerRepresentable {
    let found: (String) -> Void
    /// The app may not use the camera.
    let refused: () -> Void

    func makeUIViewController(context: Context) -> DataScannerViewController {
        let vc = DataScannerViewController(recognizedDataTypes: [.barcode(symbologies: [.qr])],
                                           qualityLevel: .balanced, isHighlightingEnabled: true)
        vc.delegate = context.coordinator
        try? vc.startScanning()
        return vc
    }

    func updateUIViewController(_ vc: DataScannerViewController, context: Context) {}

    static func dismantleUIViewController(_ vc: DataScannerViewController, coordinator: Coordinator) {
        vc.stopScanning()
    }

    func makeCoordinator() -> Coordinator { Coordinator(found: found, refused: refused) }

    final class Coordinator: NSObject, DataScannerViewControllerDelegate {
        let found: (String) -> Void
        let refused: () -> Void
        init(found: @escaping (String) -> Void, refused: @escaping () -> Void) {
            self.found = found
            self.refused = refused
        }

        func dataScanner(_ scanner: DataScannerViewController,
                         becameUnavailableWithError error: DataScannerViewController.ScanningUnavailable) {
            refused()
        }

        func dataScanner(_ scanner: DataScannerViewController, didAdd items: [RecognizedItem], allItems: [RecognizedItem]) {
            for case let .barcode(code) in items {
                if let text = code.payloadStringValue { found(text) }
            }
        }
    }
}
