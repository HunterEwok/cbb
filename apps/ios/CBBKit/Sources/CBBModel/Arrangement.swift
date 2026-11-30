// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import Foundation

/// The device tiles as the engine answers devices.view and devices.arrange
/// (docs/apps.md, "What the member shows"; docs/api.md): the member keeps
/// the user's order and collections (`cbb_core::arrange`), and the apps only
/// draw them and send the user's changes. Devices are named by their IDs in
/// hex; the phone and the Mac app share it.
public enum Arrangement {
    /// A collection's name has at most so many bytes.
    public static let maxName = 64

    /// A named collection of devices, one level only, by their IDs.
    public struct Collection: Codable, Equatable, Hashable, Sendable {
        public var id: String
        public var name: String
        public var devices: [String]

        public init(id: String, name: String, devices: [String]) {
            (self.id, self.name, self.devices) = (id, name, devices)
        }
    }

    /// A device or a collection, as a change names it.
    public enum Ref: Equatable, Hashable, Sendable {
        case device(String)
        case collection(String)

        var tile: Cbb_Api_V1_Tile {
            var t = Cbb_Api_V1_Tile()
            switch self {
            case let .device(d): t.device = Data(hex: d) ?? Data()
            case let .collection(id):
                var c = Cbb_Api_V1_Collection()
                c.id = id
                t.collection = c
            }
            return t
        }
    }

    /// A change the user makes, which the member applies and keeps.
    public enum Op: Equatable, Sendable {
        /// item before before, or at the end of its level.
        case move(Ref, before: Ref?)
        case into(device: String, collection: String)
        case out(device: String)
        case new(name: String, devices: [String])
        case rename(collection: String, name: String)
        case ungroup(collection: String)
        case reset

        /// The change as devices.arrange takes it.
        public var request: Cbb_Api_V1_DevicesArrange {
            func id(_ s: String) -> Data { Data(hex: s) ?? Data() }
            var r = Cbb_Api_V1_DevicesArrange()
            switch self {
            case let .move(item, before):
                var m = Cbb_Api_V1_DevicesArrange.Move()
                m.item = item.tile
                if let before { m.before = before.tile }
                r.move = m
            case let .into(device, collection):
                var m = Cbb_Api_V1_DevicesArrange.Into()
                (m.device, m.collection) = (id(device), collection)
                r.into = m
            case let .out(device):
                var m = Cbb_Api_V1_DevicesArrange.Out()
                m.device = id(device)
                r.out = m
            case let .new(name, devices):
                var m = Cbb_Api_V1_DevicesArrange.New()
                (m.name, m.devices) = (name, devices.map(id))
                r.new = m
            case let .rename(collection, name):
                var m = Cbb_Api_V1_DevicesArrange.Rename()
                (m.collection, m.name) = (collection, name)
                r.rename = m
            case let .ungroup(collection):
                var m = Cbb_Api_V1_DevicesArrange.Ungroup()
                m.collection = collection
                r.ungroup = m
            case .reset:
                r.reset = Cbb_Api_V1_DevicesArrange.Reset()
            }
            return r
        }
    }

    /// A tile of the member's view: a device, or a collection of devices,
    /// each D as the app's devices list holds it.
    public enum Tile<D: Sendable>: Sendable {
        case device(D)
        case collection(id: String, name: String, devices: [D])
    }

    /// The member's answer to view and arrange.
    public struct View<D: Sendable>: Sendable {
        public var tiles: [Tile<D>]
        /// How many other devices are online, out of how many.
        public var online: Int
        public var others: Int
        /// The user changed the order, which `reset` undoes.
        public var custom: Bool
        /// Why this device does not sync (docs/apps.md, "Why it does not
        /// sync"), the reason that stops the most first; empty when
        /// everything syncs.
        public var warnings: [WhyReason]

        public init(tiles: [Tile<D>] = [], online: Int = 0, others: Int = 0, custom: Bool = false,
                    warnings: [WhyReason] = []) {
            (self.tiles, self.online, self.others, self.custom, self.warnings) = (tiles, online, others, custom, warnings)
        }

        /// The engine's view, each device as `device` finds it by its ID in
        /// hex; a device it does not find is left out.
        public init(_ v: Cbb_Api_V1_DevicesViewResult, device: (String) -> D?) {
            let tiles: [Tile<D>] = v.tiles.compactMap { t in
                switch t.tile {
                case let .device(d)?: device(d.hex).map { .device($0) }
                case let .collection(c)?: .collection(id: c.id, name: c.name, devices: c.devices.compactMap { device($0.hex) })
                case nil: nil
                }
            }
            self.init(tiles: tiles, online: Int(v.online), others: Int(v.others), custom: v.custom,
                      warnings: v.warnings.map(WhyReason.init))
        }

        /// Every device of the tiles, in their order.
        public var devices: [D] {
            tiles.flatMap { t -> [D] in
                switch t {
                case .device(let d): [d]
                case .collection(_, _, let ds): ds
                }
            }
        }
    }
}
