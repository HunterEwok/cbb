// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import AppKit
import Carbon.HIToolbox
import ImageIO
import os

private let log = Logger(subsystem: "tools.cbb.mac", category: "paste")

/// Remote paste on this Mac (docs/design.md, "Remote paste"): only an app
/// may press keys, once its user allowed it in Accessibility, so the app,
/// not the service or its pasteboard agent, is the Mac's desktop target. It
/// keeps a watch connection that only pastes (docs/protocol.md, section 8)
/// and answers each inject.
final class PasteTarget {
    fileprivate let client: ControlClient
    private let queue = DispatchQueue(label: "tools.cbb.mac.paste")
    private var started = false

    init(client: ControlClient = ControlClient()) { self.client = client }

    /// Connects, and connects again whenever the service goes away.
    func start() {
        guard !started else { return }
        started = true
        queue.async { [self] in
            // The same refusal every 5 seconds, such as no group yet, goes
            // to the log once, until it changes.
            var said = ""
            while true {
                do {
                    try serve()
                    said = ""
                } catch {
                    let why = String(describing: error)
                    if why != said { log.info("remote paste: \(why, privacy: .public)") }
                    said = why
                }
                Thread.sleep(forTimeInterval: 5)
            }
        }
    }

    private func serve() throws {
        let fd = try client.connect(timeout: 0)
        defer { close(fd) }
        var watch = Control.Header(op: "watch")
        watch.inject = "desktop"
        watch.pasteOnly = true
        watch.images = true
        watch.files = true
        watch.html = true
        try ControlClient.send(fd, Control.encode(watch))
        var data = Data()
        guard let (answer, _) = try ControlClient.receive(fd, into: &data) else { return }
        if let error = answer.error { throw Control.Failure.refused(error, detail: answer.detail ?? answer.details) }
        while let (m, payload) = try ControlClient.receive(fd, into: &data) {
            guard m.op == "inject", let seq = m.seq else { continue }
            var done = Control.Header(op: "injected")
            done.seq = seq
            let text = String(decoding: payload, as: UTF8.self)
            // A menu bar app in the background naps, which stretches its
            // waits; the paste is the user's own action and must answer soon.
            let activity = ProcessInfo.processInfo.beginActivity(options: .userInitiated, reason: "remote paste")
            defer { ProcessInfo.processInfo.endActivity(activity) }
            let method = m.method ?? "paste"
            let consent = Injector.consent()
            let failure = Injector.consented(enter: m.enter == true, typed: m.kind != "media" && method == "type", text: text,
                                             consent: consent)
                ?? (m.kind == "media"
                    ? pasteCopy(text, enter: m.enter == true)
                    : Injector.inject(text, method: method, enter: m.enter == true, secret: m.kind == "secret",
                                      enterAllowed: consent?.enter == true))
            if let failure {
                done.error = failure.reason
                done.refused = failure.refused ? true : nil
                done.why = failure.refused ? failure.why : nil
                log.notice("remote paste from \(m.name ?? "?", privacy: .public): \(failure.reason, privacy: .public)")
            } else {
                log.notice("remote paste from \(m.name ?? "?", privacy: .public): \(payload.count) bytes")
            }
            try ControlClient.send(fd, Control.encode(done))
        }
    }
}

extension PasteTarget {
    /// Pastes the group's copy of images or files that a remote paste
    /// names (docs/protocol.md, section 15): fetches it from the service
    /// with paste-media, writes it into the pasteboard, then Cmd+V.
    func pasteCopy(_ id: String, enter: Bool) -> Injector.Failure? {
        if let why = Injector.blocked() { return why }
        let copy: FetchedCopy
        do {
            copy = try fetch(id)
        } catch {
            return Injector.Failure(reason: "fetching the copy: \(error)", refused: false)
        }
        return Injector.pasteCopy(copy, enter: enter)
    }

    /// The copy id from the service: its text, and its parts with their
    /// bytes; files are saved in a new folder of their own.
    private func fetch(_ id: String) throws -> FetchedCopy {
        let fd = try client.connect(timeout: 30)
        defer { close(fd) }
        var req = Control.Header(op: "paste_media")
        req.value = id
        try ControlClient.send(fd, Control.encode(req))
        var data = Data()
        guard let (first, text) = try ControlClient.receive(fd, into: &data) else { throw Control.Failure.broken("the service closed the connection") }
        if let error = first.error { throw Control.Failure.refused(error, detail: first.detail ?? first.details) }
        var copy = FetchedCopy(text: String(decoding: text, as: UTF8.self))
        var folder: URL?
        var current: FileHandle?
        defer { try? current?.close() }
        while let (m, payload) = try ControlClient.receive(fd, into: &data) {
            if let error = m.error { throw Control.Failure.refused(error, detail: m.detail ?? m.details) }
            if m.done == true { break }
            if let p = m.part {
                try? current?.close()
                current = nil
                if let path = p.path {
                    let root = try folder ?? FetchedCopy.newFolder()
                    folder = root
                    let url = try FetchedCopy.place(path, in: root)
                    if p.dir == true {
                        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
                    } else {
                        try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
                        guard FileManager.default.createFile(atPath: url.path, contents: nil) else { throw Control.Failure.broken("cannot write \(path)") }
                        // From another device: Gatekeeper checks it before
                        // it first opens, wherever it is pasted.
                        try FetchedCopy.markDownloaded(url)
                        current = try FileHandle(forWritingTo: url)
                    }
                    if !path.contains("/") { copy.files.append(url) }
                } else if let type = p.type {
                    copy.data.append((type, Data()))
                }
                continue
            }
            if let h = current {
                try h.write(contentsOf: payload)
            } else if !copy.data.isEmpty {
                copy.data[copy.data.count - 1].1.append(payload)
            }
        }
        return copy
    }
}

/// A copy of images or files fetched for a remote paste.
struct FetchedCopy {
    var text: String
    var data: [(String, Data)] = []
    var files: [URL] = []

    /// The quarantine attribute of a file received at `time`, as cbb's and
    /// Go's mark: the flags, the time in hexadecimal, the agent.
    static func quarantine(at time: Date) -> String {
        String(format: "0083;%llx;CBB;", UInt64(max(0, time.timeIntervalSince1970)))
    }

    /// Marks a file from another device as downloaded, so that Gatekeeper
    /// checks it before it first opens; a volume without extended
    /// attributes keeps it unmarked.
    static func markDownloaded(_ url: URL, at time: Date = Date()) throws {
        let value = quarantine(at: time)
        let r = url.withUnsafeFileSystemRepresentation { path -> Int32 in
            guard let path else { return -1 }
            return value.withCString { setxattr(path, "com.apple.quarantine", $0, strlen($0), 0, 0) }
        }
        if r != 0 && errno != ENOTSUP {
            throw Control.Failure.broken("cannot mark \(url.lastPathComponent) as downloaded: errno \(errno)")
        }
    }

    /// How long the files of a paste stay for the app that pasted them.
    static let keepFor: TimeInterval = 600

    /// A new folder for the files of a pasted copy, in the app's caches.
    static func newFolder() throws -> URL {
        let base = try FileManager.default.url(for: .cachesDirectory, in: .userDomainMask, appropriateFor: nil, create: true)
        let pasted = base.appendingPathComponent("Pasted", isDirectory: true)
        // The files of earlier pastes go after a while, as the desktop
        // connector's folders of copies do.
        let old = (try? FileManager.default.contentsOfDirectory(at: pasted, includingPropertiesForKeys: [.contentModificationDateKey])) ?? []
        for dir in old {
            let date = (try? dir.resourceValues(forKeys: [.contentModificationDateKey]))?.contentModificationDate ?? .distantPast
            if date.timeIntervalSinceNow < -keepFor { try? FileManager.default.removeItem(at: dir) }
        }
        let url = pasted.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    /// Where the copy's path goes under root: the service checked its
    /// names (docs/protocol.md, section 1), and none leaves root.
    static func place(_ path: String, in root: URL) throws -> URL {
        let names = path.split(separator: "/", omittingEmptySubsequences: false)
        guard !names.isEmpty, names.allSatisfy({ !$0.isEmpty && $0 != "." && $0 != ".." }) else {
            throw Control.Failure.broken("the copy has a path that is not valid")
        }
        return names.reduce(root) { $0.appendingPathComponent(String($1)) }
    }
}

extension PasteTarget {
    /// The most pixels of a received image that this Mac decodes, as the
    /// pasteboard agent bounds it: 8 bytes a pixel, decoded and written
    /// again as an uncompressed TIFF, make 384 MiB.
    static let maxPixels = 48 << 20

    /// The image as a TIFF, nil when it is no image or has more than
    /// maxPixels: its header is read first, so a small file of very many
    /// pixels is not decoded.
    static func tiff(of data: Data) -> Data? {
        guard let source = CGImageSourceCreateWithData(data as CFData, nil),
              let props = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
              let w = props[kCGImagePropertyPixelWidth] as? Int, let h = props[kCGImagePropertyPixelHeight] as? Int,
              w > 0, h > 0
        else { return nil }
        let (pixels, overflow) = w.multipliedReportingOverflow(by: h)
        guard !overflow, pixels <= maxPixels else { return nil }
        return NSImage(data: data)?.tiffRepresentation
    }
}

extension Injector {
    /// Writes a fetched copy into the pasteboard, then presses Cmd+V, and
    /// Return when enter is set. The pasteboard keeps it, as the group's
    /// copy it is; the transient marker keeps the agent from sending it
    /// back as a new copy.
    static func pasteCopy(_ copy: FetchedCopy, enter: Bool) -> Failure? {
        let written = onMainThread { () -> Bool in
            let pb = NSPasteboard.general
            pb.clearContents()
            if !copy.files.isEmpty {
                guard pb.writeObjects(copy.files as [NSURL]) else { return false }
                pb.pasteboardItems?.first?.setData(Data(), forType: transient)
                return true
            }
            let item = NSPasteboardItem()
            for (type, data) in copy.data {
                switch type {
                case "image/png": item.setData(data, forType: .png)
                case "image/jpeg":
                    // Few apps read JPEG from the pasteboard; TIFF they all do.
                    if let tiff = PasteTarget.tiff(of: data) { item.setData(tiff, forType: .tiff) }
                    item.setData(data, forType: NSPasteboard.PasteboardType("public.jpeg"))
                case "image/gif":
                    // An animation where apps take GIF, its first frame elsewhere.
                    item.setData(data, forType: NSPasteboard.PasteboardType("com.compuserve.gif"))
                    if let tiff = PasteTarget.tiff(of: data) { item.setData(tiff, forType: .tiff) }
                case "text/html": item.setData(data, forType: .html)
                default: continue
                }
            }
            if !copy.text.isEmpty { item.setString(copy.text, forType: .string) }
            item.setData(Data(), forType: transient)
            return pb.writeObjects([item])
        }
        guard written else { return Failure(reason: "the pasteboard took no copy", refused: false) }
        var strokes = [Stroke.paste]
        if enter { strokes.append(.key(CGKeyCode(kVK_Return))) }
        return press(strokes)
    }

    fileprivate static func onMainThread<T>(_ work: () -> T) -> T {
        Thread.isMainThread ? work() : DispatchQueue.main.sync(execute: work)
    }
}

/// Puts a text where the keyboard focus is: through the pasteboard and
/// Cmd+V, or typed as Unicode key events, which no keyboard layout changes.
enum Injector {
    struct Failure: Error, Equatable {
        var reason: String
        var refused = true
        /// The catalogue's word for a refusal (docs/reference/errors.md),
        /// nil when none fits.
        var why: String?
    }

    /// What this Mac's user allows a remote paste beyond putting text in,
    /// as that user: cbb paste-receive and this app write it in the user's
    /// settings (Go's actions.ConsentFile), so that the service's account cannot
    /// have the app press Return on its own word.
    struct PasteConsent: Codable, Equatable {
        var enter = false
        var noLockCheck = false

        enum CodingKeys: String, CodingKey {
            case enter
            case noLockCheck = "no_lock_check"
        }

        init(enter: Bool = false, noLockCheck: Bool = false) {
            self.enter = enter
            self.noLockCheck = noLockCheck
        }

        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: CodingKeys.self)
            enter = try c.decodeIfPresent(Bool.self, forKey: .enter) ?? false
            noLockCheck = try c.decodeIfPresent(Bool.self, forKey: .noLockCheck) ?? false
        }
    }

    /// The user's consent file, in ~/Library/Application Support/cbb.
    static var consentFile: URL {
        FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("cbb/paste-consent.json")
    }

    /// The user's consent: none when there is no file, nil when it cannot
    /// be read.
    static func consent(at file: URL = consentFile) -> PasteConsent? {
        guard let data = try? Data(contentsOf: file) else {
            return FileManager.default.fileExists(atPath: file.path) ? nil : PasteConsent()
        }
        return try? JSONDecoder().decode(PasteConsent.self, from: data)
    }

    /// Keeps the consent that the user gives in this app, as cbb does.
    static func allow(_ consent: PasteConsent, at file: URL = consentFile) throws {
        try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
        try JSONEncoder().encode(consent).write(to: file, options: .atomic)
        try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: file.path)
    }

    /// Why a remote paste may not go in as the service asks: Return, after
    /// the text or for a typed line break, only when the user allowed it.
    static func consented(enter: Bool, typed: Bool, text: String, consent: PasteConsent?) -> Failure? {
        guard let consent else { return Failure(reason: "this Mac cannot read its user's consent to remote paste") }
        let lineBreak = typed && text.contains(where: { $0 == "\n" || $0 == "\r" || $0 == "\r\n" })
        if (enter || lineBreak) && !consent.enter {
            return Failure(reason: "this Mac presses Return only when its user allowed it as this user (cbb paste-receive on -enter)", why: "enter_off")
        }
        return nil
    }

    /// How long the app with the focus has to read a pasted text before the
    /// pasteboard gets its items back (RESTORE_AFTER of member/src/agent/put_in.rs).
    static let restoreAfter: TimeInterval = 0.5
    /// A key event carries at most this many UTF-16 units.
    static let unitsPerEvent = 20

    /// The marker of nspasteboard.org that tells clipboard histories, and
    /// the pasteboard agent, to skip an item: what the paste puts in the
    /// pasteboard is not a copy for the group.
    static let transient = NSPasteboard.PasteboardType("org.nspasteboard.TransientType")
    static let concealed = NSPasteboard.PasteboardType("org.nspasteboard.ConcealedType")
    /// The type Universal Clipboard marks another Apple device's items with.
    static let remoteClipboard = NSPasteboard.PasteboardType("com.apple.is-remote-clipboard")

    /// Whether macOS lets the app press keys (Accessibility). The answer of
    /// CGPreflightPostEventAccess can stay what it was when the app started,
    /// so a leave given in System Settings while the app runs shows through
    /// AXIsProcessTrusted, which reads the setting each time.
    static var allowed: Bool { AXIsProcessTrusted() || CGPreflightPostEventAccess() }

    /// Asks macOS for leave to press keys. macOS asks only once; after that,
    /// and when the user took the leave back by hand, the app opens the
    /// Accessibility pane of System Settings itself.
    static func askLeave() {
        if CGRequestPostEventAccess() { return }
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility") {
            NSWorkspace.shared.open(url)
        }
    }

    /// Why keys cannot go to the focus now, or nil.
    static func blocked() -> Failure? {
        if !allowed {
            return Failure(reason: "CBB may not press keys on this Mac; its user allows it in System Settings, Privacy & Security, Accessibility", why: "app_closed")
        }
        let session = CGSessionCopyCurrentDictionary() as? [String: Any] ?? [:]
        if session["kCGSSessionOnConsoleKey"] as? Bool == false {
            return Failure(reason: "this user's session is not the one on the screen", why: "locked")
        }
        if session["CGSSessionScreenIsLocked"] as? Bool == true {
            return Failure(reason: "the screen is locked", why: "locked")
        }
        if IsSecureEventInputEnabled() {
            return Failure(reason: "a password field or Secure Keyboard Entry has the keyboard, and macOS keeps keys from other apps out of it")
        }
        return nil
    }

    /// The most a paste that did not go in is typed out instead
    /// (MAX_TYPED_FALLBACK of member/src/agent/put_in.rs).
    static let typedFallback = 4 << 10
    /// How long the focused field has to show a paste before it counts as
    /// one that took none (FIELD_WAIT of member/src/agent/put_in.rs).
    static let fieldWait: TimeInterval = 0.7

    /// Apps whose window shows another computer's screen or a virtual
    /// machine: a paste reaches only that app's own clipboard, typed keys
    /// reach the field (as member/src/agent/remote_apps.rs).
    static let remoteApps: Set<String> = [
        "com.apple.ScreenSharing", "com.microsoft.rdc.macos", "com.microsoft.rdc.osx.beta",
        "com.teamviewer.TeamViewer", "com.philandro.anydesk", "com.carriez.rustdesk", "com.realvnc.vncviewer",
        "tv.parsec.www", "com.parallels.desktop.console", "com.vmware.fusion", "org.virtualbox.app.VirtualBoxVM",
        "com.utmapp.UTM",
    ]

    /// Whether the app with the focus is one of remoteApps.
    static func remoteFront() -> Bool {
        onMain { NSWorkspace.shared.frontmostApplication?.bundleIdentifier }.map(remoteApps.contains) ?? false
    }

    /// The text of the field with the focus, through Accessibility; nil
    /// where no field has it or its app does not tell, and for a password
    /// field, whose text is never read.
    static func focusedField() -> String? {
        let system = AXUIElementCreateSystemWide()
        AXUIElementSetMessagingTimeout(system, 0.2)
        var focused: CFTypeRef?
        guard AXUIElementCopyAttributeValue(system, kAXFocusedUIElementAttribute as CFString, &focused) == .success,
              let focused, CFGetTypeID(focused) == AXUIElementGetTypeID() else { return nil }
        let field = focused as! AXUIElement // the type ID was checked
        var subrole: CFTypeRef?
        if AXUIElementCopyAttributeValue(field, kAXSubroleAttribute as CFString, &subrole) == .success,
           subrole as? String == kAXSecureTextFieldSubrole as String {
            return nil
        }
        var value: CFTypeRef?
        guard AXUIElementCopyAttributeValue(field, kAXValueAttribute as CFString, &value) == .success else { return nil }
        return value as? String
    }

    /// Whether the focused field shows something other than before within
    /// fieldWait, or can no longer be read, which counts as a paste that
    /// went in.
    static func fieldChanged(from before: String) -> Bool {
        let until = Date().addingTimeInterval(fieldWait)
        while true {
            guard let now = focusedField(), now == before else { return true }
            if Date() > until { return false }
            Thread.sleep(forTimeInterval: 0.05)
        }
    }

    /// Puts text in, as the Mac itself chooses (docs/design.md, "Remote
    /// paste"); nil when it did. Method "type" types it; "paste" types it
    /// at once into a remote screen or a virtual machine, else pastes it,
    /// then reads the focused field and types the text, up to
    /// typedFallback, into a field that did not change. A secret, and a
    /// password field, are never read: they are pasted, and typed only when
    /// the paste fails. Typed lines press Return, so they are typed only
    /// where the user allowed Enter. Return after the text, when asked.
    static func inject(_ text: String, method: String, enter: Bool, secret: Bool, enterAllowed: Bool) -> Failure? {
        guard method == "paste" || method == "type" else { return Failure(reason: "this Mac pastes or types, not \(method)") }
        if let why = blocked() { return why }
        let lines = text.contains(where: { $0 == "\n" || $0 == "\r" || $0 == "\r\n" }) && !enterAllowed
        let typable = text.utf8.count <= typedFallback && !lines
        let failure: Failure?
        if method == "type" || (typable && remoteFront()) {
            failure = press(strokes(for: text))
        } else {
            let before = secret ? nil : focusedField()
            // The field is read while the text is still on the pasteboard: an
            // app that is slow to paste would take what comes back to it.
            var took = true
            let wait = { if let before { took = fieldChanged(from: before) } }
            if let pasted = paste(text, secret: secret, press: { press([.paste]) }, wait: wait) {
                failure = secret && typable && !pasted.refused ? press(strokes(for: text)) : pasted
            } else if !took {
                if lines {
                    failure = Failure(reason: "the field with the focus did not take the paste, and typing these lines would press Return, which this Mac's user did not allow", why: "enter_off")
                } else if !typable {
                    failure = Failure(reason: "the field with the focus did not take the paste, and the text is too long to type key by key (at most 4 KB)", why: "no_field")
                } else {
                    failure = press(strokes(for: text))
                }
            } else {
                failure = nil
            }
        }
        if failure == nil && enter { return press([.key(CGKeyCode(kVK_Return))]) }
        return failure
    }

    /// One key event: a key, Cmd+V, or up to unitsPerEvent UTF-16 units.
    enum Stroke: Equatable {
        case key(CGKeyCode)
        case paste
        case text([UniChar])
    }

    /// The strokes that type text: Return for a line break, Tab for a tab,
    /// the rest as Unicode in events of at most unitsPerEvent units, never
    /// splitting a surrogate pair.
    static func strokes(for text: String) -> [Stroke] {
        var out: [Stroke] = []
        var units: [UniChar] = []
        func flush() {
            if !units.isEmpty { out.append(.text(units)) }
            units = []
        }
        for ch in text.unicodeScalars {
            switch ch {
            case "\n":
                flush()
                out.append(.key(CGKeyCode(kVK_Return)))
            case "\t":
                flush()
                out.append(.key(CGKeyCode(kVK_Tab)))
            default:
                let u = Array(String(ch).utf16)
                if units.count + u.count > unitsPerEvent { flush() }
                units += u
            }
        }
        flush()
        return out
    }

    fileprivate static func press(_ strokes: [Stroke]) -> Failure? {
        let source = CGEventSource(stateID: .hidSystemState)
        for s in strokes {
            var key = CGKeyCode(0)
            var flags: CGEventFlags = []
            var units: [UniChar] = []
            switch s {
            case .key(let k): key = k
            case .paste: key = CGKeyCode(kVK_ANSI_V); flags = .maskCommand
            case .text(let u): units = u
            }
            for down in [true, false] {
                guard let e = CGEvent(keyboardEventSource: source, virtualKey: key, keyDown: down) else {
                    return Failure(reason: "macOS made no key event", refused: false)
                }
                e.flags = flags
                if !units.isEmpty { e.keyboardSetUnicodeString(stringLength: units.count, unicodeString: units) }
                e.post(tap: .cghidEventTap)
            }
            Thread.sleep(forTimeInterval: 0.003)
        }
        return nil
    }

    /// Puts text in the pasteboard, lets press paste it, and gives the
    /// pasteboard its items back after restoreAfter and, when the keys went,
    /// after wait, unless the user copied meanwhile. Both writes carry the
    /// transient marker, so the agent syncs neither; a secret also carries
    /// the concealed one.
    private static func paste(_ text: String, secret: Bool, press: () -> Failure?, wait: () -> Void) -> Failure? {
        let pb = NSPasteboard.general
        let (saved, ours) = onMain { () -> ([[(NSPasteboard.PasteboardType, Data)]], Int) in
            // What Universal Clipboard put here from another Apple device
            // comes from that device when it is read, which can take
            // seconds; the paste would miss its answer, so it is not kept.
            let remote = pb.types?.contains(remoteClipboard) == true
            let saved = remote ? [] : (pb.pasteboardItems ?? []).map { item in
                item.types.compactMap { t in item.data(forType: t).map { (t, $0) } }
            }
            pb.clearContents()
            let item = NSPasteboardItem()
            item.setString(text, forType: .string)
            item.setData(Data(), forType: transient)
            if secret { item.setData(Data(), forType: concealed) }
            pb.writeObjects([item])
            return (saved, pb.changeCount)
        }
        let failure = press()
        Thread.sleep(forTimeInterval: restoreAfter)
        if failure == nil { wait() }
        onMain {
            guard pb.changeCount == ours else { return } // the user copied meanwhile
            pb.clearContents()
            let items = saved.map { pairs -> NSPasteboardItem in
                let item = NSPasteboardItem()
                for (t, d) in pairs { item.setData(d, forType: t) }
                return item
            }
            if let first = items.first {
                first.setData(Data(), forType: transient)
                pb.writeObjects(items)
            }
        }
        return failure
    }

    private static func onMain<T>(_ work: () -> T) -> T {
        Thread.isMainThread ? work() : DispatchQueue.main.sync(execute: work)
    }
}
