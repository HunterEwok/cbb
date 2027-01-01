// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// Keeps the phone on the network in the background while files are on
/// their way, for as long as iOS lets the app run: about half a minute.
@MainActor
final class FilesInBackground {
    /// Asks iOS for time, and gets what to do when it is over; returns what
    /// gives the rest of it back.
    typealias Ask = @MainActor (_ over: @escaping @MainActor () async -> Void) -> @MainActor () -> Void

    private let ask: Ask
    private let leave: @MainActor () async -> Void
    private var giveBack: (@MainActor () -> Void)?
    private var moves = false
    private var sendings = 0
    /// How often iOS ended the time before the files were there.
    private(set) var cutOffs = 0

    /// leave closes the phone's connections.
    init(ask: @escaping Ask = { over in
        let time = BackgroundTime(name: "files on their way", over: over)
        return { time.end() }
    }, leave: @escaping @MainActor () async -> Void) {
        (self.ask, self.leave) = (ask, leave)
    }

    /// The app stays on the network in the background for the files.
    var holds: Bool { giveBack != nil }

    /// The app went to the background. False when no files are on their way:
    /// it leaves the network at once then.
    func wentAway() -> Bool {
        guard moves || sendings > 0 else { return false }
        if giveBack == nil { giveBack = ask { [weak self] in await self?.cutOff() } }
        return true
    }

    /// The app is back.
    func cameBack() {
        giveBack?()
        giveBack = nil
    }

    /// The engine tells whether files are on their way, here or to another
    /// device.
    func moving(_ on: Bool) {
        moves = on
        ended()
    }

    /// Runs a sending, which waits until the other device has the files.
    func sending(_ work: () async throws -> Void) async throws {
        let before = cutOffs
        sendings += 1
        defer {
            sendings -= 1
            ended()
        }
        do { try await work() } catch where cutOffs != before {
            throw LiveGroup.FilesCutOff(underlying: error)
        }
    }

    /// The last files are there: the phone leaves the network now.
    private func ended() {
        guard !moves, sendings == 0, let back = giveBack else { return }
        giveBack = nil
        Task {
            await leave()
            back()
        }
    }

    /// iOS lets the app run no longer. The files stop, and those of another
    /// device go on when the phone is back.
    private func cutOff() async {
        guard let back = giveBack else { return }
        giveBack = nil
        cutOffs += 1
        await leave()
        back()
    }
}
