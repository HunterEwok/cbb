// SPDX-License-Identifier: AGPL-3.0-only

import CCbbCore
import Foundation
import os

private let log = Logger(subsystem: "tools.cbb.watch", category: "web")

/// The watch's web under the member's way over VLESS (D-146): watchOS gives
/// an app nothing to the internet but URLSession (TN3135), so the core hands
/// its XHTTP requests here (`cbb_member_set_web`, docs/core-api.md): the
/// uploads' POSTs one after another, and the download's GET, whose body
/// comes in pieces. The session waits for the watch's Wi-Fi or cellular
/// network rather than failing while the system wakes it.
final class WatchWeb: NSObject, @unchecked Sendable {
    static let shared = WatchWeb()

    /// How long one upload or the download's answer may take.
    static let wait: TimeInterval = 10

    private final class Download {
        let task: URLSessionDataTask
        let cond = NSCondition()
        var body = Data()
        var status: Int32 = 0
        var answered = false
        var ended = false

        init(_ task: URLSessionDataTask) { self.task = task }
    }

    /// An upload's answer, written by its completion before the semaphore.
    private final class Status: @unchecked Sendable {
        var code: Int32 = -1
    }

    private let lock = NSLock()
    private var downloads: [Int64: Download] = [:]
    private var tasks: [Int: Download] = [:]
    private var next: Int64 = 0
    private let queue: OperationQueue = {
        let q = OperationQueue()
        q.maxConcurrentOperationCount = 1
        q.name = "tools.cbb.watch.web"
        return q
    }()

    private lazy var session: URLSession = {
        let c = URLSessionConfiguration.ephemeral
        c.waitsForConnectivity = true
        // The download stays open as long as the way does; each upload has
        // its own limit.
        c.timeoutIntervalForRequest = 24 * 3600
        c.timeoutIntervalForResource = 24 * 3600
        c.requestCachePolicy = .reloadIgnoringLocalCacheData
        c.urlCache = nil
        c.httpCookieStorage = nil
        c.httpShouldSetCookies = false
        return URLSession(configuration: c, delegate: self, delegateQueue: queue)
    }()

    /// Puts this web under the member's ways over VLESS, or the core's own
    /// TLS back; false when the core refused it.
    @discardableResult
    func install(_ on: Bool) -> Bool {
        guard on else { return cbb_member_set_web(nil) == 1 }
        var web = cbb_web(
            ctx: Unmanaged.passUnretained(self).toOpaque(),
            upload: { ctx, url, referer, body, len in
                WatchWeb.from(ctx).upload(String(cString: url!), String(cString: referer!), Data(bytes: body!, count: len))
            },
            open: { ctx, url, referer, status in
                WatchWeb.from(ctx).open(String(cString: url!), String(cString: referer!), status!)
            },
            read: { ctx, handle, buf, cap, wait in
                WatchWeb.from(ctx).read(handle, buf!, cap, wait)
            },
            close: { ctx, handle in
                WatchWeb.from(ctx).close(handle)
            }
        )
        return cbb_member_set_web(&web) == 1
    }

    private static func from(_ ctx: UnsafeMutableRawPointer?) -> WatchWeb {
        Unmanaged<WatchWeb>.fromOpaque(ctx!).takeUnretainedValue()
    }

    private func request(_ url: String, _ referer: String) -> URLRequest? {
        guard let u = URL(string: url) else { return nil }
        var r = URLRequest(url: u)
        if !referer.isEmpty { r.setValue(referer, forHTTPHeaderField: "Referer") }
        return r
    }

    /// One POST; its status, or -1 when it failed or took too long.
    private func upload(_ url: String, _ referer: String, _ body: Data) -> Int32 {
        guard var r = request(url, referer) else { return -1 }
        r.httpMethod = "POST"
        r.httpBody = body
        r.timeoutInterval = Self.wait
        let done = DispatchSemaphore(value: 0)
        let status = Status()
        let task = session.dataTask(with: r) { _, response, error in
            if let error { log.debug("upload: \(String(reflecting: error), privacy: .public)") }
            if error == nil, let h = response as? HTTPURLResponse { status.code = Int32(h.statusCode) }
            done.signal()
        }
        task.resume()
        if done.wait(timeout: .now() + Self.wait) == .timedOut {
            task.cancel()
            return -1
        }
        return status.code
    }

    /// Starts the GET; a handle above 0 once its answer came, status set.
    private func open(_ url: String, _ referer: String, _ status: UnsafeMutablePointer<Int32>) -> Int64 {
        guard let r = request(url, referer) else { return 0 }
        let task = session.dataTask(with: r)
        let d = Download(task)
        let handle: Int64 = lock.withLock {
            next += 1
            downloads[next] = d
            tasks[task.taskIdentifier] = d
            return next
        }
        task.resume()
        d.cond.lock()
        let deadline = Date().addingTimeInterval(Self.wait)
        while !d.answered, !d.ended, d.cond.wait(until: deadline) {}
        let (answered, code) = (d.answered, d.status)
        d.cond.unlock()
        guard answered else {
            close(handle)
            return 0
        }
        status.pointee = code
        return handle
    }

    /// What came of the body, at most cap bytes, waiting at most wait_ms;
    /// 0 when nothing came, -1 once it ended.
    private func read(_ handle: Int64, _ buf: UnsafeMutablePointer<UInt8>, _ cap: Int, _ waitMS: UInt32) -> Int64 {
        guard let d = lock.withLock({ downloads[handle] }) else { return -1 }
        d.cond.lock()
        defer { d.cond.unlock() }
        let deadline = Date().addingTimeInterval(TimeInterval(waitMS) / 1000)
        while d.body.isEmpty, !d.ended, d.cond.wait(until: deadline) {}
        if d.body.isEmpty { return d.ended ? -1 : 0 }
        let n = min(cap, d.body.count)
        d.body.copyBytes(to: buf, count: n)
        d.body.removeFirst(n)
        return Int64(n)
    }

    private func close(_ handle: Int64) {
        guard let d = lock.withLock({ () -> Download? in
            guard let d = downloads.removeValue(forKey: handle) else { return nil }
            tasks[d.task.taskIdentifier] = nil
            return d
        }) else { return }
        d.task.cancel()
    }

    private func download(_ task: URLSessionTask) -> Download? {
        lock.withLock { tasks[task.taskIdentifier] }
    }
}

extension WatchWeb: URLSessionDataDelegate {
    func urlSession(_ session: URLSession, dataTask: URLSessionDataTask, didReceive response: URLResponse,
                    completionHandler: @escaping (URLSession.ResponseDisposition) -> Void) {
        if let d = download(dataTask) {
            d.cond.lock()
            d.status = Int32((response as? HTTPURLResponse)?.statusCode ?? 0)
            d.answered = true
            d.cond.broadcast()
            d.cond.unlock()
        }
        completionHandler(.allow)
    }

    func urlSession(_ session: URLSession, dataTask: URLSessionDataTask, didReceive data: Data) {
        guard let d = download(dataTask) else { return }
        d.cond.lock()
        d.body.append(data)
        d.cond.broadcast()
        d.cond.unlock()
    }

    func urlSession(_ session: URLSession, task: URLSessionTask, didCompleteWithError error: Error?) {
        guard let d = download(task) else { return }
        if let error { log.debug("download: \(String(reflecting: error), privacy: .public)") }
        d.cond.lock()
        d.ended = true
        d.cond.broadcast()
        d.cond.unlock()
    }

    /// Says through which way a request went: the phone's, the watch's own
    /// Wi-Fi or its cellular network (D-146).
    func urlSession(_ session: URLSession, task: URLSessionTask, didFinishCollecting metrics: URLSessionTaskMetrics) {
        guard let t = metrics.transactionMetrics.last else { return }
        log.debug("request through the phone \(t.isProxyConnection, privacy: .public), cellular \(t.isCellular, privacy: .public)")
    }
}
