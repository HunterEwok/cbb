// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBScreens
import PhotosUI
import SwiftUI
import UIKit
import UniformTypeIdentifiers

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

/// The sheets of FL and SF over Start and Home: the files that are open, and
/// the device for files that another app shared. They show after the entry.
struct FileScreens: ViewModifier {
    @EnvironmentObject private var model: AppModel
    @ObservedObject var files: FileDesk
    @ObservedObject var screens: ScreenStore

    func body(content: Content) -> some View {
        let entered = model.entered || !model.asksAtEntry
        content
            .sheet(isPresented: Binding(get: { entered && files.opened != nil }, set: { on in
                if !on { Task { await files.done(Screens.FL.close) } }
            })) {
                OpenedFilesSheet(files: files, screens: screens)
            }
            .sheet(isPresented: Binding(get: { entered && screens.screens[Screens.SF.name]?.send.step == .choose }, set: { on in
                if !on { Task { await files.leave() } }
            })) {
                SendFilesSheet(files: files, screens: screens)
            }
    }
}

/// The open files. The system's sheets save and share them, and the press goes
/// on once the files are there.
private struct OpenedFilesSheet: View {
    @EnvironmentObject private var model: AppModel
    @ObservedObject var files: FileDesk
    @ObservedObject var screens: ScreenStore
    @State private var saves = false
    @State private var shares = false
    /// Why Photos or the other app did not take them.
    @State private var failed: String?

    private typealias Name = Screens.FL
    private var screen: SharedScreen { screens.screens[Name.name] ?? SharedScreen() }
    private var tops: [URL] { files.opened?.tops ?? [] }

    var body: some View {
        let id = screen.files.opened.id, from = screen.files.came.first { $0.id == id }?.origin.name ?? ""
        NavigationStack {
            OpenedFilesView(screen: screen, problem: failed ?? model.problem(of: screen), press: press)
                .navigationTitle(Text("Files from \(from)"))
                .navigationBarTitleDisplayMode(.inline)
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) {
                        Button { press(Name.close) } label: { Text("Close") }
                            .disabled(!screen.can(Name.close))
                            .accessibilityIdentifier(Name.close)
                    }
                }
        }
        .interactiveDismissDisabled(!screen.can(Name.close))
        .sheet(isPresented: $saves) {
            SaveToFiles(files: tops) { saved in
                saves = false
                if saved { done(Name.saved) }
            }
            .ignoresSafeArea()
        }
        .sheet(isPresented: $shares) {
            ShareFiles(files: tops) { ended in
                shares = false
                if case let .failure(error) = ended { failed = AppModel.describe(error) }
            }
        }
    }

    private func press(_ button: String) {
        failed = nil
        switch button {
        case Name.saved: saves = true
        case Name.share: shares = true
        case Name.photos:
            Task {
                do {
                    try await Gallery.add(Gallery.kinds(of: tops) ?? [])
                    done(button)
                } catch { failed = AppModel.describe(error) }
            }
        default: done(button)
        }
    }

    private func done(_ button: String) { Task { await files.done(button) } }
}

/// SF with its way out.
private struct SendFilesSheet: View {
    @ObservedObject var files: FileDesk
    @ObservedObject var screens: ScreenStore

    var body: some View {
        NavigationStack {
            SendFilesView(screen: screens.screens[Screens.SF.name] ?? SharedScreen()) { button, with in
                Task { await files.choose(button, with) }
            }
            .navigationTitle(Text("Send files"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button(role: .destructive) { Task { await files.leave() } } label: { Text("Do not send") }
                        .accessibilityIdentifier("SF3")
                }
            }
        }
        // A swipe would erase the files unasked.
        .interactiveDismissDisabled()
    }
}

/// The cards of FL over the devices.
struct HomeFiles: View {
    @EnvironmentObject private var model: AppModel
    @ObservedObject var files: FileDesk
    @ObservedObject var screens: ScreenStore
    @Environment(\.palette) private var palette

    var body: some View {
        let screen = screens.screens[Screens.FL.name] ?? SharedScreen()
        if files.copying > 0 {
            HStack(spacing: Tokens.spacingSmall) {
                ProgressView()
                Text("Reading the files…").foregroundStyle(palette.textDim)
            }
            .accessibilityElement(children: .combine)
        }
        FilesCards(screen: screen, problem: model.problem(of: screen), why: { model.problem(of: $0, on: $1) },
                   open: { id in Task { await files.open(id) } },
                   press: { button, with in Task { await screens.press(button, on: Screens.FL.name, with: with) } })
    }
}

/// "Send files" on a device's card (DC8): photos and videos, or files and
/// folders, which go to the device at once.
struct SendFilesMenu<Title: View>: View {
    let device: String
    @ViewBuilder let title: () -> Title
    @EnvironmentObject private var model: AppModel
    @State private var photos = false
    @State private var importing = false
    @State private var picked: [PhotosPickerItem] = []

    var body: some View {
        Menu {
            Button { photos = true } label: { Label { Text("Photos and videos") } icon: { Image(systemName: "photo.on.rectangle") } }
            Button { importing = true } label: { Label { Text("Files and folders") } icon: { Image(systemName: "folder") } }
        } label: {
            title()
        }
        .photosPicker(isPresented: $photos, selection: $picked, matching: .any(of: [.images, .videos]), preferredItemEncoding: .current)
        .onChange(of: picked) { _, items in
            guard !items.isEmpty else { return }
            picked = []
            Task { await model.send(to: device) { try await PickedFiles.add(items, to: $0) } }
        }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.item, .folder], allowsMultipleSelection: true) { result in
            switch result {
            case let .success(urls): Task { await model.send(to: device) { try await PickedFiles.add(urls, to: $0) } }
            case let .failure(error): model.message = AppModel.describe(error)
            }
        }
    }
}
