// SPDX-License-Identifier: AGPL-3.0-only

import Foundation

/// Push to the phone whose app is closed (docs/core-api.md, "Push"): the
/// engine's host.push operations (docs/api.md). The app draws the keys and
/// makes each group's registration; the notification extension opens what
/// arrives, through an engine of no group (`Engine.tools`). No number of
/// the format lives here: the core answers them.
public enum Push {
    /// A new push key and slot (one per group) and send key (one per
    /// token, for every group).
    public struct Keys: Codable, Equatable {
        public var key: Data
        public var sendKey: Data
        public var slot: Data

        enum CodingKeys: String, CodingKey {
            case key, slot
            case sendKey = "send_key"
        }
    }

    public static func newKeys(_ engine: Engine) throws -> Keys {
        let k = try engine.ask(.hostPushKey(.init()), "host.push.key") { if case let .hostPushKey(k) = $0 { k } else { nil } }
        return Keys(key: k.key, sendKey: k.sendKey, slot: k.slot)
    }

    /// What the core knows of a platform.
    public struct Limits: Decodable, Equatable {
        public var known: Bool
        public var body: Int?
        public var token: Int?
        public var kinds: UInt64?
    }

    public static func limits(_ engine: Engine, env: UInt64) throws -> Limits {
        var r = Cbb_Api_V1_HostPushLimits()
        r.env = UInt32(clamping: env)
        let l = try engine.ask(.hostPushLimits(r), "host.push.limits") { if case let .hostPushLimits(l) = $0 { l } else { nil } }
        return Limits(known: l.known, body: Int(l.body), token: Int(l.token), kinds: UInt64(l.kinds))
    }

    /// The platforms as the env registry numbers them; the core checks each.
    public enum Env {
        public static let apns: UInt64 = 1
        public static let apnsSandbox: UInt64 = 2
    }

    /// The kinds a phone asks for, as bits.
    public struct Kinds: OptionSet, Codable, Hashable {
        public let rawValue: UInt64
        public init(rawValue: UInt64) { self.rawValue = rawValue }
        public static let copies = Kinds(rawValue: 1)
        public static let events = Kinds(rawValue: 2)
    }

    /// A registration made: the frame of message `push` for the group's
    /// members, the number it carries and the highest number given so far,
    /// which the app saves first, and with push on the send key's hint,
    /// which the push service puts beside each challenge.
    public struct Registration: Codable, Equatable {
        public var frame: Data
        public var seq: UInt64
        public var highest: UInt64
        public var keyHint: Data?

        enum CodingKeys: String, CodingKey {
            case frame, seq, highest
            case keyHint = "key_hint"
        }
    }

    /// Makes the registration for one group: its slot, the group's face for
    /// the push service (the `group` of its hubs credential), and the last
    /// challenge the push service sent to the token, if any. `restart` is
    /// set once after a member's `push-renew` said the number was ahead.
    /// With `kinds` empty push is off and the rest is not read.
    public static func registration(_ engine: Engine, highestSeq: UInt64?, restart: Bool = false, now: Date = Date(),
                                    kinds: Kinds, env: UInt64?, token: Data?, key: Data?, sendKey: Data?, slot: Data?,
                                    face: Data?, challenge: Data? = nil) throws -> Registration {
        let on = !kinds.isEmpty
        var r = Cbb_Api_V1_HostPushRegistration()
        r.nowMs = ms(now)
        r.highestSeq = highestSeq ?? 0
        r.restart = restart
        r.kinds = UInt32(clamping: kinds.rawValue)
        if on {
            r.env = UInt32(clamping: env ?? 0)
            r.key = key ?? Data()
            r.sendKey = sendKey ?? Data()
            r.slot = slot ?? Data()
            r.face = face ?? Data()
            r.challenge = challenge ?? Data()
            if let token { r.token = token }
        }
        let a = try engine.ask(.hostPushRegistration(r), "host.push.registration") {
            if case let .hostPushRegistration(a) = $0 { a } else { nil }
        }
        guard !a.frame.isEmpty else { throw Engine.Mismatch("host.push.registration: no frame") }
        return Registration(frame: a.frame, seq: a.seq, highest: a.highest, keyHint: a.keyHint.isEmpty ? nil : a.keyHint)
    }

    /// A push key with the registration number it was sent with.
    public struct KeyAndSeq: Codable, Equatable {
        public var key: Data
        public var seq: UInt64
        public init(key: Data, seq: UInt64) {
            self.key = key
            self.seq = seq
        }
    }

    /// A device the app last saved, as `push_open` checks an origin.
    public struct Origin: Codable, Equatable {
        public var key: Data
        public var rights: UInt64
        public var frozen: Bool
        public init(key: Data, rights: UInt64, frozen: Bool = false) {
            self.key = key
            self.rights = rights
            self.frozen = frozen
        }

        public init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: CodingKeys.self)
            key = try c.decode(Data.self, forKey: .key)
            rights = try c.decode(UInt64.self, forKey: .rights)
            frozen = try c.decodeIfPresent(Bool.self, forKey: .frozen) ?? false
        }

        enum CodingKeys: String, CodingKey { case key, rights, frozen }
    }

    /// One of the phone's copy-opening secrets.
    public struct Sealing: Codable, Equatable {
        public var epoch: UInt64
        public var secret: Data
        public init(epoch: UInt64, secret: Data) {
            self.epoch = epoch
            self.secret = secret
        }
    }

    /// What a body said. Only `copy` states a fact; the rest is shown as
    /// "open the app".
    public struct Opened: Decodable, Equatable {
        public var kind: String
        public var keyIndex: Int
        public var id: Data?
        public var origin: Data?
        public var type: String?
        public var secret: Bool?
        public var ttlMS: UInt64?
        public var text: String?
        public var event: UInt64?
        public var device: Data?
        public var timeMS: UInt64?

        public init(kind: String, keyIndex: Int) {
            self.kind = kind
            self.keyIndex = keyIndex
        }

        enum CodingKeys: String, CodingKey {
            case kind, id, origin, type, secret, text, event, device
            case keyIndex = "key_index"
            case ttlMS = "ttl_ms"
            case timeMS = "time_ms"
        }
    }

    /// The group as the extension sees it when a body arrives.
    public struct Context: Codable, Equatable {
        public var keys: [KeyAndSeq]
        public var me: Data
        public var origins: [Origin]
        public var sealing: [Sealing]
        public var tooOld: Bool
        public var halted: Bool
        public var hintsOnly: Bool
        public var windowMS: UInt64?

        public init(keys: [KeyAndSeq], me: Data, origins: [Origin] = [], sealing: [Sealing] = [], tooOld: Bool = false,
                    halted: Bool = false, hintsOnly: Bool = false, windowMS: UInt64? = nil) {
            self.keys = keys
            self.me = me
            self.origins = origins
            self.sealing = sealing
            self.tooOld = tooOld
            self.halted = halted
            self.hintsOnly = hintsOnly
            self.windowMS = windowMS
        }
    }

    /// Opens a body with the group's keys; throws `Engine.Failure`
    /// (`core/refused`) when none opens it.
    public static func open(_ engine: Engine, _ body: Data, in c: Context, now: Date = Date()) throws -> Opened {
        var o = Cbb_Api_V1_HostPushOpen()
        o.keys = c.keys.map { k in
            var x = Cbb_Api_V1_HostPushOpen.Key()
            (x.key, x.seq) = (k.key, k.seq)
            return x
        }
        o.body = body
        o.me = c.me
        o.origins = c.origins.map { k in
            var x = Cbb_Api_V1_HostPushOpen.Origin()
            (x.key, x.rights, x.frozen) = (k.key, k.rights, k.frozen)
            return x
        }
        o.sealing = c.sealing.map { k in
            var x = Cbb_Api_V1_HostPushOpen.Sealing()
            (x.epoch, x.secret) = (k.epoch, k.secret)
            return x
        }
        o.tooOld = c.tooOld
        o.halted = c.halted
        o.hintsOnly = c.hintsOnly
        o.nowMs = ms(now)
        o.windowMs = c.windowMS ?? 0
        let a = try engine.ask(.hostPushOpen(o), "host.push.open") { if case let .hostPushOpen(a) = $0 { a } else { nil } }
        func orNil(_ d: Data) -> Data? { d.isEmpty ? nil : d }
        var r = Opened(kind: "hint", keyIndex: Int(a.keyIndex))
        switch a.kind {
        case let .copy(x)?:
            r.kind = "copy"
            (r.id, r.origin, r.type, r.secret, r.ttlMS, r.text) = (orNil(x.id), orNil(x.origin), x.type, x.secret, x.ttlMs, x.text)
        case let .waits(x)?:
            r.kind = "waits"
            (r.id, r.origin) = (orNil(x.id), orNil(x.origin))
        case let .event(x)?:
            r.kind = "event"
            (r.id, r.event, r.device, r.timeMS) = (orNil(x.id), x.event, orNil(x.device), x.timeMs)
        case .hint?, nil:
            break
        }
        return r
    }

    static func ms(_ d: Date) -> UInt64 { UInt64(max(0, d.timeIntervalSince1970 * 1000)) }
}
