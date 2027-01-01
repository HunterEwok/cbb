// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBKit
import Foundation
import UniformTypeIdentifiers

extension Outbox {
    static let folder = "outbox"

    /// The outbox of the app and its Share extension, beside the group's
    /// file.
    static var shared: Outbox {
        Outbox(Shared.groupFile.deletingLastPathComponent().appendingPathComponent(folder, isDirectory: true))
    }
}

/// The files another app hands over, in Share or dropped.
enum HandedFiles {
    /// Copies what the providers hold into draft, one after the other: the
    /// system writes each to a file first, so that a large video never lies
    /// in the memory.
    static func add(_ providers: [NSItemProvider], to draft: Outbox.Draft) async throws {
        for p in providers {
            let original = await original(p)
            // The system makes no file of a folder: it is read where it lies.
            if let original, (try? original.resourceValues(forKeys: [.isDirectoryKey]))?.isDirectory == true {
                try add(original, to: draft)
                continue
            }
            guard let type = type(of: p.registeredTypeIdentifiers) else { throw FileTree.Failure.nothing }
            // Without a name from the app the system calls its file by the
            // kind, such as "PDF document.pdf".
            let name = p.suggestedName == nil ? original?.lastPathComponent : nil
            try await withCheckedThrowingContinuation { (done: CheckedContinuation<Void, Error>) in
                _ = p.loadFileRepresentation(forTypeIdentifier: type) { url, error in
                    // The file is there only until this returns.
                    done.resume(with: Result {
                        guard let url else { throw error ?? FileTree.Failure.unread(type, why: "no file came") }
                        try draft.add(url, named: name)
                    })
                }
            }
        }
    }

    /// Copies a file or a folder of another app, or of the iCloud Drive,
    /// into draft.
    static func add(_ url: URL, to draft: Outbox.Draft) throws {
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        // The coordinator waits until a file that is only in the cloud is
        // here, and until the app that writes it is done.
        var refused: NSError?
        var read: Result<Void, Error>?
        NSFileCoordinator().coordinate(readingItemAt: url, options: [], error: &refused) { at in
            read = Result { try draft.add(at, named: url.lastPathComponent) }
        }
        if let refused { throw refused }
        try read?.get()
    }

    /// Where the file lies, when the app tells it.
    private static func original(_ p: NSItemProvider) async -> URL? {
        guard p.registeredTypeIdentifiers.contains(UTType.fileURL.identifier) else { return nil }
        let url = await withCheckedContinuation { (done: CheckedContinuation<URL?, Never>) in
            _ = p.loadObject(ofClass: URL.self) { url, _ in done.resume(returning: url) }
        }
        return url?.isFileURL == true ? url : nil
    }

    /// The form to take of those an app offers, the best first: its own
    /// file, so a photo stays as it was taken. Nil when there is no file, as
    /// with a link.
    static func type(of offered: [String]) -> String? {
        let types = offered.compactMap { UTType($0) }.filter { !$0.conforms(to: .url) }
        return (types.first { $0.conforms(to: .data) } ?? types.first { $0.conforms(to: .directory) })?.identifier
    }
}
