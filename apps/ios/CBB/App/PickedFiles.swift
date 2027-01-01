// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBKit
import CoreTransferable
import Foundation
import PhotosUI
import SwiftUI

/// The files the person picks in Photos or in Files to send to a device.
/// Use PhotosPicker with preferredItemEncoding .current: a photo goes as it
/// was taken.
enum PickedFiles {
    /// Copies the photos and videos picked in Photos into draft.
    static func add(_ items: [PhotosPickerItem], to draft: Outbox.Draft) async throws {
        for item in items {
            guard let file = try await item.loadTransferable(type: PhotoFile.self) else {
                throw FileTree.Failure.unread(item.itemIdentifier ?? "a photo", why: "Photos gave no file")
            }
            defer { file.opened.close() }
            try draft.add(file.url)
        }
    }

    /// Copies what was picked in Files into draft: files and folders, of
    /// other apps and of the iCloud Drive too.
    static func add(_ urls: [URL], to draft: Outbox.Draft) async throws {
        for url in urls {
            let scoped = url.startAccessingSecurityScopedResource()
            defer { if scoped { url.stopAccessingSecurityScopedResource() } }
            // The coordinator waits until a file that is only in the cloud
            // is here, and until the app that writes it is done.
            var refused: NSError?
            var read: Result<Void, Error>?
            NSFileCoordinator().coordinate(readingItemAt: url, options: [], error: &refused) { at in
                read = Result { try draft.add(at, named: url.lastPathComponent) }
            }
            if let refused { throw refused }
            try read?.get()
        }
    }

    /// A photo or a video as a file. Photos takes its own file back once it
    /// was received, so it is kept aside for a moment.
    private struct PhotoFile: Transferable {
        let opened: OpenedFiles
        let url: URL

        init(_ given: URL) throws {
            opened = try OpenedFiles()
            try FileManager.default.createDirectory(at: opened.into, withIntermediateDirectories: false)
            url = opened.into.appendingPathComponent(given.lastPathComponent)
            try FileManager.default.copyItem(at: given, to: url)
        }

        static var transferRepresentation: some TransferRepresentation {
            FileRepresentation(importedContentType: .movie) { try PhotoFile($0.file) }
            FileRepresentation(importedContentType: .image) { try PhotoFile($0.file) }
        }
    }
}
