// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import CoreImage.CIFilterBuiltins
import SwiftUI
import UniformTypeIdentifiers

/// The screens of a device that joins (docs/scenario.md): AD and IN on the
/// device that lets it in, JN and JI on the new one. It draws what the shared
/// logic says (docs/screens.md) and decides nothing. Each control has the name
/// of its button as its accessibility identifier. The iPhone app and the Mac
/// app share this file.
struct JoiningView: View {
    let screen: SharedScreen
    /// Why the last step did not work, in the app's words.
    let problem: String?
    /// The app's words for an error that never reached the logic.
    let describe: (any Error) -> String
    let press: (_ button: String, _ with: Cbb_Api_V1_ScreenPress.OneOf_With?) -> Void
    @Environment(\.palette) private var palette
    @Environment(\.themeStyle) private var style
    @State private var typed = ""
    /// The code the camera read last.
    @State private var seen = SeenCode()
    @State private var picking = false
    /// Why a file with an invitation does not read.
    @State private var unread: String?
    /// The invitation as a file, while it shows.
    @State private var file: URL?

    private typealias AD = Screens.AD
    private typealias IN = Screens.IN
    private typealias JN = Screens.JN
    private typealias JI = Screens.JI

    private var at: Cbb_Api_V1_JoiningScreen { screen.joining }
    private var adds: Bool { screen.name == AD.name }
    private var invites: Bool { screen.name == IN.name }
    private var byInvitation: Bool { screen.name == JI.name }
    /// The button that takes a code on this screen.
    private var codeButton: String { adds ? AD.code : byInvitation ? JI.code : JN.code }
    /// The field shows. Before a code is sent only a link may bring another.
    private var takes: Bool { (at.step == .take || at.step == .show) && screen.button(codeButton) != nil }
    private var scanButton: String { adds ? AD.scan : byInvitation ? JI.scan : JN.scan }
    private var ownButton: String { adds ? AD.ownCode : JN.ownCode }

    var body: some View {
        VStack(spacing: Tokens.spacingLarge) {
            switch at.step {
            case .take: take
            case .show: if invites { invitation } else { code }
            case .invitation: invited
            case .send: send
            case .asks: asks
            case .fingerprint: fingerprint
            default: EmptyView()
            }
            if let why = unread ?? problem {
                Text(verbatim: why)
                    .foregroundStyle(palette.danger)
                    .multilineTextAlignment(.center)
                    .textSelection(.enabled)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier(screen.name + ".problem")
            }
            if screen.hasWait { waits }
            if at.strange { network }
            if let again { button(again, accent: true) { invites ? Text.hairSpaced(Text("New invitation")) : Text("Try again") } }
            if screen.button(JN.newDigits) != nil { button(JN.newDigits, accent: true) { Text("Show new digits") } }
            if takes { field }
        }
        .frame(maxWidth: .infinity)
        .fileImporter(isPresented: $picking, allowedContentTypes: [.data, .plainText]) { read($0) }
        .onChange(of: screen.version) { unread = nil }
        .onDisappear { (typed, seen) = ("", SeenCode()) }
    }

    /// The button of a screen that is over.
    private var again: String? { [AD.again, IN.again, JN.again, JI.again].first { screen.button($0) != nil } }

    // MARK: The steps

    /// The person gives a code: the camera, and the field under it.
    @ViewBuilder private var take: some View {
        if at.camera {
            Group {
                if QRScanner.available {
                    QRScanner { text in
                        guard screen.can(codeButton), seen.takes(text) else { return }
                        given(text)
                    }
                    .onAppear { seen.again() }
                } else {
                    // The camera is not there any more, as when the person
                    // took its permission back.
                    NoCamera()
                }
            }
            .frame(height: 300)
            .clipShape(RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
        }
        hint(takeHint)
        if at.admin { goesToMain }
        others
    }

    private var takeHint: Text {
        if byInvitation {
            return at.camera ? Text("Point the camera at the invitation's QR code.") : Text("Paste the invitation's text, or open its file.")
        }
        guard adds else { return Text("Add the device on the group's main device.") }
        return at.camera ? Text("Scan the code the new device shows: on it, choose Join a group.")
            : Text.hairSpaced(Text("On the new device, choose Join a group, then type the digits that it shows."))
    }

    private var goesToMain: some View {
        Text("The code goes to \(at.main): confirm the device there.")
            .multilineTextAlignment(.center)
            .fixedSize(horizontal: false, vertical: true)
            .accessibilityIdentifier(screen.name + ".main")
    }

    /// The camera and this device's own code, where the other one shows.
    @ViewBuilder private var others: some View {
        if screen.button(ownButton) != nil { button(ownButton) { Text("Show QR Code") } }
        if screen.button(scanButton) != nil, QRScanner.available { button(scanButton) { Text("Scan QR Code") } }
    }

    /// This device's own code; a new one's digits too, unless they are of no
    /// use any more.
    @ViewBuilder private var code: some View {
        qr(at.code.qr, Text("QR code to join the group"))
        if !at.code.digits.isEmpty {
            Text(verbatim: Self.grouped(at.code.digits))
                .font(.system(.largeTitle, design: .monospaced).weight(.bold))
                .textSelection(.enabled)
                .accessibilityLabel(Text(verbatim: at.code.digits.map(String.init).joined(separator: " ")))
                .accessibilityIdentifier(screen.name + ".digits")
        }
        hint(adds ? Text("On the new device, choose Join a group, then scan this code there. If it shows digits, type them here.")
            : Text("On the group's main device, choose Add a device, then scan this code or type these digits. Keep this screen open."))
        if at.code.expiresMs > 0 {
            let ends = Date(timeIntervalSince1970: TimeInterval(at.code.expiresMs) / 1000)
            TimelineView(.periodic(from: .now, by: 1)) { now in
                let minutes = max(0, Int((ends.timeIntervalSince(now.date) / 60).rounded(.up)))
                Text("The code is valid for \(minutes) more min.").font(.footnote).foregroundStyle(palette.textDim)
            }
        }
        others
    }

    /// The invitation that this device sends.
    @ViewBuilder private var invitation: some View {
        qr(at.code.invite, Text("The invitation's QR code"))
        hint(Text("On the new device, open CBB, choose Join with an invitation and scan the code or paste its text. Show or send it only to the person who joins."))
        if at.code.expiresMs > 0 {
            let ends = Date(timeIntervalSince1970: TimeInterval(at.code.expiresMs) / 1000)
            hint(Text("It works once, until \(ends.formatted(date: .omitted, time: .shortened)), while this screen is open."))
        }
        if at.secretPath {
            Text("The invitation holds the secret path of your group's own server too: whoever has it can use that server.")
                .multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("IN.secret")
        }
        Group {
            if let file { ShareLink(item: file) { Text("Share the invitation") } } else {
                ShareLink(item: at.code.invite) { Text("Share the invitation") }
            }
        }
        .buttonStyle(GlassButtonStyle())
        .accessibilityIdentifier("IN.share")
        .task(id: at.code.invite) { file = InvitationFile.write(at.code.invite) }
        .onDisappear { InvitationFile.remove() }
    }

    /// The person has an invitation in hand: nothing was sent yet.
    @ViewBuilder private var invited: some View {
        Image(systemName: "envelope.open")
            .font(.largeTitle)
            .foregroundStyle(palette.accent)
            .accessibilityHidden(true)
        title(Text("You are invited to a group"))
        hint(Text("Join only if you asked for this invitation. Whoever made it accepts this device once they have compared its fingerprint."))
        hint(Text("The device syncs through the group's server, so sync over the internet is turned on here."))
        button(JI.join, accent: true) { Text("Join") }
        button(JI.decline) { Text("Decline") }
    }

    /// The code of a new device that goes to the main one once the person
    /// confirmed it.
    @ViewBuilder private var send: some View {
        goesToMain
        button(AD.send, accent: true) { Text.hairSpaced(Text("Send the code")) }
    }

    /// Who wants to join: what the admin and the device itself say stands over
    /// the buttons.
    @ViewBuilder private var asks: some View {
        let asks = at.asks
        title(invites ? Text("Accept \(asks.name)?") : Text("Add \(asks.name)?"))
        if asks.hasAcceptedBy {
            Text("Forwarded by \(asks.acceptedBy.name)")
                .multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("AD.by")
        }
        DeviceSays(kind: asks.kind, key: asks.key)
            .foregroundStyle(palette.textDim)
            .multilineTextAlignment(.center)
            .fixedSize(horizontal: false, vertical: true)
        if !asks.fingerprint.isEmpty {
            hint(Text("It used the invitation. Accept it only if that device shows the same fingerprint:"))
            compared(asks.fingerprint)
        }
        if asks.thenAlone {
            Text("The next devices from \(asks.acceptedBy.name) come in without this question.")
                .multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("AD.alone")
        }
        if invites {
            button(IN.accept, accent: true) { Text("Accept") }
            button(IN.decline) { Text("Decline") }
        } else {
            button(AD.add, accent: true) { Text("Add") }
            button(AD.refuse) { asks.hasAcceptedBy ? Text("Don't add") : Text("Cancel") }
        }
    }

    @ViewBuilder private var fingerprint: some View {
        title(Text("Key fingerprint"))
        compared(at.fingerprint)
        hint(Text("Whoever invited you sees the same fingerprint on their device. Read it to them, so that they accept this device. Keep this screen open."))
    }

    /// New devices on a network of this computer do not find it; the person
    /// may trust that network.
    private var network: some View {
        VStack(spacing: Tokens.spacingSmall) {
            // As a failure, it says so already.
            if at.step == .show {
                Text("This computer is on a network that is none of the group's. New devices there cannot find it.")
            }
            Text("If you trust this network, mark it as trusted.").foregroundStyle(palette.textDim)
            button(AD.trust) { Text("Trust this network") }
        }
        .multilineTextAlignment(.center)
        .fixedSize(horizontal: false, vertical: true)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("AD.strange")
    }

    // MARK: The code of the other device

    private var field: some View {
        VStack(spacing: Tokens.spacingMedium) {
            // Over the field, since a line in it would be cut in most languages.
            fieldLabel
                .foregroundStyle(palette.textDim)
                .multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityHidden(true)
            TextField(text: $typed, prompt: prompt, axis: .vertical) { fieldLabel }
                .font(.system(.body, design: .monospaced))
                .lineLimit(1 ... 4)
                .autocorrectionDisabled()
                #if os(iOS)
                .textInputAutocapitalization(.never)
                .padding(Tokens.spacingMedium)
                .glassCard()
                #else
                .textFieldStyle(.roundedBorder)
                #endif
                .accessibilityLabel(fieldLabel)
                .accessibilityIdentifier(screen.name + ".field")
            Button {
                let text = typed
                typed = ""
                given(text)
            } label: { adds ? Text("Add") : byInvitation ? Text.hairSpaced(Text("Continue")) : Text("Join") }
                .buttonStyle(AccentButtonStyle())
                #if os(macOS)
                .keyboardShortcut(.defaultAction)
                #endif
                .disabled(!screen.can(codeButton) || typed.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                .accessibilityIdentifier(codeButton)
            if byInvitation {
                Button { picking = true } label: { Text.hairSpaced(Text("Open a file")) }
                    .buttonStyle(GlassButtonStyle())
                    .disabled(!screen.can(codeButton))
                    .accessibilityIdentifier("JI.file")
            }
        }
    }

    private var fieldLabel: Text {
        adds ? Text("The digits or the code of the new device")
            : byInvitation ? Text("Invitation text") : Text("The code of the main device")
    }

    private var prompt: Text { Text(verbatim: byInvitation ? "cbb://join#…" : adds ? "cbb://joiner?…" : "cbb://pair?…") }

    private func given(_ text: String) {
        unread = nil
        press(codeButton, .code(text))
    }

    /// An invitation's file is one short line; a big file is none.
    private func read(_ picked: Result<URL, any Error>) {
        do {
            let url = try picked.get()
            let scoped = url.startAccessingSecurityScopedResource()
            defer { if scoped { url.stopAccessingSecurityScopedResource() } }
            given(try InvitationFile.read(url))
        } catch {
            unread = describe(error)
        }
    }

    // MARK: Parts

    private var waits: some View {
        HStack(spacing: Tokens.spacingMedium) {
            ProgressView()
                #if os(macOS)
                .controlSize(.small)
                #endif
            waiting.multilineTextAlignment(.leading).fixedSize(horizontal: false, vertical: true)
        }
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier(screen.name + ".wait")
    }

    /// What the screen waits for.
    private var waiting: Text {
        switch screen.wait.what {
        case .moment where invites && at.step == .waits: Text("Opening the invitation on the group's server…")
        case .looks: Text("Looking for the device…")
        case .adds: Text("Waiting for \(at.name)…")
        case .server: Text("Connecting to the group's server…")
        case .mainAway: Text("Open CBB on \(at.main).")
        case .mainLooks: Text("\(at.main) is looking for the new device…")
        case .mainAsks: at.admin && !at.name.isEmpty ? Text("Confirm \(at.name) on \(at.main).") : Text("Confirm on the main device.")
        default: MoveView.waiting(screen.wait.what)
        }
    }

    private func title(_ text: Text) -> some View {
        text.font(.title2.weight(.semibold)).multilineTextAlignment(.center).fixedSize(horizontal: false, vertical: true)
    }

    private func hint(_ text: Text) -> some View {
        text.foregroundStyle(palette.textDim).multilineTextAlignment(.center).fixedSize(horizontal: false, vertical: true)
    }

    /// A fingerprint of a key, which two people compare.
    private func compared(_ fingerprint: String) -> some View {
        Text(verbatim: fingerprint)
            .font(.system(.title3, design: .monospaced).weight(.bold))
            .multilineTextAlignment(.center)
            .textSelection(.enabled)
            .fixedSize(horizontal: false, vertical: true)
            .accessibilityIdentifier(screen.name + ".fingerprint")
    }

    @ViewBuilder private func qr(_ text: String, _ label: Text) -> some View {
        if let image = CodeImage.make(text) {
            Image(decorative: image, scale: 1)
                .interpolation(.none)
                .resizable()
                .scaledToFit()
                .frame(maxWidth: 260)
                .padding(Tokens.spacingMedium)
                .background(.white, in: RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
                .accessibilityElement()
                .accessibilityAddTraits(.isImage)
                .accessibilityLabel(label)
                .accessibilityIdentifier(screen.name + ".qr")
        }
    }

    /// A button of the logic.
    @ViewBuilder private func button(_ name: String, accent: Bool = false, @ViewBuilder _ label: () -> some View) -> some View {
        let it = Button {
            // The person goes on: the camera may read the same code again.
            seen = SeenCode()
            press(name, nil)
        } label: { label() }
            .disabled(!screen.can(name))
            .accessibilityIdentifier(name)
            #if os(macOS)
            // Return presses it, unless it is the field's.
            .keyboardShortcut(accent && !takes ? .defaultAction : nil)
            #endif
        if accent { it.buttonStyle(AccentButtonStyle()) } else { it.buttonStyle(GlassButtonStyle()) }
    }

    /// The title of the screen.
    static func title(_ screen: String) -> Text {
        switch screen {
        case AD.name: Text("Add a device")
        case IN.name: Text("Send an invitation")
        case JI.name: Text("Join with an invitation")
        default: Text("Join a group")
        }
    }

    /// The button that closes the screen. Where that takes nothing back, it is
    /// no cancel.
    static func leaves(_ screen: SharedScreen) -> Text {
        screen.name == IN.name || screen.joining.admin || screen.joining.asks.hasAcceptedBy ? Text("Close") : Text("Cancel")
    }

    /// Eight digits in two groups.
    static func grouped(_ digits: String) -> String {
        digits.count == 8 ? digits.prefix(4) + " " + digits.suffix(4) : digits
    }
}

/// The code that the camera read last. It counts again only once it was out of
/// sight for two seconds, so that one of no use is not sent again and again.
struct SeenCode {
    private var code = ""
    private var last = Date.distantPast

    /// Whether `text`, read at `now`, is another code or one that came back.
    mutating func takes(_ text: String, at now: Date = .now) -> Bool {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        defer { (code, last) = (text, now) }
        return text != code || now.timeIntervalSince(last) > 2
    }

    /// The camera opens again, maybe on the same code.
    mutating func again(at now: Date = .now) { last = now }
}

/// A QR code as an image, one pixel a module; the view scales it up without
/// smoothing.
enum CodeImage {
    static func make(_ text: String) -> CGImage? {
        guard !text.isEmpty else { return nil }
        let filter = CIFilter.qrCodeGenerator()
        filter.message = Data(text.utf8)
        filter.correctionLevel = "M"
        guard let out = filter.outputImage else { return nil }
        return CIContext().createCGImage(out, from: out.extent)
    }
}

/// A screen of a device that joins, as the app opens it: with the code of a
/// link, or about the new device that a notice names.
struct Joins: Identifiable, Equatable {
    /// AD, IN, JN or JI.
    let screen: String
    var code: String?
    var request = ""
    var id: String { screen }

    /// The button that takes the code.
    var codeButton: String {
        switch screen {
        case Screens.AD.name: Screens.AD.code
        case Screens.JI.name: Screens.JI.code
        default: Screens.JN.code
        }
    }
}

/// The links that the system opens in the app (docs/apps.md, "Links").
enum JoiningLink {
    /// The screen that takes the code of the link: that of a new device AD,
    /// that of a main device JN, an invitation JI. Nil for another link.
    static func screen(_ link: String) -> String? {
        let link = link.lowercased()
        if ["cbb://joiner?", "cbb://watch?"].contains(where: link.hasPrefix) { return Screens.AD.name }
        if link.hasPrefix("cbb://pair?") { return Screens.JN.name }
        return link.hasPrefix("cbb://join#") ? Screens.JI.name : nil
    }
}

/// A struck-out camera in the place of the picture, when the app may not use
/// the camera.
struct NoCamera: View {
    @Environment(\.palette) private var palette

    var body: some View {
        Image(systemName: "video.slash")
            .font(.largeTitle)
            .foregroundStyle(palette.textDim)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(palette.soft)
            .accessibilityHidden(true)
    }
}

private struct UsesCameraKey: EnvironmentKey {
    static let defaultValue = true
}

extension EnvironmentValues {
    /// Whether the scanner may open the camera. The pictures of the screens
    /// do without it: nobody holds a code up there.
    var usesCamera: Bool {
        get { self[UsesCameraKey.self] }
        set { self[UsesCameraKey.self] = newValue }
    }
}
