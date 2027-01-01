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
            guard let type = type(of: p.registeredTypeIdentifiers) else { throw FileTree.Failure.nothing }
            try await withCheckedThrowingContinuation { (done: CheckedContinuation<Void, Error>) in
                _ = p.loadFileRepresentation(forTypeIdentifier: type) { url, error in
                    // The file is there only until this returns.
                    done.resume(with: Result {
                        guard let url else { throw error ?? FileTree.Failure.unread(type, why: "no file came") }
                        try draft.add(url)
                    })
                }
            }
        }
    }

    /// The form to take of those an app offers, the best first: its own
    /// file, so a photo stays as it was taken. Nil when there is no file, as
    /// with a link.
    static func type(of offered: [String]) -> String? {
        let types = offered.compactMap { UTType($0) }.filter { !$0.conforms(to: .url) }
        return (types.first { $0.conforms(to: .data) } ?? types.first { $0.conforms(to: .directory) })?.identifier
    }
}
