// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import QuickLookThumbnailing
import SwiftUI

/// The cards of the screen FL (docs/scenario.md): the files that came for the
/// person, those on their way, and those that did not go. They stand over the
/// devices, each only while there is something to say. The iPhone app and the
/// Mac app share this file.
struct FilesCards: View {
    let screen: SharedScreen
    /// Why the last step did not work, in the app's words.
    let problem: String?
    /// The same for files that the device with this name did not get.
    let why: (Cbb_Api_V1_Error, _ device: String) -> String
    /// Opens the files with this ID (FL1).
    let open: (Data) -> Void
    let press: (String, Cbb_Api_V1_ScreenPress.OneOf_With?) -> Void
    @Environment(\.palette) private var palette
    @Environment(\.dynamicTypeSize) private var textSize

    private typealias Name = Screens.FL
    private var files: Cbb_Api_V1_FilesScreen { screen.files }

    var body: some View {
        if let problem, !files.hasOpened {
            Text(verbatim: problem).font(.callout).foregroundStyle(palette.danger)
                .fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading)
                .accessibilityIdentifier("FL.problem")
        }
        ForEach(files.came, id: \.id) { came($0) }
        ForEach(Array(files.coming.enumerated()), id: \.offset) { _, m in
            moving(Text("On the way from \(m.device.name)"), nil, m.done, m.total)
        }
        ForEach(Array(files.going.enumerated()), id: \.offset) { _, g in
            if g.hasProblem {
                failed(g)
            } else {
                moving(Text("On the way to \(g.device.name)"), g.hasSum ? g.sum : nil, g.done, g.total)
            }
        }
    }

    private func came(_ f: Cbb_Api_V1_FilesScreen.Came) -> some View {
        // At the largest text sizes the words need the whole width.
        let large = textSize.isAccessibilitySize
        let stack = large ? AnyLayout(VStackLayout(alignment: .leading, spacing: Tokens.spacingSmall)) : AnyLayout(HStackLayout(spacing: Tokens.spacingMedium))
        return Button { open(f.id) } label: {
            stack {
                Image(systemName: "tray.and.arrow.down.fill").font(.title3).foregroundStyle(palette.accent).accessibilityHidden(true)
                VStack(alignment: .leading, spacing: 2) {
                    Text.hairSpaced(Text("Files from \(f.origin.name)")).fontWeight(.semibold)
                    FilesSum(sum: f.sum)
                }
                if !large { Spacer(minLength: Tokens.spacingSmall) }
                if !screen.can(Name.open), screen.waits == .moment { ProgressView().controlSize(.small) }
                if !large { Image(systemName: "chevron.forward").foregroundStyle(palette.textDim).accessibilityHidden(true) }
            }
            .padding(Tokens.spacingMedium)
            .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .disabled(!screen.can(Name.open))
        .glassTile(.card)
        .accessibilityIdentifier(Name.open)
    }

    private func moving(_ title: Text, _ sum: Cbb_Api_V1_FilesScreen.Sum?, _ done: UInt64, _ total: UInt64) -> some View {
        VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
            title.fontWeight(.semibold)
            if let sum { FilesSum(sum: sum) }
            if total > 0 {
                ProgressView(value: Double(min(done, total)), total: Double(total))
                Text("\(FilesSum.size(done)) of \(FilesSum.size(total))").font(.caption).foregroundStyle(palette.textDim).monospacedDigit()
            } else {
                // The first bytes are not there yet.
                ProgressView().progressViewStyle(.linear)
            }
        }
        .padding(Tokens.spacingMedium)
        .frame(maxWidth: .infinity, alignment: .leading)
        .glassTile(.card)
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("FL8")
    }

    private func failed(_ g: Cbb_Api_V1_FilesScreen.Going) -> some View {
        VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
            Text("Not sent to \(g.device.name)").fontWeight(.semibold)
            FilesSum(sum: g.sum)
            Text(verbatim: why(g.problem, g.device.name)).font(.callout).foregroundStyle(palette.danger)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("FL9.problem")
            HStack(spacing: Tokens.spacingMedium) {
                Button { press(Name.sendAgain, .going(g.number)) } label: { Text("Send again") }
                    .disabled(!screen.can(Name.sendAgain))
                    .accessibilityIdentifier(Name.sendAgain)
                Button(role: .destructive) { press(Name.drop, .going(g.number)) } label: { Text("Do not send") }
                    .disabled(!screen.can(Name.drop))
                    .accessibilityIdentifier(Name.drop)
            }
            .buttonStyle(.bordered)
        }
        .padding(Tokens.spacingMedium)
        .frame(maxWidth: .infinity, alignment: .leading)
        .glassTile(.card)
    }
}

/// What a person reads of some files: their names, how many and how large.
struct FilesSum: View {
    let sum: Cbb_Api_V1_FilesScreen.Sum
    @Environment(\.palette) private var palette
    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            // Of thousands the first few are enough for one line.
            Text(verbatim: sum.names.prefix(5).joined(separator: ", "))
                .lineLimit(textSize.isAccessibilitySize ? 3 : 1).truncationMode(.middle)
            Text("Files: \(Int(sum.files)) · \(Self.size(sum.size))")
        }
        .font(.subheadline)
        .foregroundStyle(palette.textDim)
    }

    static func size(_ bytes: UInt64) -> String { Int64(clamping: bytes).formatted(.byteCount(style: .file)) }
}

/// Files that are open (FL1): what they are, and the ways to have them. The
/// system's own sheets save and share, so the app hands a press on only once
/// they did it.
struct OpenedFilesView: View {
    let screen: SharedScreen
    let problem: String?
    let press: (String) -> Void
    @State private var deletes = false
    @Environment(\.palette) private var palette

    private typealias Name = Screens.FL
    private var parts: [Cbb_Api_V1_MediaPart] { screen.files.opened.parts.filter { !$0.dir } }

    var body: some View {
        Form {
            Section {
                button(Name.saved, Text("Save to Files"), "folder")
                button(Name.photos, Text("Save to Photos"), "photo.on.rectangle")
                button(Name.share, Text("Share"), "square.and.arrow.up")
                if screen.button(Name.delete) != nil {
                    Button(role: .destructive) { deletes = true } label: { Label { Text("Delete") } icon: { Image(systemName: "trash") } }
                        .disabled(!screen.can(Name.delete))
                        .accessibilityIdentifier(Name.delete)
                }
            } footer: {
                VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                    if let problem {
                        Text(verbatim: problem).foregroundStyle(palette.danger).accessibilityIdentifier("FL.problem")
                    }
                    Text("CBB keeps them here until you save or delete them.")
                }
            }
            Section {
                ForEach(Array(parts.enumerated()), id: \.offset) { _, p in
                    HStack(spacing: Tokens.spacingMedium) {
                        FilePicture(url: URL(fileURLWithPath: p.file))
                        VStack(alignment: .leading, spacing: 2) {
                            Text(verbatim: p.path).lineLimit(2).truncationMode(.middle)
                            Text(verbatim: FilesSum.size(p.size)).font(.caption).foregroundStyle(palette.textDim)
                        }
                    }
                    .accessibilityElement(children: .combine)
                }
            }
        }
        .formStyle(.grouped)
        .confirmationDialog(Text("Delete these files?"), isPresented: $deletes, titleVisibility: .visible) {
            Button(role: .destructive) { press(Name.delete) } label: { Text("Delete") }
        } message: {
            Text("They go from this device. The device that sent them keeps its own.")
        }
    }

    @ViewBuilder private func button(_ name: String, _ title: Text, _ symbol: String) -> some View {
        if screen.button(name) != nil {
            Button { press(name) } label: { Label { title } icon: { Image(systemName: symbol) } }
                .disabled(!screen.can(name))
                .accessibilityIdentifier(name)
        }
    }
}

/// A small picture of a file, as the system draws it; its symbol until then.
private struct FilePicture: View {
    let url: URL
    @State private var picture: CGImage?
    @Environment(\.displayScale) private var scale
    @Environment(\.palette) private var palette

    var body: some View {
        Group {
            if let picture {
                Image(decorative: picture, scale: scale).resizable().scaledToFit()
            } else {
                Image(systemName: "doc").font(.title2).foregroundStyle(palette.textDim)
            }
        }
        .frame(width: 44, height: 44)
        .accessibilityHidden(true)
        .task(id: url) {
            let asks = QLThumbnailGenerator.Request(fileAt: url, size: CGSize(width: 44, height: 44), scale: scale, representationTypes: .thumbnail)
            picture = try? await QLThumbnailGenerator.shared.generateBestRepresentation(for: asks).cgImage
        }
    }
}

/// SF: the device for files that another app shared.
struct SendFilesView: View {
    let screen: SharedScreen
    let press: (String, Cbb_Api_V1_ScreenPress.OneOf_With?) -> Void
    @Environment(\.palette) private var palette
    @Environment(\.dynamicTypeSize) private var textSize

    private typealias Name = Screens.SF

    var body: some View {
        Form {
            Section { FilesSum(sum: screen.send.sum) }
            if screen.send.step == .choose {
                Section {
                    ForEach(screen.send.devices, id: \.device.id) { row($0) }
                    if screen.send.devices.isEmpty {
                        Text("No device of your group takes files. Computers and phones with CBB do.").foregroundStyle(palette.textDim)
                    }
                } header: {
                    Text("Which device gets them?")
                }
            }
            if screen.waits == .engine {
                Section { EngineAway(screen: screen) }
            }
        }
        .formStyle(.grouped)
    }

    private func row(_ r: Cbb_Api_V1_SendScreen.Row) -> some View {
        Button {
            var to = Cbb_Api_V1_ScreenPress.DeviceChoice()
            to.device = r.device.id
            press(Name.device, .device(to))
        } label: {
            // At the largest text sizes a name and a word have no room side by side.
            let large = textSize.isAccessibilitySize
            let stack = large ? AnyLayout(VStackLayout(alignment: .leading, spacing: 4)) : AnyLayout(HStackLayout())
            stack {
                Text(verbatim: r.device.name)
                if !large { Spacer() }
                switch r.why {
                case "offline": Text("offline").foregroundStyle(palette.textDim)
                case "waiting": Text("busy").foregroundStyle(palette.textDim)
                default: EmptyView()
                }
            }
        }
        .disabled(!r.can || !screen.can(Name.device))
        .accessibilityIdentifier(Name.device)
    }
}

extension SharedScreen {
    /// Why the last step did not work. The engine has one code for files that
    /// it cannot read and for those that it cannot save: FL only saves.
    var failure: ApiFailure {
        var error = problem
        if name == Screens.FL.name, error.code == "clip/files" { error.code = "clip/save" }
        return ApiFailure(error)
    }
}

/// The app's words for the errors of files that both apps have alike; nil for
/// any other.
func filesText(_ f: ApiFailure, _ bundle: Bundle) -> String? {
    switch f.code {
    case "clip/away": String(localized: "The other device went away before it had them all. Send them again once it is online.", bundle: bundle)
    case "clip/muted": String(localized: "This device is muted: its copies do not reach the group.", bundle: bundle)
    case "clip/background": String(localized: "Not sent: CBB was not on the screen, and iOS stops a large transfer then. Send the files again, and keep CBB open until they are there.", bundle: bundle)
    case "clip/save": String(localized: "The files could not be opened. Free some space on this device, then try again.", bundle: bundle)
    default: nil
    }
}
