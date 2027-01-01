// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBKit
import CBBScreens
import Foundation

/// What the screens FL and SF need of the phone (docs/apps.md, "Files on the
/// iPhone, iPad and Mac"): the files that are open, in a folder that closes
/// with them, and the copies in the outbox, which go once no screen has them.
/// What may be done and when is the shared logic's (docs/screens.md).
@MainActor
final class FileDesk: ObservableObject {
    /// The files that the person opened.
    @Published private(set) var opened: OpenedFiles?
    /// How many choices of files are being copied into the outbox now.
    @Published private(set) var copying = 0
    /// The files (Files.id) whose notification was pressed before the list of
    /// what waits was there.
    private var pressed: Data?

    /// The lots that a screen has or had, by their names.
    private var handed: [String: Outbox.Lot] = [:]
    /// The lots that the app makes itself, until a screen has them.
    private var own: Set<String> = []
    private let screens: ScreenStore
    private let outbox: Outbox
    /// Runs when the files that wait here are others.
    private let waits: ([Data]) -> Void
    private var waiting: [Data]?

    private typealias Name = Screens.FL
    private var files: SharedScreen? { screens.screens[Name.name] }
    private var send: SharedScreen? { screens.screens[Screens.SF.name] }

    init(_ screens: ScreenStore, outbox: Outbox = .shared, waits: @escaping ([Data]) -> Void) {
        (self.screens, self.outbox, self.waits) = (screens, outbox, waits)
    }

    /// The app is in front: FL is open from now on, and the files that another
    /// app shared meanwhile ask for their device.
    func start(inGroup: Bool) async {
        // One that got no list, as before the first unlock, asks again. What
        // is on its way stays.
        if files == nil || files?.hasProblem == true && files?.files.going.isEmpty == true && opened == nil {
            await screens.open(Name.name)
        }
        if inGroup { await offer() }
    }

    /// Asks for the device of the next files that another app shared (SF1).
    private func offer() async {
        guard send == nil, let lot = outbox.lots().first(where: { handed[$0.id] == nil && !own.contains($0.id) }) else { return }
        handed[lot.id] = lot
        var open = Cbb_Api_V1_ScreenOpen()
        open.screen = Screens.SF.name
        (open.files.lot, open.files.parts) = (lot.id, lot.parts)
        await screens.open(open)
    }

    /// The files go to this device (SF2).
    func choose(_ button: String, _ with: Cbb_Api_V1_ScreenPress.OneOf_With?) async {
        await screens.press(button, on: Screens.SF.name, with: with)
    }

    /// The person leaves SF, and the files that go nowhere go (SF3).
    func leave() async {
        await screens.close(Screens.SF.name)
        sweep()
        await offer()
    }

    /// Sends what `add` puts into a new lot to the device with this hex ID
    /// (FL10), and returns once the files are copied. Throws when they
    /// cannot be read: then nothing goes.
    func send(to device: String, _ add: (Outbox.Draft) async throws -> Void) async throws {
        guard files?.can(Name.send) == true else { throw LiveGroup.Failure.unreachable }
        let lot = try await copy(add)
        var files = Cbb_Api_V1_ScreenFiles()
        (files.lot, files.parts, files.device) = (lot.id, lot.parts, Data(hex: device) ?? Data())
        Task {
            // At once, before another change of FL finds that no screen has it.
            handed[lot.id] = lot
            own.remove(lot.id)
            await screens.press(Name.send, on: Name.name, with: .files(files))
            sweep()
        }
    }

    /// What `add` chose, whole, for a paste; the caller removes it.
    func copy(_ add: (Outbox.Draft) async throws -> Void) async throws -> Outbox.Lot {
        copying += 1
        defer { copying -= 1 }
        let draft = try outbox.draft()
        own.insert(draft.id)
        do {
            try await add(draft)
            return try await Task.detached { try draft.finish() }.value
        } catch {
            own.remove(draft.id)
            throw error
        }
    }

    func remove(_ lot: Outbox.Lot) {
        outbox.remove(lot)
        own.remove(lot.id)
    }

    /// A press on the notification about files, which may come before FL
    /// knows them.
    func press(_ id: Data) async {
        pressed = id
        await openPressed()
    }

    private func openPressed() async {
        guard let id = pressed, files?.can(Name.open) == true, files?.files.came.contains(where: { $0.id == id }) == true else { return }
        pressed = nil
        await open(id)
    }

    /// Opens files that wait (FL1).
    func open(_ id: Data) async {
        guard opened == nil, var folder = try? OpenedFiles() else { return }
        var media = Cbb_Api_V1_ClipMedia()
        (media.copy, media.into) = (id, folder.into.path)
        await screens.press(Name.open, on: Name.name, with: .media(media))
        guard let now = files?.files, now.hasOpened, now.opened.id == id else { return folder.close() }
        folder.opened(now.opened.parts)
        opened = folder
    }

    /// The person is done with the open files, by this button of FL.
    func done(_ button: String) async { await screens.press(button, on: Name.name) }

    /// A screen changed.
    func changed(_ screen: SharedScreen) {
        switch screen.name {
        case Screens.SF.name:
            // FL shows them from now on.
            if screen.send.step == .goes { Task { await leave() } }
        case Name.name:
            if !screen.files.hasOpened { shut() }
            sweep()
            let now = screen.files.came.map(\.id)
            if screen.version > 1, now != waiting {
                waiting = now
                waits(now)
            }
            if pressed != nil { Task { await openPressed() } }
        default: break
        }
    }

    /// A defect of the logic closed the screens. The files stay in the outbox,
    /// and the app asks about them again.
    func broke() {
        shut()
        handed = [:]
    }

    private func shut() {
        opened?.close()
        opened = nil
    }

    /// Erases the lots that no screen has any more.
    private func sweep() {
        var kept = Set(files?.files.going.map(\.lot) ?? [])
        if let send { kept.insert(send.send.lot) }
        for (id, lot) in handed where !kept.contains(id) {
            outbox.remove(lot)
            handed[id] = nil
        }
    }
}
