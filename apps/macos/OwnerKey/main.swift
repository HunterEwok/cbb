// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

func fail(_ line: String) -> Never {
    FileHandle.standardError.write(Data("cbb-owner-key: \(line)\n".utf8))
    exit(2)
}

func serve(_ chip: some OwnerChip) {
    do {
        try OwnerKeyProgram(chip, requests: .standardInput, answers: .standardOutput) { exit(0) }.run()
    } catch {
        fail((error as? OwnerKeyFrames.Broken)?.why ?? "\(error)")
    }
}

// The agent that went away ends the program by its closed pipe, not by a signal.
signal(SIGPIPE, SIG_IGN)
switch CommandLine.arguments.dropFirst() {
case []:
    let system = ProcessInfo.processInfo.operatingSystemVersionString
    let none = NoOwnerChip(ChipCause(type: "cbb", code: 0, message: "macOS 26 or newer makes such keys, this is \(system)"))
    #if compiler(>=6.2) && os(macOS)
    if #available(macOS 26.0, *) { serve(SecureEnclaveOwnerChip()) } else { serve(none) }
    #else
    serve(none)
    #endif
case ["version"]:
    print("cbb-owner-key \(version)")
default:
    fail("no arguments, or version")
}
