// SPDX-License-Identifier: AGPL-3.0-only

import Foundation

/// The service's JSON requests on its control socket (internal/control): a
/// JSON header line, then a payload of its len bytes. The app takes remote
/// pastes there (PasteTarget), as cbb-helper does; everything else goes
/// through the engine in the service (ServiceEngine).
enum Control {
    static let maxHeader = 64 << 10
    static let maxPayload = 1 << 20 + 64

    struct Header: Codable, Equatable {
        var op: String
        var kind: String?
        var len: Int?
        var error: String?
        var detail: String?
        /// The causes of the service's own error, for the error details.
        var details: String?
        var done: Bool?
        var name: String?
        /// Remote paste (internal/control): the target a watcher offers,
        /// that it holds no clipboard, the order of injects, how to put the
        /// text in, Enter after it, and that a target refused.
        var inject: String?
        var pasteOnly: Bool?
        var seq: UInt64?
        var method: String?
        var enter: Bool?
        var refused: Bool?
        /// With refused, in an injected answer: the word of the catalogue
        /// the refusal is (cbb_core::refusal), which the sender says in
        /// its language; nil when none fits.
        var why: String?
        /// A watch request: the app pastes images, files and formatted
        /// text too. paste-media: the copy of a remote paste, and its
        /// answers' parts.
        var images: Bool?
        var files: Bool?
        var html: Bool?
        var value: String?
        var part: Part?
        /// send-media: the device that gets the files, by its ID or name; in
        /// the request, that the app wants to hear how far they are, and in
        /// the answers until the last, how far.
        var device: String?
        var moved: Moved?

        enum CodingKeys: String, CodingKey {
            case op, kind, len, error, detail, details, done, name, inject, seq, method, enter, refused, why
            case images, files, html, value, part, device, moved
            case pasteOnly = "paste_only"
        }

        init(op: String, name: String? = nil) {
            self.op = op
            self.name = name
        }
    }

    /// A part of a copy of images or files, as paste-media sends it.
    struct Part: Codable, Equatable {
        var type: String?
        var path: String?
        var dir: Bool?
        var size: Int64?
    }

    /// How much of the files a device has.
    struct Moved: Codable, Equatable {
        var done: UInt64 = 0
        var total: UInt64 = 0
    }

    /// Why a request failed: the summary for the user, and what lies
    /// underneath, which the app shows with error details on.
    enum Failure: Error, Equatable {
        case notRunning(String)
        case denied
        case refused(String, detail: String?)
        case broken(String)
    }

    /// A message as the socket carries it.
    static func encode(_ header: Header, payload: Data = Data()) throws -> Data {
        guard payload.count <= maxPayload else { throw Failure.broken("the text is larger than 1 MiB") }
        var h = header
        h.len = payload.count
        var data = try envelope(JSONEncoder().encode(h))
        guard data.count <= maxHeader else { throw Failure.broken("header too long") }
        data.append(UInt8(ascii: "\n"))
        data.append(payload)
        return data
    }

    /// The fields of an answer that stand beside its ok, not in it.
    static let answerFields = ["error", "detail", "details", "why", "done", "len", "seq"]
    /// The fields of a request or a message that stand beside its args.
    static let requestFields = ["len", "seq"]

    /// The header flat as Header encodes it, put as it goes on the wire: a
    /// request or a watcher's message as {"op", "args", "len", "seq"}, an
    /// answer as {"ok", "len", "seq", "done"} or {"error", "detail", "why",
    /// "seq", "done"}, the
    /// envelope of cbb_member_call (docs/core-api.md, "Operations").
    static func envelope(_ flat: Data) throws -> Data {
        guard var fields = try JSONSerialization.jsonObject(with: flat) as? [String: Any] else {
            throw Failure.broken("bad header")
        }
        let op = fields.removeValue(forKey: "op") as? String ?? ""
        var out: [String: Any] = [:]
        if op.isEmpty || op == "reply" {
            for k in answerFields { if let v = fields.removeValue(forKey: k) { out[k] = v } }
            if out["error"] == nil { out["ok"] = fields }
        } else {
            for k in requestFields { if let v = fields.removeValue(forKey: k) { out[k] = v } }
            out["op"] = op
            out["args"] = fields
        }
        return try JSONSerialization.data(withJSONObject: out, options: [.sortedKeys, .withoutEscapingSlashes])
    }

    /// The header flat, for Header to decode, that the envelope line carries.
    static func unwrapEnvelope(_ line: Data) throws -> Data {
        guard let outer = try JSONSerialization.jsonObject(with: line) as? [String: Any] else {
            throw Failure.broken("bad header: not an object")
        }
        var fields: [String: Any]
        if let op = outer["op"] {
            fields = outer["args"] as? [String: Any] ?? [:]
            fields["op"] = op
        } else {
            fields = outer["ok"] as? [String: Any] ?? [:]
            fields["op"] = "reply"
        }
        for k in answerFields { if let v = outer[k] { fields[k] = v } }
        return try JSONSerialization.data(withJSONObject: fields)
    }

    /// The first message in data, and how many bytes it took; nil while
    /// data holds only a part of it.
    static func decode(_ data: Data) throws -> (Header, Data, Int)? {
        guard let newline = data.firstIndex(of: UInt8(ascii: "\n")) else {
            if data.count > maxHeader { throw Failure.broken("header too long") }
            return nil
        }
        let header: Header
        do {
            header = try JSONDecoder().decode(Header.self, from: unwrapEnvelope(Data(data[data.startIndex..<newline])))
        } catch {
            throw Failure.broken("bad header: \(error)")
        }
        let len = header.len ?? 0
        guard len >= 0, len <= maxPayload else { throw Failure.broken("bad payload length \(len)") }
        let start = data.index(after: newline)
        guard data.distance(from: start, to: data.endIndex) >= len else { return nil }
        let end = data.index(start, offsetBy: len)
        return (header, Data(data[start..<end]), data.distance(from: data.startIndex, to: end))
    }
}

/// The service's control socket: the engine's frames and the JSON requests
/// both go there, each on its own connection.
struct ControlClient {
    var path = ProcessInfo.processInfo.environment["CBB_SOCKET"] ?? "/Library/Application Support/cbb/control.sock"

    /// A connection to the socket, whose reads and writes give up after
    /// timeout seconds, or never with 0.
    func connect(timeout seconds: Int) throws -> Int32 {
        let fd = socket(AF_UNIX, SOCK_STREAM, 0)
        guard fd >= 0 else { throw Control.Failure.broken("socket: \(String(cString: strerror(errno)))") }
        var ok = false
        defer { if !ok { close(fd) } }
        var timeout = timeval(tv_sec: seconds, tv_usec: 0)
        setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size))
        setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size))
        setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, [Int32(1)], socklen_t(MemoryLayout<Int32>.size))

        var addr = sockaddr_un()
        addr.sun_family = sa_family_t(AF_UNIX)
        let bytes = Array(path.utf8)
        guard bytes.count < MemoryLayout.size(ofValue: addr.sun_path) else { throw Control.Failure.broken("socket path too long: \(path)") }
        withUnsafeMutableBytes(of: &addr.sun_path) { raw in
            raw.copyBytes(from: bytes)
            raw[bytes.count] = 0
        }
        addr.sun_len = UInt8(MemoryLayout<sockaddr_un>.size)
        let connected = withUnsafePointer(to: &addr) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { Darwin.connect(fd, $0, socklen_t(MemoryLayout<sockaddr_un>.size)) }
        }
        if connected != 0 {
            let e = errno
            if e == EACCES || e == EPERM { throw Control.Failure.denied }
            throw Control.Failure.notRunning("\(path): \(String(cString: strerror(e)))")
        }
        ok = true
        return fd
    }

    static func send(_ fd: Int32, _ out: Data) throws {
        try out.withUnsafeBytes { raw in
            var sent = 0
            while sent < raw.count {
                let n = Darwin.write(fd, raw.baseAddress! + sent, raw.count - sent)
                guard n > 0 else { throw Control.Failure.broken("write: \(String(cString: strerror(errno)))") }
                sent += n
            }
        }
    }

    /// The next message on fd; data keeps what came after it for the next
    /// call. Nil when the service closed the connection.
    static func receive(_ fd: Int32, into data: inout Data) throws -> (Control.Header, Data)? {
        var chunk = [UInt8](repeating: 0, count: 16 << 10)
        while true {
            if let (answer, body, used) = try Control.decode(data) {
                data.removeFirst(used)
                return (answer, body)
            }
            let n = Darwin.read(fd, &chunk, chunk.count)
            if n == 0 { return nil }
            if n < 0 { throw Control.Failure.broken("read: \(String(cString: strerror(errno)))") }
            data.append(contentsOf: chunk[0..<n])
        }
    }
}
