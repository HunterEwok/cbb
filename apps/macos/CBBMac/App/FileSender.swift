// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import AppKit
import CBBAPI
import CBBModel
import Foundation

/// Files and folders from this Mac to one device of the group, which saves
/// them (docs/apps.md, "Files on the iPhone, iPad and Mac"). The app reads
/// them as its user, since the service may not open what the user keeps in
/// private, and hands their bytes over the control socket (docs/core-api.md,
/// `send_media`).
struct FileSender {
    var client = ControlClient()

    /// Asks which files and folders to send; empty when the person closed
    /// the panel.
    @MainActor
    static func pick(for window: NSWindow?) async -> [URL] {
        let panel = NSOpenPanel()
        (panel.canChooseFiles, panel.canChooseDirectories, panel.allowsMultipleSelection) = (true, true, true)
        panel.prompt = String(localized: "Send")
        let answer: NSApplication.ModalResponse
        if let window {
            answer = await panel.beginSheetModal(for: window)
        } else {
            answer = await withCheckedContinuation { done in panel.begin { done.resume(returning: $0) } }
        }
        return answer == .OK ? panel.urls : []
    }

    /// Does what clip.send_media does where the engine opens the files itself
    /// (docs/api.md, "The engine in the service"): returns once the device has
    /// them all. How far they are the service tells every app
    /// (clip_files_moving).
    func send(_ files: Cbb_Api_V1_ClipSendMedia) async throws -> ApiResponse.OneOf_Result? {
        try await Task.detached(priority: .userInitiated) {
            do {
                try sendNow(FileTree(parts: files.parts), to: files.device.hex)
            } catch let why as FileTree.Failure {
                throw ApiFailure(code: "clip/files", kind: .failed, message: "The files cannot be read.", details: String(reflecting: why))
            }
            return .clipSendMedia(.init())
        }.value
    }

    func sendNow(_ tree: FileTree, to id: String) throws {
        // Another device may take long to get them.
        let fd = try client.connect(timeout: 0)
        defer { close(fd) }
        var rest = Data()
        do {
            try Self.write(tree, to: id) { try ControlClient.send(fd, $0) }
        } catch let broken as Control.Failure {
            // The service may have refused them midway and said why.
            if let (answer, _) = try? ControlClient.receive(fd, into: &rest), let why = Self.failure(answer) { throw why }
            throw broken
        }
        guard let (answer, _) = try ControlClient.receive(fd, into: &rest) else {
            throw Control.Failure.broken("the service closed the connection")
        }
        if let why = Self.failure(answer) { throw why }
    }

    /// The request with its files, message by message: each part, then its
    /// bytes, and the end.
    static func write(_ tree: FileTree, to id: String, _ out: (Data) throws -> Void) throws {
        var h = Control.Header(op: "send_media")
        h.device = id
        try out(Control.encode(h))
        for item in tree.items {
            var part = Control.Header(op: "part")
            part.part = Control.Part(path: item.path, dir: item.dir ? true : nil, size: item.dir ? nil : Int64(item.size))
            try out(Control.encode(part))
            if item.dir { continue }
            try FileTree.read(item) { try out(Control.encode(Control.Header(op: "data"), payload: $0)) }
        }
        var end = Control.Header(op: "part")
        end.done = true
        try out(Control.encode(end))
    }

    /// Why the files did not go, from the service's answer; nil when it is no
    /// error. A device's refusal comes with its word, and the details of an
    /// engine's error begin with its code: the app has its own words for both.
    static func failure(_ answer: Control.Header) -> ApiFailure? {
        guard let error = answer.error else { return nil }
        let details = answer.details ?? ""
        if let why = answer.why, !why.isEmpty {
            return ApiFailure(code: "command/" + why, kind: .refused, message: error, details: details)
        }
        let code = String(details.prefix { $0 != ":" && $0 != " " })
        return ApiFailure(code: code.contains("/") ? code : "service/refused", kind: .failed, message: error, details: details)
    }
}
