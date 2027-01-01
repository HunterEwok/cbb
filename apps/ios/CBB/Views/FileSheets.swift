// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import SwiftUI
import UIKit

/// The system's sheets for files that are open (OpenedFiles). Each says at
/// its end whether the person has the files now; those who closed it have
/// not, and the files go on waiting.

/// Save to Files: the person picks the folder, and the files are copied
/// there.
struct SaveToFiles: UIViewControllerRepresentable {
    let files: [URL]
    let ended: @MainActor (Bool) -> Void

    func makeCoordinator() -> Coordinator { Coordinator(ended) }

    func makeUIViewController(context: Context) -> UIDocumentPickerViewController {
        let picker = UIDocumentPickerViewController(forExporting: files, asCopy: true)
        picker.delegate = context.coordinator
        return picker
    }

    func updateUIViewController(_ picker: UIDocumentPickerViewController, context: Context) {}

    @MainActor
    final class Coordinator: NSObject, UIDocumentPickerDelegate {
        private let ended: @MainActor (Bool) -> Void

        init(_ ended: @escaping @MainActor (Bool) -> Void) { self.ended = ended }

        func documentPicker(_ picker: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) { ended(true) }
        func documentPickerWasCancelled(_ picker: UIDocumentPickerViewController) { ended(false) }
    }
}

/// Share: the files go to another app.
struct ShareFiles: UIViewControllerRepresentable {
    let files: [URL]
    let ended: @MainActor (Result<Bool, Error>) -> Void

    func makeUIViewController(context: Context) -> UIActivityViewController {
        let share = UIActivityViewController(activityItems: files, applicationActivities: nil)
        share.completionWithItemsHandler = { [ended] _, done, _, error in
            MainActor.assumeIsolated { ended(error.map { .failure($0) } ?? .success(done)) }
        }
        return share
    }

    func updateUIViewController(_ share: UIActivityViewController, context: Context) {}
}
