// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import SwiftUI

/// The recovery key's grid of fields, the same on the iPhone, the iPad and
/// the Mac: sixteen groups of four characters in four rows.
struct RecoveryKeyField: View {
    @Binding private var grid: RecoveryGrid
    @FocusState private var focus: Int?

    init(_ grid: Binding<RecoveryGrid>) { _grid = grid }

    var body: some View {
        Grid(horizontalSpacing: 6, verticalSpacing: 6) {
            ForEach(0..<RecoveryGrid.rows, id: \.self) { row in
                GridRow {
                    ForEach(0..<RecoveryGrid.groupsPerRow, id: \.self) { column in
                        cell(row * RecoveryGrid.groupsPerRow + column)
                    }
                }
            }
        }
    }

    private func cell(_ i: Int) -> some View {
        TextField(text: Binding(get: { grid.cells[i] }, set: { typed in
            let next = grid.take(typed, at: i)
            if next != i { focus = next }
        })) { Text(verbatim: "") }
            .font(.body.monospaced())
            .multilineTextAlignment(.center)
            .autocorrectionDisabled()
            #if os(iOS)
            .textInputAutocapitalization(.characters)
            .keyboardType(.asciiCapable)
            #endif
            #if !os(watchOS)
            .textFieldStyle(.roundedBorder)
            #endif
            .focused($focus, equals: i)
    }
}
