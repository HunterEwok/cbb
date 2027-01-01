// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import CBBScreens
import PhotosUI
import SwiftUI
import UIKit

/// The sheet of PS: what the person puts where they write on a computer
/// (docs/design.md, "Remote paste").
struct PasteView: View {
    let device: AppModel.Computer
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    /// Why what the person chose could not be read.
    @State private var unread: String?
    /// The app reads what the person chose, before the press.
    @State private var reading = false

    var body: some View {
        WithScreen(screens: model.screens, name: Screens.PS.name) { screen in
            let screen = screen ?? SharedScreen()
            PasteForm(screen: screen, device: device.name, problem: unread ?? model.problem(of: screen), busy: reading, cancel: { dismiss() },
                      paste: paste, photo: photo, files: files)
        }
        .opens(Screens.PS.name, in: model.screens) { $0.device = Data(hex: device.id) ?? Data() }
    }

    private func run(_ paste: @escaping () async throws -> Bool) {
        (unread, reading) = (nil, true)
        Task {
            do { if try await paste() { dismiss() } } catch { unread = AppModel.describe(error) }
            reading = false
        }
    }

    /// Sends the field, or what the clipboard holds when the field is empty
    /// (iOS asks once whether the app may read it, unless its Settings allow it).
    private func paste(_ typed: Cbb_Api_V1_ScreenPress.Paste) {
        run {
            var what = typed
            if what.text.isEmpty { what.text = await Self.clipboardText() }
            return await model.paste(what)
        }
    }

    /// Sends a picked picture as an image, PNG or JPEG as Images makes it.
    private func photo(_ item: PhotosPickerItem, _ enter: Bool) {
        run {
            guard let data = try await item.loadTransferable(type: Data.self), let picture = Self.picture(data) else { throw Unreadable() }
            var what = Cbb_Api_V1_ScreenPress.Paste()
            (what.parts, what.enter) = ([picture], enter)
            return await model.paste(what)
        }
    }

    /// Sends picked files and folders as one copy.
    private func files(_ urls: [URL], _ enter: Bool) {
        run { try await model.paste(enter: enter) { try await PickedFiles.add(urls, to: $0) } }
    }

    /// No picture, or one over the limit of a copy.
    struct Unreadable: Error {}

    /// The picture as the group carries it: its own bytes when they are PNG,
    /// JPEG or GIF, else converted; nil for no picture, or one that is too large.
    static func picture(_ data: Data) -> Cbb_Api_V1_MediaPart? {
        guard let image = UIImage(data: data), let copied = Self.image(data, image), Int64(copied.data.count) <= Images.maxCopy else { return nil }
        return .picture(copied.data, type: copied.type)
    }

    private static func image(_ data: Data, _ image: UIImage) -> Images.Copied? {
        if data.starts(with: [0x89, 0x50, 0x4E, 0x47]) { return Images.Copied(type: "image/png", data: data) }
        if data.starts(with: [0xFF, 0xD8, 0xFF]) { return Images.Copied(type: "image/jpeg", data: data) }
        if data.starts(with: Array("GIF8".utf8)) { return Images.Copied(type: "image/gif", data: data) }
        return Images.convert(image)
    }

    /// The clipboard's text, read off the main thread: the read waits while
    /// iOS asks the user to allow it, and on the main thread the app froze
    /// until the user answered.
    nonisolated static func clipboardText() async -> String {
        await Task.detached(priority: .userInitiated) { UIPasteboard.general.string ?? "" }.value
    }
}

/// The screen PS (docs/scenario.md): a text, a picture or files for the place
/// where the person writes on a device, with Enter after it if asked.
struct PasteForm: View {
    let screen: SharedScreen
    /// The name of the device, before the screen says it too.
    let device: String
    /// Why the device did not take it, in the app's words.
    let problem: String?
    /// The app reads what goes there.
    var busy = false
    let cancel: () -> Void
    let paste: (Cbb_Api_V1_ScreenPress.Paste) -> Void
    let photo: (PhotosPickerItem, _ enter: Bool) -> Void
    let files: ([URL], _ enter: Bool) -> Void
    @Environment(\.palette) private var palette
    @State private var text = ""
    @State private var enter = false
    @State private var secret = false
    @State private var picked: PhotosPickerItem?
    @State private var importing = false
    @FocusState private var editing: Bool

    private typealias Name = Screens.PS
    private var waits: Bool { busy || screen.hasWait }
    private var name: String { screen.about.isEmpty ? device : screen.about }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField(text: $text, axis: .vertical) { Text("Text") }
                        .lineLimit(3...10)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .focused($editing)
                        .accessibilityIdentifier("PS.text")
                } footer: {
                    Text("It goes where \(name)'s keyboard focus is, once its user turned remote paste on there. Left empty, Paste sends what the clipboard holds.")
                }
                // Why the computer did not take it, right under the text, where
                // the keyboard does not hide it.
                if let problem, !waits {
                    Section {
                        Text(verbatim: problem).foregroundStyle(palette.danger).textSelection(.enabled).accessibilityIdentifier("PS.problem")
                    }
                }
                Section {
                    Toggle(isOn: $enter) { Text("Press Enter after it") }
                    Toggle(isOn: $secret) { Text("A secret") }
                } footer: {
                    Text("Enter runs a command in a terminal, so the computer takes it only when its user allowed that. A secret leaves no trace in the computer's log or clipboard.")
                }
                Section {
                    PhotosPicker(selection: $picked, matching: .images) { Text("Paste a picture…") }
                        .disabled(waits || !screen.can(Name.files))
                        .accessibilityIdentifier("PS.photo")
                    Button { importing = true } label: { Text("Paste files…") }
                        .disabled(waits || !screen.can(Name.files))
                        .accessibilityIdentifier(Name.files)
                } footer: {
                    Text("A picture or files go to the group as a copy, and the computer pastes them where its focus is, as Cmd+V or Ctrl+V would: into a chat, a document or a folder. Enter, if on, sends them in a chat.")
                }
            }
            .scrollContentBackground(.hidden)
            .sheetBackground()
            .onChange(of: picked) { _, item in
                guard let item else { return }
                picked = nil
                photo(item, enter)
            }
            .fileImporter(isPresented: $importing, allowedContentTypes: [.item, .folder], allowsMultipleSelection: true) { result in
                if case .success(let urls) = result { files(urls, enter) }
            }
            .navigationTitle(Text("Paste on \(name)"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(action: cancel) { Text("Cancel") } }
                ToolbarItem(placement: .confirmationAction) {
                    if waits {
                        ProgressView().accessibilityIdentifier("PS.wait")
                    } else {
                        Button { send() } label: { Text("Paste").modifier(DimsWhenDisabled()) }
                            .disabled(!screen.can(Name.paste))
                            .accessibilityIdentifier(Name.paste)
                    }
                }
            }
        }
    }

    private func send() {
        editing = false
        var what = Cbb_Api_V1_ScreenPress.Paste()
        (what.text, what.secret, what.enter) = (text, secret, enter)
        paste(what)
    }
}
