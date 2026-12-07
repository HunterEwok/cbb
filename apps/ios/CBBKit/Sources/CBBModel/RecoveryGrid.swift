// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// The recovery key typed as the sheet shows it (docs/scenario.md, MV1):
/// four rows of four groups of four characters. A group that is full
/// moves the typing to the next, letters become capitals, and a key pasted
/// as one line into any group spreads over all of them, with spaces, line
/// breaks or none. The core reads the text (core/src/sheet.rs); the grid
/// only lays it out.
public struct RecoveryGrid: Equatable, Sendable {
    public static let rows = 4
    public static let groupsPerRow = 4
    public static let groupLength = 4
    public static let groups = rows * groupsPerRow
    public static let length = groups * groupLength

    /// The groups, row by row; each holds up to groupLength characters.
    public private(set) var cells: [String]

    public init() { cells = Array(repeating: "", count: Self.groups) }

    /// A text as the grid would hold it: capitals, and nothing between the
    /// characters (spaces, hyphens and line breaks dropped).
    public static func clean(_ text: String) -> String {
        String(text.uppercased().unicodeScalars.filter { CharacterSet.alphanumerics.contains($0) && $0.isASCII }.map(Character.init))
    }

    /// Takes what the person typed or pasted into group `index`, and gives
    /// the group the typing goes on in.
    @discardableResult
    public mutating func take(_ text: String, at index: Int) -> Int {
        guard cells.indices.contains(index) else { return index }
        let clean = Self.clean(text)
        if clean.count > Self.groupLength {
            // A pasted key: the whole of it from the first group, or what
            // is left of it from this one.
            let start = clean.count >= Self.length ? 0 : index
            var rest = Substring(clean)
            var i = start
            while i < Self.groups, !rest.isEmpty {
                cells[i] = String(rest.prefix(Self.groupLength))
                rest = rest.dropFirst(Self.groupLength)
                i += 1
            }
            return min(i, Self.groups - 1)
        }
        cells[index] = clean
        return clean.count == Self.groupLength && index + 1 < Self.groups ? index + 1 : index
    }

    /// Whether every group is full.
    public var isComplete: Bool { cells.allSatisfy { $0.count == Self.groupLength } }

    /// Whether nothing is typed.
    public var isEmpty: Bool { cells.allSatisfy(\.isEmpty) }

    /// The text as on the sheet: the groups of a row with spaces between,
    /// the rows on lines of their own.
    public var text: String {
        stride(from: 0, to: Self.groups, by: Self.groupsPerRow)
            .map { cells[$0..<($0 + Self.groupsPerRow)].joined(separator: " ") }
            .joined(separator: "\n")
    }
}

#if canImport(SwiftUI)
import SwiftUI

/// The recovery key's grid of fields, the same on the iPhone, the iPad and
/// the Mac: sixteen groups of four characters in four rows.
public struct RecoveryKeyField: View {
    @Binding private var grid: RecoveryGrid
    @FocusState private var focus: Int?

    public init(_ grid: Binding<RecoveryGrid>) { _grid = grid }

    public var body: some View {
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
#endif
