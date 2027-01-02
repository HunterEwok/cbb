// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CCbbScreens
import Foundation
import SwiftProtobuf

/// A screen of the shared logic, as the app draws it.
public typealias SharedScreen = Cbb_Api_V1_Screen

public extension SharedScreen {
    /// The button, where the screen has it.
    func button(_ name: String) -> Button? { buttons.first { $0.name == name } }
    func can(_ name: String) -> Bool { button(name)?.can == true }
    /// What the screen waits for, if it does.
    var waits: Wait.What? { hasWait ? wait.what : nil }
}

/// The shared logic of the screens (docs/screens.md) for an app of Apple's: it
/// gets what the person presses and what the engine says, sends the engine
/// what follows, and has the screens as they stand. The phone's engine is in
/// the app, the Mac's in the service; `send` is the way to it.
@MainActor
public final class ScreenLogic {
    /// Sends the engine an operation and gives its answer.
    public typealias Send = @Sendable (ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result?

    /// The open screens, by their names.
    public private(set) var screens: [String: SharedScreen] = [:]
    /// Runs after a screen changed, with its name.
    public var changed: (String) -> Void = { _ in }
    /// Runs after a defect of the logic, which closed every screen: the app
    /// says so (docs/screens.md, "A defect of the logic").
    public var broke: (ApiFailure) -> Void = { _ in }

    /// The C function: an input goes in, an output comes out.
    public typealias Take = (Cbb_Api_V1_ScreenInput) -> Cbb_Api_V1_ScreenOutput

    private let logic: Take
    private let send: Send
    private let log: (String) -> Void

    /// `log` gets every problem that a screen shows, and every defect, with its
    /// cause. `take` is another function than the library's only in the tests.
    public init(log: @escaping (String) -> Void, take: Take? = nil, send: @escaping Send) {
        (self.log, self.send) = (log, send)
        logic = take ?? Self.library()
    }

    /// The library's function, with no screen open.
    public static func library() -> Take {
        let library = Library()
        return { library.take($0) }
    }

    public func open(_ open: Cbb_Api_V1_ScreenOpen) async {
        screens[open.screen] = nil
        await take { $0.open = open }
    }

    /// Hands the press of a button on, and returns once the engine answered all
    /// that followed from it: what a confirmation opened is needed until then.
    public func press(_ button: String, on screen: String,
                      with: Cbb_Api_V1_ScreenPress.OneOf_With? = nil) async {
        guard let shown = screens[screen] else { return }
        await take {
            ($0.press.screen, $0.press.version, $0.press.button) = (screen, shown.version, button)
            $0.press.with = with
        }
    }

    /// The person left the screen.
    public func close(_ screen: String) async {
        screens[screen] = nil
        await take { $0.close.screen = screen }
    }

    /// An event of the engine, in the order they came.
    public func event(_ event: ApiEvent) {
        switch event.event {
        case .process?, .stateChanged?, .clipFilesArrived?, .clipFilesMoving?: later { $0.event = event }
        default: break
        }
    }

    /// The service stopped, and runs again. What the app knows of its state
    /// goes in before the second.
    public func engineGone() { later { $0.engineGone = .init() } }
    public func engineBack() { later { $0.engineBack = .init() } }

    /// Takes the input at once, and sends what follows in its own time.
    private func later(_ fill: (inout Cbb_Api_V1_ScreenInput) -> Void) {
        let requests = given(fill)
        guard !requests.isEmpty else { return }
        Task { await ask(requests) }
    }

    private func take(_ fill: (inout Cbb_Api_V1_ScreenInput) -> Void) async {
        await ask(given(fill))
    }

    private func ask(_ requests: [ApiRequest]) async {
        for request in requests {
            guard let op = request.op else { continue }
            var answer = ApiResponse()
            do {
                answer.result = try await send(op)
            } catch let failure as ApiFailure {
                answer.error = failure.error
            } catch {
                // The way to the engine, not the engine.
                answer.error = ApiFailure(code: "host/unreachable", kind: .failed, message: "CBB did not answer. Try again.",
                                          details: String(reflecting: error)).error
            }
            answer.id = request.id
            await take { $0.answer = answer }
        }
    }

    private func given(_ fill: (inout Cbb_Api_V1_ScreenInput) -> Void) -> [ApiRequest] {
        var input = Cbb_Api_V1_ScreenInput()
        fill(&input)
        let output = logic(input)
        if output.hasBug {
            let bug = ApiFailure(output.bug)
            log("the screens: \(bug)")
            let open = screens.keys
            screens = [:]
            open.forEach(changed)
            broke(bug)
        }
        for screen in output.screens {
            let known = screens[screen.name].map(Self.problems) ?? [:]
            for (lot, problem) in Self.problems(screen).sorted(by: { $0.key < $1.key }) where known[lot] != problem {
                log("\(screen.name): \(ApiFailure(problem))")
            }
            screens[screen.name] = screen
            changed(screen.name)
        }
        return output.requests
    }

    /// What the screen shows as not done: of its last step, at 0, and of each lot
    /// of files that did not go, at its number.
    private static func problems(_ screen: SharedScreen) -> [UInt64: Cbb_Api_V1_Error] {
        var problems = [UInt64: Cbb_Api_V1_Error]()
        for lot in screen.files.going where lot.hasProblem { problems[lot.number] = lot.problem }
        if screen.hasProblem { problems[0] = screen.problem }
        return problems
    }
}

/// The C functions. Their bytes may have a key, so none stay.
private final class Library {
    private let handle = cbb_screens_new()

    deinit { cbb_screens_free(handle) }

    func take(_ input: Cbb_Api_V1_ScreenInput) -> Cbb_Api_V1_ScreenOutput {
        do {
            var bytes: [UInt8] = try input.serializedBytes()
            var count = 0
            let output = bytes.withUnsafeMutableBufferPointer { cbb_screens_take(handle, $0.baseAddress, $0.count, &count) }
            defer { cbb_screens_done(output, count) }
            return try Cbb_Api_V1_ScreenOutput(serializedBytes: [UInt8](UnsafeBufferPointer(start: output, count: count)))
        } catch {
            var output = Cbb_Api_V1_ScreenOutput()
            output.bug = ApiFailure(code: "screens/bytes", message: "The screens' bytes do not read.", details: String(reflecting: error)).error
            return output
        }
    }
}
