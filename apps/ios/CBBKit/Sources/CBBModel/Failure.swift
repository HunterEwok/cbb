// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI

/// An error answer of an engine: `error` carries its code, kind, message
/// and details (docs/api.md, "Errors and logs"). The app shows `message`,
/// and the rest under it in debug mode; the log always gets all of it.
public struct ApiFailure: Error, CustomStringConvertible, Equatable {
    public let error: ApiError

    public init(_ error: ApiError) { self.error = error }

    public init(code: String, kind: ApiError.Kind = .bug, message: String, details: String = "") {
        var e = ApiError()
        (e.code, e.kind, e.message, e.details) = (code, kind, message, details)
        error = e
    }

    public var code: String { error.code }
    public var message: String { error.message }

    public var description: String {
        error.details.isEmpty ? "engine: \(error.code): \(error.message)" : "engine: \(error.code): \(error.message): \(error.details)"
    }
}

/// The engine's answer is not the one asked for.
public struct ApiMismatch: Error, CustomStringConvertible {
    public let what: String
    public init(_ what: String) { self.what = what }
    public var description: String { "the engine's answer to \(what) does not match the request" }
}
