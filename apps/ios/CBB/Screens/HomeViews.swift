// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// The two switches of Home (docs/scenario.md, HM): the globe for sync over the
/// internet, the power symbol for CBB on this device. While CBB is off the
/// globe waits, pale, and keeps its position. The iPhone app and the Mac app
/// share this file.
struct SyncSwitches: View {
    let screen: SharedScreen
    let press: (String) -> Void
    @Environment(\.palette) private var palette

    private typealias Name = Screens.HM

    var body: some View {
        HStack(spacing: 10) {
            RoundSwitch(kind: .internet, on: screen.home.internet, ink: palette.accent, ground: palette.soft) { press($0 ? Name.internetOn : Name.internetOff) }
                .disabled(!screen.can(Name.internetOn) && !screen.can(Name.internetOff))
                .help(Text("Sync with your devices over the internet when they are not on the local network"))
                .accessibilityIdentifier(screen.home.internet ? Name.internetOff : Name.internetOn)
            RoundSwitch(kind: .power, on: screen.home.on, ink: palette.accent, ground: palette.soft) { press($0 ? Name.on : Name.off) }
                .disabled(!screen.can(Name.on) && !screen.can(Name.off))
                .help(Text(verbatim: "CBB"))
                .accessibilityIdentifier(screen.button(Name.on) == nil ? Name.off : Name.on)
        }
        .fixedSize()
    }

    /// CBB is off here, and until when.
    static func offTitle(until: Date?, _ bundle: Bundle) -> String {
        guard let until = MuteTime.until(until) else { return String(localized: "Sync off", bundle: bundle) }
        return String(localized: "Sync off until \(until)", bundle: bundle)
    }
}

/// The question before this device syncs over the internet for the first time
/// (HM8), over whatever screen asked for it.
struct InternetQuestion: ViewModifier {
    @ObservedObject var screens: ScreenStore
    @State private var shown = false

    private typealias Name = Screens.HM

    private var asks: Bool { screens.screens[Name.name]?.home.asks == true }

    func body(content: Content) -> some View {
        content.onChange(of: asks, initial: true) { shown = asks }.alert(Self.title, isPresented: $shown) {
            Button { Task { await screens.press(Name.agree, on: Name.name) } } label: { Text("Turn on") }
                .accessibilityIdentifier(Name.agree)
            Button(role: .cancel) { Task { await screens.press(Name.decline, on: Name.name) } } label: { Text("Cancel") }
                .accessibilityIdentifier(Name.decline)
        } message: {
            Self.message
        }
    }

    static let title = Text("Turn sync over the internet on?")
    static let message = Text("When this device is not on the local network, it syncs through the group's server, encrypted end to end.")
}

extension Connection {
    /// The mark of the screen HM; a screen that is not there yet says nothing.
    init(_ screen: SharedScreen?) {
        self = switch screen?.home.mark {
        case .local: .local
        case .off: .off
        case .trouble: .trouble
        default: .good
        }
    }
}

/// HM and NT are open for as long as this device is in a group. What the
/// person said in them once the app keeps, since the logic has no disk.
extension ScreenStore {
    static let agreedKey = "InternetConsented", closedKey = "ClosedNotices"

    /// Opens those of the two that are not, or closes both.
    func stay(inGroup: Bool, _ defaults: UserDefaults = .standard) async {
        for name in [Screens.HM.name, Screens.NT.name] {
            guard inGroup else {
                if screens[name] != nil { await close(name) }
                continue
            }
            // A defect that comes back each time leaves it closed.
            guard screens[name] == nil, !opening.contains(name), defects < 10 else { continue }
            var it = Cbb_Api_V1_ScreenOpen()
            it.screen = name
            it.agreed = defaults.bool(forKey: Self.agreedKey)
            it.closed = defaults.string(forKey: Self.closedKey)?.split(separator: "\n").map(String.init) ?? []
            await open(it)
        }
    }

    /// Keeps what the person said once.
    func keep(_ screen: SharedScreen, _ defaults: UserDefaults = .standard) {
        switch screen.content {
        case let .home(home) where home.agreed: defaults.set(true, forKey: Self.agreedKey)
        case let .notices(notices): defaults.set(notices.closed.joined(separator: "\n"), forKey: Self.closedKey)
        default: break
        }
    }

    /// Mutes the device with this ID in hex from its tile, for `forMS`
    /// milliseconds, 0 for until it is unmuted, or unmutes it (HM11).
    func mute(_ id: String, _ on: Bool, forMS: Int64 = 0) async {
        var mute = Cbb_Api_V1_ScreenPress.Mute()
        (mute.device, mute.on, mute.forMs) = (Data(hex: id) ?? Data(), on, UInt64(max(0, forMS)))
        await press(Screens.HM.mute, on: Screens.HM.name, with: .mute(mute))
    }
}
