// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation
@testable import CBBKit

/// One engine of no group (Engine.tools) for the tests of the process, on a
/// folder of its own.
enum Tools {
    static let engine: Engine = {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-kit-tools-\(UUID().uuidString)", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        do {
            return try Engine.tools(dir: dir)
        } catch {
            fatalError("the tools engine did not open: \(error)")
        }
    }()
}
