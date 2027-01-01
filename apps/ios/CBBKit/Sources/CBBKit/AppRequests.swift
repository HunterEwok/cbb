// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
#if canImport(Security)
import Security
#endif

/// The engine's requests to the server of the group, which the app sends with
/// the system's HTTP where the engine has no sockets, as on a watch
/// (docs/mailbox-client.md, "Over the app"). The engine makes each request,
/// says whether the server is the right one and how long an answer may take;
/// this hands it what comes, and decides nothing.
///
/// The system chooses the network: on a watch the one of its iPhone while that
/// is near, else Wi-Fi, and the cellular one when there is no other.
public final class AppRequests: NSObject, @unchecked Sendable {
    /// Asks this device's engine. It may take seconds when nobody reads what
    /// came before, and the system then reads no faster.
    public typealias Call = @Sendable (ApiRequest.OneOf_Op) throws -> Void

    private struct Open {
        let task: URLSessionTask
        var sent = false, head = false
        /// The engine took the server.
        var right = false
    }

    private let call: Call, log: @Sendable (String) -> Void
    private let protocols: [AnyClass]?
    /// What the system says comes here, one after another.
    private let queue: OperationQueue
    private let lock = NSLock()
    private var session: URLSession?
    private var open: [UInt64: Open] = [:]
    /// The engine's numbers of the tasks, by session and task.
    private var numbers: [ObjectIdentifier: UInt64] = [:]

    /// `protocols` stand for the network in the tests.
    public init(call: @escaping Call, log: @escaping @Sendable (String) -> Void, protocols: [AnyClass]? = nil) {
        (self.call, self.log, self.protocols) = (call, log, protocols)
        queue = OperationQueue()
        queue.maxConcurrentOperationCount = 1
        queue.qualityOfService = .userInitiated
        super.init()
    }

    /// How many requests are under way.
    public var count: Int { lock.withLock { open.count } }

    /// Takes the engine's event `host_request`.
    public func event(_ e: Cbb_Api_V1_HostRequest) {
        switch e.does {
        case let .send(s)?: send(e.request, s)
        case .over?: lock.withLock { open[e.request]?.task }?.cancel()
        case nil: break
        }
    }

    /// Another network: what begins now goes over a new connection, as the
    /// system may keep one of the former network that is dead. What is under
    /// way comes to its end where it began, if the engine lets it.
    public func moved() {
        lock.withLock { () -> URLSession? in
            defer { session = nil }
            return session
        }?.finishTasksAndInvalidate()
    }

    /// The engine is gone: everything ends.
    public func close() {
        lock.withLock { () -> URLSession? in
            defer { session = nil }
            return session
        }?.invalidateAndCancel()
        lock.withLock { open.values.map(\.task) }.forEach { $0.cancel() }
    }

    private func make() -> URLSession {
        let c = URLSessionConfiguration.ephemeral
        c.httpCookieStorage = nil
        c.httpShouldSetCookies = false
        c.urlCache = nil
        c.urlCredentialStorage = nil
        c.requestCachePolicy = .reloadIgnoringLocalCacheData
        // The engine keeps the times and cancels what takes too long.
        c.timeoutIntervalForRequest = 24 * 3600
        c.timeoutIntervalForResource = 7 * 24 * 3600
        // Else the system names the app, its version and the person's language.
        c.httpAdditionalHeaders = ["User-Agent": "", "Accept-Language": "", "Accept-Encoding": "identity"]
        if let protocols { c.protocolClasses = protocols }
        #if canImport(Security)
        c.tlsMinimumSupportedProtocolVersion = .TLSv13
        // Without a network it fails, and the engine says so.
        c.waitsForConnectivity = false
        #endif
        return URLSession(configuration: c, delegate: self, delegateQueue: queue)
    }

    private func send(_ number: UInt64, _ s: Cbb_Api_V1_HostRequest.Send) {
        guard let url = URL(string: s.url) else {
            return ends(number, .unreachable, "the system reads no address in it")
        }
        var r = URLRequest(url: url)
        r.httpMethod = s.method
        s.fields.forEach { r.setValue($0.value, forHTTPHeaderField: $0.name) }
        if !s.body.isEmpty { r.httpBody = s.body }
        let task = lock.withLock {
            let session = self.session ?? make()
            self.session = session
            let task = session.dataTask(with: r)
            open[number] = Open(task: task)
            numbers[ObjectIdentifier(task)] = number
            return task
        }
        task.resume()
    }

    private func number(_ task: URLSessionTask) -> UInt64? { lock.withLock { numbers[ObjectIdentifier(task)] } }

    /// Tells the engine how a request goes on. False when it waits for that no more.
    private func says(_ number: UInt64, _ says: Cbb_Api_V1_HostRequestAnswer.OneOf_Says) -> Bool {
        var a = Cbb_Api_V1_HostRequestAnswer()
        (a.request, a.says) = (number, says)
        do {
            try call(.hostRequestAnswer(a))
            return true
        } catch let f as Engine.Failure where f.code == "host/request" {
            return false
        } catch {
            log("the engine does not take an answer of the server: \(error)")
            return false
        }
    }

    private func ends(_ number: UInt64, _ why: Cbb_Api_V1_HostRequestAnswer.Why, _ details: String) {
        var e = Cbb_Api_V1_HostRequestAnswer.End()
        (e.why, e.details) = (why, details)
        _ = says(number, .end(e))
    }

    /// Whether the engine takes the server with these certificates, its own first.
    func isRight(_ number: UInt64, _ certificates: [Data]) -> Bool {
        var s = Cbb_Api_V1_HostRequestServer()
        (s.request, s.certificates) = (number, certificates)
        do {
            try call(.hostRequestServer(s))
        } catch {
            log("the app goes to no such server: \(error)")
            return false
        }
        lock.withLock { open[number]?.right = true }
        return true
    }

    /// What the system says of an error, with the errors under it. Its whole
    /// description has the address of the request, which is secret.
    static func words(_ error: Error) -> String {
        var (next, all): (NSError?, [String]) = (error as NSError, [])
        while let e = next, all.count < 4 {
            all.append("\(e.domain) \(e.code)")
            next = e.userInfo[NSUnderlyingErrorKey] as? NSError
        }
        return "\(error.localizedDescription) (\(all.joined(separator: ", ")))"
    }

    /// Why a request failed, for the engine: whether the server may have taken it,
    /// and whether it is the system that takes no such server.
    static func why(_ error: Error, sent: Bool, head: Bool, right: Bool) -> Cbb_Api_V1_HostRequestAnswer.Why {
        guard let code = (error as? URLError)?.code else { return .cut }
        switch code {
        case .serverCertificateUntrusted, .serverCertificateHasBadDate, .serverCertificateNotYetValid,
             .serverCertificateHasUnknownRoot, .appTransportSecurityRequiresSecureConnection:
            return .system
        case .secureConnectionFailed: return right ? .system : .unreachable
        default: break
        }
        if head || sent { return .cut }
        switch code {
        case .cannotFindHost, .cannotConnectToHost, .dnsLookupFailed, .notConnectedToInternet, .dataNotAllowed,
             .internationalRoamingOff, .callIsActive, .timedOut, .badURL, .unsupportedURL:
            return .unreachable
        default: return .cut
        }
    }
}

extension AppRequests: URLSessionDataDelegate {
    #if canImport(Security)
    public func urlSession(_: URLSession, task: URLSessionTask, didReceive challenge: URLAuthenticationChallenge,
                           completionHandler: @escaping (URLSession.AuthChallengeDisposition, URLCredential?) -> Void) {
        guard challenge.protectionSpace.authenticationMethod == NSURLAuthenticationMethodServerTrust else {
            return completionHandler(.rejectProtectionSpace, nil)
        }
        guard let number = number(task), let trust = challenge.protectionSpace.serverTrust,
              let chain = SecTrustCopyCertificateChain(trust) as? [SecCertificate],
              isRight(number, chain.map { SecCertificateCopyData($0) as Data })
        else { return completionHandler(.cancelAuthenticationChallenge, nil) }
        completionHandler(.useCredential, URLCredential(trust: trust))
    }
    #endif

    public func urlSession(_: URLSession, task: URLSessionTask, didSendBodyData _: Int64, totalBytesSent _: Int64,
                           totalBytesExpectedToSend _: Int64) {
        guard let number = number(task) else { return }
        lock.withLock { open[number]?.sent = true }
        if !says(number, .sent(true)) { task.cancel() }
    }

    /// The engine asked that server, and no other.
    public func urlSession(_: URLSession, task _: URLSessionTask, willPerformHTTPRedirection _: HTTPURLResponse,
                           newRequest _: URLRequest, completionHandler: @escaping (URLRequest?) -> Void) {
        completionHandler(nil)
    }

    public func urlSession(_: URLSession, dataTask: URLSessionDataTask, didReceive response: URLResponse,
                           completionHandler: @escaping (URLSession.ResponseDisposition) -> Void) {
        guard let number = number(dataTask), let r = response as? HTTPURLResponse else { return completionHandler(.cancel) }
        lock.withLock { open[number]?.head = true }
        var h = Cbb_Api_V1_HostRequestAnswer.Head()
        h.status = UInt32(clamping: r.statusCode)
        h.retryAfter = r.value(forHTTPHeaderField: "Retry-After") ?? ""
        completionHandler(says(number, .head(h)) ? .allow : .cancel)
    }

    public func urlSession(_: URLSession, dataTask: URLSessionDataTask, didReceive data: Data) {
        guard let number = number(dataTask) else { return }
        if !says(number, .bytes(data)) { dataTask.cancel() }
    }

    public func urlSession(_: URLSession, task: URLSessionTask, didCompleteWithError error: Error?) {
        let (number, was) = lock.withLock { () -> (UInt64?, Open?) in
            let number = numbers.removeValue(forKey: ObjectIdentifier(task))
            return (number, number.flatMap { open.removeValue(forKey: $0) })
        }
        guard let number, let was else { return }
        guard let error else { return ends(number, .done, "") }
        // The engine knows of what it ended itself, and takes no word of it.
        ends(number, Self.why(error, sent: was.sent, head: was.head, right: was.right), Self.words(error))
    }
}
