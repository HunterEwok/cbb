// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// The names of a copy's files (docs/protocol.md, section 1), checked as
/// Go's package clip does: the app makes the names of the files the user
/// shares ones every system takes before they go to the engine.
public enum Media {
    public static let maxPath = 16 << 10
    public static let maxName = 765

    /// Whether path is names joined by "/", each one checkName takes, at
    /// most maxPath bytes as a receiver writes it (savePath).
    public static func checkPath(_ path: String) -> Bool {
        // Split on the byte "/": a "/" that a combining mark follows is one
        // Character for Swift but still a separator.
        !path.isEmpty && path.utf8.count <= maxPath && savePath(path).utf8.count <= maxPath
            && path.utf8.split(separator: 0x2F, omittingEmptySubsequences: false).allSatisfy { checkName(String(decoding: $0, as: UTF8.self)) }
    }

    /// Whether a name of a path is one every system can hold, as Go's
    /// clip.CheckName decides: 1 to 765 bytes, as a receiver writes it too
    /// (saveName), not "." or "..", no control
    /// characters, separators or characters Windows does not allow, no dot
    /// or space at the end, no name Windows reserves.
    public static func checkName(_ name: String) -> Bool {
        let n = name.utf8.count
        guard n > 0, n <= maxName, saveName(name).utf8.count <= maxName, name != ".", name != ".." else { return false }
        if name.unicodeScalars.contains(where: { "/\\:*?\"<>|".unicodeScalars.contains($0) || $0.value < 0x20 || (0x7f...0x9f).contains($0.value) }) {
            return false
        }
        if name.hasSuffix(".") || name.hasSuffix(" ") { return false }
        return !reserved(name)
    }

    /// Whether name, before its first dot, is a device name of Windows
    /// that a manifest may not hold: CON, PRN, AUX, NUL, COM1 to COM9 and
    /// LPT1 to LPT9, in any case of ASCII letters, as Go's clip.reserved.
    static func reserved(_ name: String) -> Bool {
        let base = upperASCII(baseBytes(name))
        if [Array("CON".utf8), Array("PRN".utf8), Array("AUX".utf8), Array("NUL".utf8)].contains(base) { return true }
        return base.count == 4 && (base.starts(with: "COM".utf8) || base.starts(with: "LPT".utf8)) && (0x31...0x39).contains(base[3])
    }

    /// Whether name is a device name of Windows, as Go's clip.device:
    /// before its first dot, and without the spaces that end that part, one
    /// of CON, PRN, AUX, NUL, CONIN$, CONOUT$, or COM or LPT followed by one
    /// digit 0 to 9 or one of the superscripts ¹, ² and ³, in any case of
    /// ASCII letters.
    static func device(_ name: String) -> Bool {
        var base = upperASCII(baseBytes(name))
        while base.last == 0x20 { base.removeLast() }
        if ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].map({ Array($0.utf8) }).contains(base) { return true }
        guard base.starts(with: "COM".utf8) || base.starts(with: "LPT".utf8) else { return false }
        let n = Array(base.dropFirst(3))
        return (n.count == 1 && (0x30...0x39).contains(n[0])) || ["\u{B9}", "\u{B2}", "\u{B3}"].map({ Array($0.utf8) }).contains(n)
    }

    /// The name under which a receiver writes a name that checkName took,
    /// as Go's clip.SaveName: a device name of Windows gets "_" after its
    /// base, the part before its first dot, and any other name stays as it
    /// is.
    public static func saveName(_ name: String) -> String {
        device(name) ? withUnderscore(name) : name
    }

    /// saveName for each name of a path, as Go's clip.SavePath; split on
    /// the byte "/", as checkPath splits.
    public static func savePath(_ path: String) -> String {
        path.utf8.split(separator: 0x2F, omittingEmptySubsequences: false)
            .map { saveName(String(decoding: $0, as: UTF8.self)) }.joined(separator: "/")
    }

    /// The bytes of name before its first dot, the byte ".": a dot that a
    /// combining mark follows is one Character for Swift but still a dot.
    private static func baseBytes(_ name: String) -> [UInt8] {
        Array(name.utf8.prefix { $0 != 0x2E })
    }

    private static func upperASCII(_ b: [UInt8]) -> [UInt8] {
        b.map { (0x61...0x7A).contains($0) ? $0 - 0x20 : $0 }
    }

    /// Puts "_" after a name's base: CON.txt becomes CON_.txt, as Windows
    /// reserves the base with any extension.
    private static func withUnderscore(_ name: String) -> String {
        let b = Array(name.utf8)
        let base = baseBytes(name)
        let out: [UInt8] = base + [0x5F] + Array(b[base.count...])
        return String(decoding: out, as: UTF8.self)
    }

    /// A name that checkName takes, made of one a system gave, as Go's
    /// clip.CleanName: the characters it does not allow become "_", a
    /// device name of Windows gets "_" after its base and one that ends in
    /// a dot or a space gets "_" after it.
    public static func cleanName(_ given: String) -> String {
        var scalars = String.UnicodeScalarView()
        for u in given.unicodeScalars {
            let bad = u.value < 0x20 || (0x7f...0x9f).contains(u.value) || "/\\:*?\"<>|".unicodeScalars.contains(u)
            scalars.append(bad ? "_" : u)
        }
        // What fixName adds can take the name past maxName, so the name
        // loses characters at its end until the fixed name fits.
        while true {
            let name = String(scalars)
            if name.isEmpty || name == "." || name == ".." { return "_" }
            let fixed = fixName(name)
            if fixed.utf8.count <= maxName { return fixed }
            scalars.removeLast()
        }
    }

    /// The names of files the user shared, side by side without folders:
    /// each made one every system takes (cleanName), and a name taken
    /// already, in any case, given " (2)" and so on before its extension.
    public static func names(_ given: [String]) -> [String] {
        var taken = Set<String>()
        return given.map { free($0, taken: &taken) }
    }

    /// One of those names, beside the ones taken before it.
    static func free(_ given: String, taken: inout Set<String>) -> String {
        let clean = cleanName(given)
        var name = clean
        var n = 2
        while !taken.insert(name.lowercased()).inserted {
            let dot = clean.lastIndex(of: ".").flatMap { $0 > clean.startIndex ? $0 : nil } ?? clean.endIndex
            name = cleanName(String(clean[..<dot]) + " (\(n))" + String(clean[dot...]))
            n += 1
        }
        return name
    }

    /// Gives a device name of Windows "_" after its base and one that ends
    /// in a dot or a space "_" after it.
    private static func fixName(_ given: String) -> String {
        var name = given
        if device(name) { name = withUnderscore(name) }
        if name.hasSuffix(".") || name.hasSuffix(" ") { name += "_" }
        return name
    }
}
