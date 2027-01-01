// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import Foundation
import Security

/// The app API's engine in the service (docs/api.md, "The engine in the
/// service"): encoded Requests in frames on the control socket, one
/// connection a request. The service takes them only from CBB's own
/// programs; an operation that changes the group needs the person's yes
/// first, which macOS asks with its own prompt (`host.admin.confirm`).
final class ServiceEngine: @unchecked Sendable {
    private let socket: ControlClient
    private let lock = NSLock()
    private var lastID: UInt64 = 0

    init(socket: ControlClient = ControlClient()) {
        self.socket = socket
    }

    /// The person closed the system's prompt.
    struct Cancelled: Error {}

    /// Sends `op` and returns the answer's result, after the system's prompt
    /// where the service asks for one; an error answer throws ApiFailure.
    @discardableResult
    func call(_ op: ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result? {
        try await Task.detached(priority: .userInitiated) { try self.callNow(op) }.value
    }

    /// Sends `op` and returns what `pick` takes from the answer; an answer
    /// it takes nothing from throws ApiMismatch naming `what`.
    func ask<T>(_ op: ApiRequest.OneOf_Op, _ what: String, _ pick: @escaping @Sendable (ApiResponse.OneOf_Result) -> T?) async throws -> T {
        guard let r = try await call(op), let v = pick(r) else { throw ApiMismatch(what) }
        return v
    }

    /// The operations that only read: they never need the person's yes.
    static func reads(_ op: ApiRequest.OneOf_Op) -> Bool {
        switch op {
        case .engineHello, .engineStatus, .engineBug, .devicesList, .devicesView, .devicesWhy, .groupSnapshot,
             .groupNotices, .awayStatus, .clipCurrent, .clipFiles, .actionsList, .processNext, .processReadInvite, .processClose,
             .hostAdminConfirm, .stateWatch, .stateGet, .settingsGet:
            true
        default:
            false
        }
    }

    private func callNow(_ op: ApiRequest.OneOf_Op) throws -> ApiResponse.OneOf_Result? {
        var request = ApiRequest()
        request.op = op
        // The authorization stays until the answer came, so that the
        // service finds it.
        var auth: AuthorizationRef?
        defer { if let auth { AuthorizationFree(auth, []) } }
        if !Self.reads(op) {
            var c = Cbb_Api_V1_HostAdminConfirm()
            c.request = try request.serializedData()
            guard case let .hostAdminConfirm(how)? = try exchange(.hostAdminConfirm(c), auth: "") else {
                throw ApiMismatch("host.admin.confirm")
            }
            switch how.answer {
            case "none", "kept":
                break
            case "authorize":
                let (ref, form) = try Self.authorize(right: how.right, prompt: how.prompt)
                auth = ref
                request.auth = form
            default:
                throw ApiFailure(code: "engine/bug", message: "The service asks for a confirmation this app does not know.", details: how.answer)
            }
        }
        do {
            return try exchange(request, timeout: Self.patience(op))
        } catch let e as ApiFailure where e.code == "owner/declined" {
            // The question of the security chip, which the service asks.
            throw Cancelled()
        }
    }

    /// How many seconds an answer to op may take, 0 for as long as it
    /// takes: a read answers at once, but process.next waits for the
    /// process, and what changes the group may wait for another device.
    static func patience(_ op: ApiRequest.OneOf_Op) -> Int {
        if case .processNext = op { return 0 }
        return reads(op) ? 10 : 0
    }

    private func exchange(_ op: ApiRequest.OneOf_Op, auth: String) throws -> ApiResponse.OneOf_Result? {
        var r = ApiRequest()
        r.op = op
        r.auth = auth
        return try exchange(r, timeout: 0)
    }

    /// One request and its answer, on a connection of its own.
    private func exchange(_ request: ApiRequest, timeout: Int) throws -> ApiResponse.OneOf_Result? {
        var r = request
        r.api = 1
        r.id = nextID()
        let fd = try socket.connect(timeout: timeout)
        defer { close(fd) }
        try ControlClient.send(fd, ApiFrames.frame(r.serializedData()))
        var buffer = Data()
        var chunk = [UInt8](repeating: 0, count: 16 << 10)
        while true {
            if let body = try ApiFrames.take(&buffer) {
                let answer = try ApiResponse(serializedBytes: body)
                if case let .error(e)? = answer.result { throw ApiFailure(e) }
                return answer.result
            }
            let n = read(fd, &chunk, chunk.count)
            if n == 0 { throw Control.Failure.broken("the service closed the connection") }
            if n < 0 { throw Control.Failure.broken("read: \(String(cString: strerror(errno)))") }
            buffer.append(contentsOf: chunk[0..<n])
        }
    }

    /// The service's events on a connection of their own (events.subscribe),
    /// each handed to `take` off the main thread; `connected` runs each time
    /// the stream begins, and `lost` each time it ends; it begins again a
    /// moment after the service went. Runs until the app quits.
    func events(connected: @escaping @Sendable () -> Void, lost: @escaping @Sendable () -> Void,
                take: @escaping @Sendable (ApiEvent) -> Void) {
        Thread.detachNewThread { [self] in
            var pause: UInt32 = 1
            while true {
                do {
                    try stream(connected: connected, lost: lost, take: take)
                    pause = 1
                } catch {
                    // The service restarts or is not installed yet: the
                    // stream begins again, less often while it stays away.
                }
                sleep(pause)
                pause = min(pause * 2, 30)
            }
        }
    }

    private func stream(connected: @Sendable () -> Void, lost: @Sendable () -> Void, take: @Sendable (ApiEvent) -> Void) throws {
        var r = ApiRequest()
        r.api = 1
        r.id = nextID()
        r.op = .eventsSubscribe(.init())
        let fd = try socket.connect(timeout: 0)
        defer { close(fd) }
        try ControlClient.send(fd, ApiFrames.frame(r.serializedData()))
        var buffer = Data()
        var chunk = [UInt8](repeating: 0, count: 64 << 10)
        var answered = false
        defer { if answered { lost() } }
        while true {
            while let body = try ApiFrames.take(&buffer) {
                if !answered {
                    let answer = try ApiResponse(serializedBytes: body)
                    if case let .error(e)? = answer.result { throw ApiFailure(e) }
                    answered = true
                    connected()
                } else {
                    take(try ApiEvent(serializedBytes: body))
                }
            }
            let n = read(fd, &chunk, chunk.count)
            if n == 0 { throw Control.Failure.broken("the service closed the connection") }
            if n < 0 { throw Control.Failure.broken("read: \(String(cString: strerror(errno)))") }
            buffer.append(contentsOf: chunk[0..<n])
        }
    }

    private func nextID() -> UInt64 {
        lock.lock()
        defer { lock.unlock() }
        lastID += 1
        return lastID
    }

    /// An authorization that holds `right`, asked for with macOS's prompt
    /// (showing `prompt` when given), and its external form in base64, which
    /// the service checks (member/src/confirm.rs).
    static func authorize(right: String, prompt: String) throws -> (AuthorizationRef, String) {
        var ref: AuthorizationRef?
        var st = AuthorizationCreate(nil, nil, [], &ref)
        guard st == errAuthorizationSuccess, let ref else { throw failure(st, "AuthorizationCreate") }
        var ok = false
        defer { if !ok { AuthorizationFree(ref, []) } }
        st = right.withCString { name -> OSStatus in
            var item = AuthorizationItem(name: name, valueLength: 0, value: nil, flags: 0)
            return withUnsafeMutablePointer(to: &item) { items -> OSStatus in
                var rights = AuthorizationRights(count: 1, items: items)
                let flags: AuthorizationFlags = [.interactionAllowed, .extendRights]
                guard !prompt.isEmpty else { return AuthorizationCopyRights(ref, &rights, nil, flags, nil) }
                var text = Array(prompt.utf8)
                return kAuthorizationEnvironmentPrompt.withCString { key -> OSStatus in
                    text.withUnsafeMutableBytes { bytes -> OSStatus in
                        var shown = AuthorizationItem(name: key, valueLength: bytes.count, value: bytes.baseAddress, flags: 0)
                        return withUnsafeMutablePointer(to: &shown) { envItems -> OSStatus in
                            var env = AuthorizationEnvironment(count: 1, items: envItems)
                            return AuthorizationCopyRights(ref, &rights, &env, flags, nil)
                        }
                    }
                }
            }
        }
        guard st == errAuthorizationSuccess else { throw failure(st, "AuthorizationCopyRights") }
        var form = AuthorizationExternalForm()
        st = AuthorizationMakeExternalForm(ref, &form)
        guard st == errAuthorizationSuccess else { throw failure(st, "AuthorizationMakeExternalForm") }
        let bytes = withUnsafeBytes(of: &form.bytes) { Data($0) }
        ok = true
        return (ref, bytes.base64EncodedString())
    }

    private static func failure(_ st: OSStatus, _ what: String) -> Error {
        if st == errAuthorizationCanceled { return Cancelled() }
        return ApiFailure(code: "host/authorize", kind: .refused, message: "macOS did not confirm it.", details: "\(what): \(st)")
    }
}
