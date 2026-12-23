// SPDX-License-Identifier: AGPL-3.0-only

import Foundation

/// Push to the phone whose app is closed: the token goes to the core, which
/// registers it with the group (docs/bus.md, "Not built": the core answers
/// `engine/not_written`).
public enum Push {
    /// The platforms as the env registry numbers them; the core checks each.
    public enum Env {
        public static let apns: UInt64 = 1
        public static let apnsSandbox: UInt64 = 2
    }

    /// Registers this phone's token with the group; throws
    /// `Engine.Failure` with the core's code.
    public static func register(_ engine: Engine, token: Data, env: UInt64) throws {
        var r = Cbb_Api_V1_HostPushRegistration()
        r.env = UInt32(clamping: env)
        r.token = token
        try engine.call(.hostPushRegistration(r))
    }
}
