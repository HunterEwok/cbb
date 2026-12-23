// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation

/// What the phone tells its watch, through WatchConnectivity: the watch has
/// no network of its own for an ordinary app, so it shows the group as the
/// phone sees it (docs/apps.md, Apple Watch). Never the clipboard.
struct WatchState: Codable, Equatable {
    struct Device: Codable, Equatable, Identifiable {
        var id: String
        var name: String
        /// An SF Symbol for its kind.
        var symbol: String
        var online: Bool
        /// What this watch may do to it with its own key, by the actions'
        /// names (watchActions): only while the watch is an admin (D-140).
        var can: [String]?
        /// What the phone does to it with its own rights when this watch
        /// asks, of nearActions (D-145): only while the watch keeps the
        /// password of the phone's root or admin key.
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
        /// One of the group's hubs.
        var hub: Bool?
        /// It is frozen.
        var frozen: Bool?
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

    /// What a watch that is an admin signs with its own key, of the
    /// actions the phone's card offers (the app API's Device.actions):
    /// with the grants of an admin phone and never the main device's, so
    /// no admin made or taken and nothing thawed (D-140). The phone opens
    /// the engine's process watch_sign for each; the engine refuses what
    /// the watch's rights do not allow.
    static let watchActions: Set<String> = ["make_hub", "mute", "unmute", "freeze", "remove"]

    /// What the phone does with its own key for its watch (D-145):
    /// every action of its card that needs no typing, so the watch does
    /// what its phone may, the main device's actions too.
    static let nearActions: Set<String> = [
        "make_hub", "stop_hub", "make_admin", "take_admin", "freeze", "thaw", "mute", "unmute", "remove",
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
        case off, atHome, connecting, connected, waiting
    }

    var hasGroup = false
    /// The group's tag; nil without a group. A watch added to another
    /// group, or whose phone left its group, forgets its key.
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
    /// none before the root added it.
    static let deviceKey = "device"
    /// The message that turns the phone's sync over the internet on or off.
    static let awayKey = "away"
    /// The message that turns the phone's sync on or off.
    static let syncKey = "sync"
    /// The watch's ask for the state as it is now: the phone's last context
    /// may be from before the watch's app opened.
    static let refreshKey = "refresh"

    /// The root phone's ask that the watch make its key (docs/protocol.md,
    /// section 10); the watch answers with requestKey, a
    /// KeyRequest, or refusedKey, why it made none.
    static let certifyKey = "certify", requestKey = "request", refusedKey = "refused"
    /// The root's answer once the watch is in the group: an Admission.
    static let admittedKey = "admitted"
    /// The root phone's ask, with the watch's device ID, that a watch whose
    /// admin key the root took back make a new one under the same ID
    /// (D-144); the watch answers as to certifyKey, and refuses an ID that
    /// is not its own.
    static let renewKey = "renew"
    /// Why a watch makes no key: no passcode or no wrist detection, or no
    /// Secure Enclave.
    static let notProtected = "not-protected", noSecureEnclave = "no-secure-enclave"

    /// The nonce of the code the watch shows on its Join a group screen,
    /// sent with certifyKey by the iPhone that scanned it: the watch makes a
    /// key only while it shows that code, and refuses with notThisWatch
    /// otherwise, which tells the iPhone it scanned another watch than its
    /// own (D-155).
    static let codeKey = "code", notThisWatch = "not-this-watch"

    /// The watch's hello, every two seconds while it shows its code: it
    /// wakes the iPhone's app and keeps the link awake while the iPhone
    /// scans the code and asks for the key.
    static let helloKey = "hello"
    /// Beside the hello: the code the watch shows, so that its six digits
    /// typed on the iPhone find it.
    static let shownKey = "shown"

    /// Something broke on the watch (`transferUserInfo`, queued until the
    /// iPhone is in reach): `kind` panic or error, `name`, `details`,
    /// `model` and `build`. The iPhone files it as its own break and asks
    /// the person, as it does for itself (docs/api.md, "Bug reports").
    static let bugKey = "bug"

    /// The code a watch that is in no group shows (D-155):
    /// cbb://watch?n=NAME&c=NONCE, the nonce 16 random bytes in hex. A watch
    /// has no window to dial: the iPhone it is paired with scans the code on
    /// its Add a device screen and adds it over WatchConnectivity.
    struct JoinCode: Equatable {
        static let prefix = "cbb://watch?"
        var name: String
        var nonce: String

        init(name: String, nonce: String) {
            self.name = name
            self.nonce = nonce
        }

        /// Reads a scanned text; nil when it is no watch's code.
        init?(_ text: String) {
            let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
            guard t.hasPrefix(Self.prefix), let items = URLComponents(string: t)?.queryItems,
                  let c = items.first(where: { $0.name == "c" })?.value,
                  c.count == 32, c.allSatisfy(\.isHexDigit) else { return nil }
            self.init(name: items.first(where: { $0.name == "n" })?.value ?? "", nonce: c.lowercased())
        }

        /// Six digits from the nonce, which the watch shows under its QR
        /// code: typed into the paired iPhone's Add a device, they name the
        /// code the watch's hello carries (JN).
        var digits: String {
            let n = nonce.prefix(8).reduce(UInt64(0)) { $0 << 4 | UInt64($1.hexDigitValue ?? 0) }
            return String(format: "%06llu", n % 1_000_000)
        }

        /// The code's text, for the QR code.
        var text: String {
            var c = URLComponents()
            c.queryItems = [URLQueryItem(name: "n", value: name), URLQueryItem(name: "c", value: nonce)]
            return Self.prefix + (c.percentEncodedQuery ?? "")
        }
    }

    /// The key a watch made for the group.
    struct KeyRequest: Codable, Equatable {
        /// The device ID the watch picked for itself.
        var device: String
        var name: String
        /// Its SubjectPublicKeyInfo, DER.
        var key: Data
        /// The member key the watch made for its own network (D-146),
        /// SubjectPublicKeyInfo, DER: the group knows the watch by it, so
        /// the root's answer names the device ID it makes, not device. Nil
        /// from a watch app before it, and when renewing.
        var member: Data?
    }

    /// The watch's ask that its phone run one of watchActions with the
    /// watch's key (D-140): the phone answers with needKey, a Need, with
    /// doneKey, true, or with refusedKey, why not.
    static let signKey = "sign"
    /// The watch's signature over the message of a Need, a Signature: the
    /// phone answers as to signKey, with the next Need while the action
    /// needs more.
    static let signatureKey = "signature"
    /// The watch's ask, a Near, that its phone run one of nearActions with
    /// the phone's own key, opened by the password the watch keeps (D-145):
    /// the phone answers with doneKey or refusedKey, why not.
    static let nearKey = "near"

    struct Near: Codable, Equatable {
        /// One of nearActions.
        var action: String
        var device: String
        /// Higher than any the phone took from this watch before: the
        /// phone refuses an ask it saw, or an older one.
        var counter: UInt64
        /// The password of the phone's root or admin key, which opens it
        /// for this action alone.
        var password: Data
    }

    /// The watch's ask, a Near with action addDevice and no device, that
    /// its phone open a window with its own key (D-155): the watch has no
    /// camera and cannot listen, so it shows the window's QR code and digits
    /// while the phone keeps the window open. The phone answers with
    /// windowKey, a Window, once it is open, or refusedKey; closeWindowKey
    /// closes it; the phone tells the end with windowEndKey, the name of
    /// the device that joined, or empty with refusedKey, why not.
    static let windowKey = "window", closeWindowKey = "close-window", windowEndKey = "window-end"
    static let addDevice = "add_device"

    struct Window: Codable, Equatable {
        var qr: String
        var digits: String
    }

    /// The watch's ask, a Leave, that its phone remove it from the group:
    /// the watch cannot sign its own removal, so the phone does with its
    /// root or admin key, opened by the password the watch sends where it
    /// keeps one, else by Face ID. The phone answers with doneKey or
    /// refusedKey; once done, the watch deletes its keys.
    static let leaveKey = "leave"

    struct Leave: Codable, Equatable {
        /// The watch's device ID in the group.
        var device: String
        /// Higher than any the phone took from this watch before.
        var counter: UInt64
        var password: Data?
    }

    /// The phone's ask, a Password, that the watch keep the password of the
    /// phone's root or admin key (D-145); the watch answers with
    /// passwordKey, true, or refusedKey. forgetKey, true, asks the watch to
    /// forget it.
    static let passwordKey = "password", forgetKey = "forget"

    struct Password: Codable, Equatable {
        /// The group's ID: the watch forgets the password when the phone is
        /// in no group or in another one.
        var group: String
        var password: Data
    }

    static let needKey = "need", doneKey = "done"

    struct Sign: Codable, Equatable {
        /// One of watchActions.
        var action: String
        var device: String
        /// The watch's device ID and its key, the SEC1 point, which the
        /// engine finds in the records as the watch's admin key.
        var watch: String
        var key: Data
    }

    /// A message the engine needs the watch's key to sign, which the watch
    /// does not sign yet (docs/bus.md, "Not built").
    struct Need: Codable, Equatable {
        var message: Data
    }

    struct Signature: Codable, Equatable {
        /// ECDSA with SHA-256 over the Need's message, DER.
        var signature: Data
    }

    /// What the root gave the watch: its device ID in the group with that
    /// tag.
    struct Admission: Codable, Equatable {
        var device: String
        var group: String
        /// The KeyRequest's device this answers, when the group knows the
        /// watch by another ID, its member key's.
        var request: String?
    }

    var data: [String: Any] {
        (try? JSONEncoder().encode(self)).map { [Self.key: $0] } ?? [:]
    }

    init() {}

    init?(_ data: [String: Any]) {
        guard let d = data[Self.key] as? Data, let s = try? JSONDecoder().decode(Self.self, from: d) else { return nil }
        self = s
    }
}
