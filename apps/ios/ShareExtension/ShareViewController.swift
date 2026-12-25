// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import os
import SwiftUI
import UIKit
import UniformTypeIdentifiers

private let log = Logger(subsystem: "tools.cbb", category: "share")

/// Share and the text selection menu's Share: hands the text or the link to the
/// app, which sends it to the group as its Home button sends the clipboard, the
/// next time it runs (docs/apps.md, "Share"). It waits for the user's choice:
/// Send, or Send as a secret. Images and files go to one device, which is
/// chosen in the app: the sheet says so.
final class ShareViewController: UIViewController {
    private let model = ShareModel()

    override func viewDidLoad() {
        super.viewDidLoad()
        let host = UIHostingController(rootView: ShareView(model: model) { [weak self] in
            self?.extensionContext?.completeRequest(returningItems: nil)
        })
        addChild(host)
        host.view.frame = view.bounds
        host.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(host.view)
        host.didMove(toParent: self)
        model.close = { [weak self] in self?.extensionContext?.completeRequest(returningItems: nil) }
        let items = extensionContext?.inputItems as? [NSExtensionItem] ?? []
        Task { @MainActor in await model.read(items) }
    }
}

@MainActor
final class ShareModel: ObservableObject {
    enum State: Equatable { case reading, choosing(String), sent, failed(String) }
    @Published var state = State.reading
    /// Closes the sheet.
    var close: () -> Void = {}

    /// Reads what was shared: a text waits for the user's choice. Images and
    /// files go to one device, which the app asks for and Share does not.
    func read(_ items: [NSExtensionItem]) async {
        if Self.hasMedia(items) {
            state = .failed(String(localized: "Images and files go to one device: open the device in CBB and send them there."))
        } else if let text = await Self.text(of: items), !text.isEmpty {
            state = .choosing(text)
        } else {
            state = .failed(String(localized: "There is no text to send."))
        }
    }

    /// Sends the text the user chose to send, as a secret or not.
    func choose(secret: Bool) {
        guard case let .choosing(text) = state else { return }
        Task { await send(text, secret: secret) }
    }

    func send(_ text: String, secret: Bool) async {
        do {
            try OneShot.send(text, secret: secret)
            state = .sent
            // Long enough to read that the app sends it.
            try? await Task.sleep(for: .seconds(3))
            close()
        } catch {
            let summary: String
            switch error {
            case OneShot.Failure.noGroup: summary = String(localized: "This phone is in no group yet: open CBB to make one or join one.")
            default: summary = String(localized: "Sending failed.")
            }
            let detail = String(reflecting: error)
            log.error("\(summary, privacy: .public) \(detail, privacy: .public)")
            state = .failed(Shared.showsErrorDetails ? summary + "\n\n" + detail : summary)
        }
    }

    /// Whether images or files are shared, and not only a text or a link.
    static func hasMedia(_ items: [NSExtensionItem]) -> Bool {
        items.flatMap { $0.attachments ?? [] }.contains { p in
            let isText = p.hasItemConformingToTypeIdentifier(UTType.url.identifier) && !p.hasItemConformingToTypeIdentifier(UTType.fileURL.identifier)
                || p.hasItemConformingToTypeIdentifier(UTType.plainText.identifier)
            return !isText && (p.hasItemConformingToTypeIdentifier(UTType.image.identifier) || p.hasItemConformingToTypeIdentifier(UTType.data.identifier))
        }
    }

    /// The shared text, or the shared link as text.
    static func text(of items: [NSExtensionItem]) async -> String? {
        for item in items {
            for p in item.attachments ?? [] {
                if p.hasItemConformingToTypeIdentifier(UTType.url.identifier),
                   let url = try? await p.loadItem(forTypeIdentifier: UTType.url.identifier) as? URL {
                    return url.absoluteString
                }
                if p.hasItemConformingToTypeIdentifier(UTType.plainText.identifier),
                   let s = try? await p.loadItem(forTypeIdentifier: UTType.plainText.identifier) as? String {
                    return s
                }
            }
            if let s = item.attributedContentText?.string, !s.isEmpty { return s }
        }
        return nil
    }
}

struct ShareView: View {
    @ObservedObject var model: ShareModel
    let done: () -> Void

    var body: some View {
        VStack(spacing: 16) {
            switch model.state {
            case .reading:
                ProgressView()
            case .choosing:
                Image(systemName: "paperplane").font(.largeTitle)
                Button { model.choose(secret: false) } label: { Text("Send").frame(maxWidth: .infinity) }
                    .buttonStyle(.borderedProminent)
                Button { model.choose(secret: true) } label: { Text("Send as a secret").frame(maxWidth: .infinity) }
                    .buttonStyle(.bordered)
                Text("A secret leaves no trace in the computers' clipboard history.")
                    .font(.footnote).foregroundStyle(.secondary).multilineTextAlignment(.center)
            case .sent:
                Image(systemName: "checkmark.circle").font(.largeTitle)
                Text("CBB sends it to your devices the next time you open it.").multilineTextAlignment(.center)
            case .failed(let message):
                Image(systemName: "exclamationmark.triangle").font(.largeTitle)
                Text(verbatim: message).multilineTextAlignment(.center)
            }
            if case .choosing = model.state {
                Button(role: .cancel, action: done) { Text("Cancel") }
            } else {
                Button(action: done) { Text("Done") }
                    .buttonStyle(.borderedProminent)
            }
        }
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Color(uiColor: .systemBackground))
    }
}

/// One share, handed to the app: the extension checks there is a group
/// and keeps what was shared in the app group (ShareQueue); the app's
/// member sends it the next time the app runs. The extension runs no member
/// of its own, since two members with one device key would fight over the
/// group's state.
@MainActor
enum OneShot {
    enum Failure: Error { case noGroup }

    /// Sends a text, as a secret or not.
    static func send(_ text: String, secret: Bool) throws {
        guard Shared.hasGroup else { throw Failure.noGroup }
        try ShareQueue.add(text: text, secret: secret)
    }
}
