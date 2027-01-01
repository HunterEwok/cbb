// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import CryptoKit
import Foundation

/// What the phone tells its watch, through WatchConnectivity: near the phone
/// the watch shows the group as the phone sees it (docs/apps.md, Apple
/// Watch). Never the clipboard.
struct WatchState: Codable, Equatable {
    struct Device: Codable, Equatable, Identifiable {
        var id: String
        var name: String
        /// An SF Symbol for its kind.
        var symbol: String
        var online: Bool
        /// What this watch may do to it by itself, by the actions' names:
        /// only from the watch's own engine.
        var can: [String]?
        /// What the phone does to it with its own rights when this watch
        /// asks, of nearActions: only while the watch keeps the
        /// password of the phone's group key.
        var near: [String]?
        /// The quick actions it has on, while it is connected.
        var actions: [String]?
        /// The name of the phone's collection it is in; nil in none.
        var collection: String?
        /// The watch's own phone, first, as every app lists the device it
        /// runs on; nil for the others.
        var phone: Bool?
        /// Its role, as the phone's card names it: "root" (the main
        /// device), "admin" or nil for a member.
        var role: String?
        /// An action waits for it, as the phone's app state says
        /// (docs/api.md, "Actions that wait").
        var waits: Bool?
        /// The waiting action's ID while it may be cancelled (DC20): only
        /// from the watch's own engine.
        var cancel: String?
    }

    /// The outcome of an action that did not go through (U8): "refused",
    /// "no_answer" or "cancel_refused", with the device's name. Only from
    /// the watch's own engine; the iPhone shows its own.
    struct Outcome: Codable, Equatable, Identifiable {
        var id: String
        var kind: String
        var device: String
    }

    /// What the phone does with its own key for its watch: every action
    /// of its card that needs no typing, so the watch does what its
    /// phone may, the main device's actions too.
    static let nearActions: Set<String> = [
        "make_admin", "take_admin", "mute", "unmute", "remove",
    ]

    /// The devices as the watch lists them: those in no collection, then
    /// each of the phone's collections in its order (docs/apps.md,
    /// "Collections and the order of the tiles"). The phone sends a
    /// collection's devices one after another.
    var sections: [(name: String?, devices: [Device])] {
        var out: [(name: String?, devices: [Device])] = [(nil, devices.filter { $0.collection == nil })]
        for d in devices {
            guard let c = d.collection else { continue }
            if out.count > 1, out[out.count - 1].name == c {
                out[out.count - 1].devices.append(d)
            } else {
                out.append((c, [d]))
            }
        }
        return out
    }

    /// Where sync over the internet stands, as the phone's Settings say it.
    enum Away: String, Codable {
        case off, connecting, connected
    }

    var hasGroup = false
    /// The group's ID; nil without a group. A watch in another group shows
    /// its own.
    var group: String?
    var devices: [Device] = []
    /// nil without a group.
    var away: Away?
    /// Whether sync is on on the phone; nil without a group.
    var sync: Bool?
    /// The outcomes of actions that did not go through, newest last.
    var outcomes: [Outcome]?
    /// Whether the phone shows error details (its Settings' switch): the
    /// watch shows them under its messages too.
    var details: Bool?
    /// The phone's theme, by its name in Tokens.themes.
    var theme = Tokens.themes[0].name
    /// Whether the phone shows the theme's dark colours; nil from a phone
    /// that did not say, which stands for dark.
    var dark: Bool?
    /// What stops the phone's exchange or a part of it, the first the worst,
    /// as codes: the watch says them in its own language.
    var why: [WhyReason]?

    /// How the exchange stands, as the phone's Home shows it.
    var connection: Connection {
        Connection(syncOff: sync == false, reasons: why ?? [], internet: away.map { $0 != .off })
    }

    /// Whether each device is online where the watch knows better than the
    /// phone's last word: the watch itself, own, always is; its phone is
    /// while the two reach each other ("Online" in docs/api.md).
    mutating func mark(own: String?, reachable: Bool) {
        for i in devices.indices {
            let online = devices[i].id == own || (devices[i].phone == true ? reachable : devices[i].online)
            if devices[i].online != online { devices[i].online = online }
        }
    }

    static let key = "state"
    /// The watch's own context for its phone: its device ID in the group,
    /// none in no group.
    static let deviceKey = "device"
    /// The message that turns the phone's sync over the internet on or off.
    static let awayKey = "away"
    /// The message that turns the phone's sync on or off.
    static let syncKey = "sync"
    /// The watch's ask for the state as it is now: the phone's last context
    /// may be from before the watch's app opened.
    static let refreshKey = "refresh"

    /// The phone's ask for the code the watch shows on Join a group, with
    /// the code the person scanned or typed, or none when they pressed Add
    /// Apple Watch: the watch answers with shownKey, its code, which it
    /// makes when it has none, or with refusedKey, why not.
    static let codeKey = "code", shownKey = "shown", refusedKey = "refused"
    /// Why the watch gives no code: it has no passcode or no wrist
    /// detection; it shows another code than the one the person read, so
    /// that was another watch's; or it is in a group. An invitation it
    /// takes only while its Join a group is open.
    static let notProtected = "not-protected", notThisWatch = "not-this-watch", hasGroupOfItsOwn = "in-group"
    static let notJoining = "not-joining"

    /// The watch's hello, every two seconds while it shows its code, with
    /// that code under shownKey: it wakes the iPhone's app and keeps the link
    /// awake, and the eight digits typed on the iPhone find the code.
    static let helloKey = "hello"

    /// The phone hands the watch, whose Join a group is open, an invitation
    /// that the person opened on the phone: it answers with doneKey once it
    /// shows it, or with refusedKey, why not.
    static let invitationKey = "invitation"

    /// Something broke on the watch (`transferUserInfo`, queued until the
    /// iPhone is in reach): `kind` panic or error, `name`, `details`,
    /// `model` and `build`. The iPhone files it as its own break and asks
    /// the person, as it does for itself (docs/api.md, "Bug reports").
    static let bugKey = "bug"

    /// The code a watch that is in no group shows: the line its engine gives
    /// for a new device whose connection the app carries
    /// (docs/bus-joining.md, "A watch").
    struct JoinCode: Equatable {
        static let prefix = "cbb://watch?"
        let text: String

        /// Nil when `text` is no watch's code.
        init?(_ text: String) {
            let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
            guard t.hasPrefix(Self.prefix), t.count > Self.prefix.count else { return nil }
            self.text = t
        }

        /// Eight digits of the text, which the watch shows under its QR code:
        /// typed into the paired iPhone's Add a device, they name the code
        /// that the watch's hello carries. They open nothing by themselves.
        var digits: String {
            let n = SHA256.hash(data: Data(text.utf8)).prefix(8).reduce(UInt64(0)) { $0 << 8 | UInt64($1) }
            return String(format: "%08llu", n % 100_000_000)
        }
    }

    /// The watch's ask, a Near, that its phone run one of nearActions with
    /// the phone's own key, opened by the password the watch keeps:
    /// the phone answers with doneKey or refusedKey, why not.
    static let nearKey = "near"

    struct Near: Codable, Equatable {
        /// One of nearActions.
        var action: String
        var device: String
        /// Higher than any the phone took from this watch before: the
        /// phone refuses an ask it saw, or an older one.
        var counter: UInt64
        /// The password of the phone's group key, which opens it
        /// for this action alone.
        var password: Data
    }

    /// The watch's ask, a Near with action addDevice and no device, that
    /// its phone add a device with its own key: the watch has no
    /// camera and cannot listen, so it shows the phone's code. The phone
    /// answers with windowKey, a Window, or refusedKey; it tells the name of
    /// the device that came with windowAskKey, and what that device says it is
    /// and where its key is, the numbers of the API's DeviceKind and
    /// KeyLevel, with windowKindKey and windowLevelKey; windowYesKey lets it
    /// in. It tells the end with windowEndKey, the name of the device that joined, or
    /// empty with refusedKey, why not. closeWindowKey gives it up.
    static let windowKey = "window", closeWindowKey = "close-window", windowEndKey = "window-end"
    static let windowAskKey = "window-ask", windowYesKey = "window-yes"
    static let windowKindKey = "window-kind", windowLevelKey = "window-level"
    static let addDevice = "add_device"

    struct Window: Codable, Equatable {
        var qr: String
    }

    /// The watch's ask, a Leave, that its phone remove it from the group:
    /// the watch cannot sign its own removal, so the phone does with its
    /// group key, opened by the password the watch sends where it
    /// keeps one, else by Face ID. The phone answers with doneKey or
    /// refusedKey; once done, the watch deletes the group and its key.
    static let leaveKey = "leave"

    struct Leave: Codable, Equatable {
        /// The watch's device ID in the group.
        var device: String
        /// Higher than any the phone took from this watch before.
        var counter: UInt64
        var password: Data?
    }

    /// The phone's ask, a Password, that the watch keep the password of the
    /// phone's group key; the watch answers with passwordKey, true, or
    /// refusedKey. forgetKey, true, asks the watch to forget it.
    static let passwordKey = "password", forgetKey = "forget"

    struct Password: Codable, Equatable {
        /// The group's ID: the watch forgets the password when the phone is
        /// in no group or in another one.
        var group: String
        var password: Data
    }

    static let doneKey = "done"

    var data: [String: Any] {
        (try? JSONEncoder().encode(self)).map { [Self.key: $0] } ?? [:]
    }

    init() {}

    init?(_ data: [String: Any]) {
        guard let d = data[Self.key] as? Data, let s = try? JSONDecoder().decode(Self.self, from: d) else { return nil }
        self = s
    }
}
