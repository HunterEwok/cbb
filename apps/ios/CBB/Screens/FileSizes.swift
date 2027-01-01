// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import SwiftUI

/// How large the files may be that this device sends or takes at once, in
/// Settings. The iPhone app and the Mac app share this file.
struct FileSizesSection: View {
    /// Reads the engine's settings, after it took the change.
    let settings: (Cbb_Api_V1_SettingsSet?) async throws -> Cbb_Api_V1_Settings
    let describe: (any Error) -> String
    @Environment(\.palette) private var palette
    @State private var now: Cbb_Api_V1_Settings?
    @State private var problem: String?

    /// In bytes: 25 MB to 1 GB, the most that goes at once.
    static let sizes: [UInt64] = [25, 50, 100, 250, 500, 1024].map { $0 << 20 }

    var body: some View {
        Section {
            picker(Text("On the local network"), now?.maxCopy, "max-copy") { $0.maxCopy = $1 }
            picker(Text("Over the internet"), now?.maxCopyAway, "max-copy-away") { $0.maxCopyAway = $1 }
        } header: {
            Text("Size of files")
        } footer: {
            VStack(alignment: .leading, spacing: 4) {
                if let problem { Text(verbatim: problem).foregroundStyle(palette.danger) }
                Text("The most that this device sends or takes at once, all files together.")
            }
        }
        .task { await ask(nil) }
    }

    private func picker(_ title: Text, _ value: UInt64?, _ name: String, _ set: @escaping (inout Cbb_Api_V1_SettingsSet, UInt64) -> Void) -> some View {
        Picker(selection: Binding(get: { value ?? 0 }, set: { new in
            var change = Cbb_Api_V1_SettingsSet()
            set(&change, new)
            Task { await ask(change) }
        })) {
            // One that the command line set may be none of these.
            ForEach(Set(Self.sizes + [value ?? 0]).sorted(), id: \.self) { n in
                Text(verbatim: n == 0 ? "…" : Int64(clamping: n).formatted(.byteCount(style: .binary))).tag(n)
            }
        } label: { title }
            .disabled(value == nil)
            .accessibilityIdentifier(name)
    }

    private func ask(_ change: Cbb_Api_V1_SettingsSet?) async {
        do { (now, problem) = (try await settings(change), nil) } catch { problem = describe(error) }
    }
}
