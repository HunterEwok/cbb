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

    /// Sends the files and folders at urls to the device with this ID and
    /// name, and returns once it has them all; moved hears how far they are.
    func send(_ urls: [URL], to id: String, name: String, moved: @escaping @Sendable (Control.Moved) -> Void = { _ in }) async throws {
        try await Task.detached(priority: .userInitiated) {
            try sendNow(FileTree(urls), to: id, name: name, moved: moved)
        }.value
    }

    func sendNow(_ tree: FileTree, to id: String, name: String, moved: (Control.Moved) -> Void) throws {
        // Another device may take long to get them.
        let fd = try client.connect(timeout: 0)
        defer { close(fd) }
        do {
            try Self.write(tree, to: id) { try ControlClient.send(fd, $0) }
        } catch let broken as Control.Failure {
            // The service may have refused them midway and said why.
            var rest = Data()
            if let (answer, _) = try? ControlClient.receive(fd, into: &rest), let why = Self.failure(answer, name) { throw why }
            throw broken
        }
        var rest = Data()
        while let (answer, _) = try ControlClient.receive(fd, into: &rest) {
            if let why = Self.failure(answer, name) { throw why }
            guard let m = answer.moved else { return }
            moved(m)
        }
        throw Control.Failure.broken("the service closed the connection")
    }

    /// The request with its files, message by message: each part, then its
    /// bytes, and the end.
    static func write(_ tree: FileTree, to id: String, _ out: (Data) throws -> Void) throws {
        var h = Control.Header(op: "send_media")
        (h.device, h.moved) = (id, Control.Moved())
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
    /// error. The details of an engine's error begin with its code, which
    /// the app has its own words for.
    static func failure(_ answer: Control.Header, _ name: String) -> Error? {
        guard let error = answer.error else { return nil }
        let details = answer.details ?? ""
        if let why = answer.why, !why.isEmpty { return MacModel.CommandRefused(why: why, reason: details, device: name) }
        let code = String(details.prefix { $0 != ":" && $0 != " " })
        guard code.contains("/") else { return Control.Failure.refused(error, detail: answer.details) }
        return ApiFailure(code: code, kind: .failed, message: error, details: details)
    }
}
