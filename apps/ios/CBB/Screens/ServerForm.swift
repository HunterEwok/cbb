// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// The screen SV (docs/scenario.md): the server through which the group syncs
/// over the internet, and on the main device its change, by the link that the
/// server printed. The iPhone app and the Mac app share this file.
struct ServerForm: View {
    let screen: SharedScreen
    /// Why the last step did not work, in the app's words.
    let problem: String?
    let press: (String, Cbb_Api_V1_ScreenPress.OneOf_With?) -> Void
    @Environment(\.palette) private var palette
    @Environment(\.themeStyle) private var style
    @State private var typed = ""
    @State private var scans = false
    @State private var seen = SeenCode()

    private typealias Name = Screens.SV
    private var at: Cbb_Api_V1_ServerScreen { screen.server }

    var body: some View {
        Form {
            Group {
                if screen.waits == .engine { Section { EngineAway(screen: screen) } }
                now
                if let problem {
                    Section {
                        Text(verbatim: problem).foregroundStyle(palette.danger).textSelection(.enabled)
                            .fixedSize(horizontal: false, vertical: true)
                            .accessibilityIdentifier("SV.problem")
                    }
                }
                if at.hasNext { next } else if at.main { change }
            }
            .listRowBackground(palette.surface)
        }
        .formStyle(.grouped)
        .scrollContentBackground(.hidden)
        .onChange(of: at.hasNext) { _, asks in if asks { (typed, scans) = ("", false) } }
        .onDisappear { (typed, seen) = ("", SeenCode()) }
    }

    /// The server of now, and how this device stands with it.
    private var now: some View {
        Section {
            LabeledContent {
                Text(verbatim: serverName(at.server)).textSelection(.enabled)
            } label: { Text("Server") }
            LabeledContent {
                if at.server.connected {
                    Text("Connected")
                } else if at.server.error.isEmpty {
                    Text("Not connected")
                } else {
                    Text("Does not answer").foregroundStyle(palette.danger)
                }
            } label: { Text("State") }
        } footer: {
            VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                if at.changed {
                    Label { Text("The group is on this server now. Its devices move by themselves once they meet the group.") } icon: { Image(systemName: "checkmark") }
                        .foregroundStyle(palette.accent)
                        .accessibilityIdentifier("SV.changed")
                }
                if at.server.secretPath {
                    Text("The link of this server has a secret path. Whoever knows the link can use the server.")
                        .accessibilityIdentifier("SV.secret")
                }
                if !at.main { Text("The server is changed on the group's main device.").accessibilityIdentifier("SV.main") }
            }
            .fixedSize(horizontal: false, vertical: true)
        }
    }

    /// The link of another server, and the way back to the project's.
    private var change: some View {
        Section {
            if scans, QRScanner.available {
                QRScanner { text in
                    guard screen.can(Name.link), seen.takes(text) else { return }
                    press(Name.link, .code(text))
                }
                .onAppear { seen.again() }
                .frame(height: 260)
                .clipShape(RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
            } else if QRScanner.available {
                Button { scans = true } label: { Text("Scan QR Code") }.disabled(!screen.can(Name.link))
            }
            TextField(text: $typed, prompt: Text(verbatim: "cbb://server?…"), axis: .vertical) { Text("The server's link") }
                .font(.system(.body, design: .monospaced))
                .lineLimit(1 ... 4)
                .autocorrectionDisabled()
                #if os(iOS)
                .textInputAutocapitalization(.never)
                #endif
                .accessibilityIdentifier("SV.field")
            Button {
                let link = typed
                typed = ""
                press(Name.link, .code(link))
            } label: { Text.hairSpaced(Text("Continue")) }
                .disabled(!screen.can(Name.link) || typed.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                .accessibilityIdentifier(Name.link)
            if screen.button(Name.project) != nil {
                Button { press(Name.project, nil) } label: { Text("Back to cbb.tools") }
                    .disabled(!screen.can(Name.project))
                    .accessibilityIdentifier(Name.project)
            }
        } header: {
            Text("Another server")
        } footer: {
            Text("A server of your own prints its link and QR code when it starts.").fixedSize(horizontal: false, vertical: true)
        }
    }

    /// What the change means, before the person says yes.
    private var next: some View {
        Section {
            LabeledContent { Text(verbatim: at.next.project ? "cbb.tools" : at.next.address).textSelection(.enabled) } label: { Text("New server") }
            Text("Every device of the group moves to this server. One that is off now moves once it meets the group on the local network, or while the earlier server still runs.")
                .fixedSize(horizontal: false, vertical: true)
            if screen.hasWait, screen.waits != .engine {
                HStack(spacing: Tokens.spacingSmall) {
                    ProgressView().controlSize(.small)
                    screen.waits == .server ? Text("Connecting to the server…") : MoveView.waiting(screen.wait.what)
                }
                .accessibilityElement(children: .combine)
                .accessibilityIdentifier("SV.wait")
            }
            Button { press(Name.change, nil) } label: { Text.hairSpaced(Text("Change the server")) }
                .disabled(!screen.can(Name.change))
                .accessibilityIdentifier(Name.change)
            Button(role: .cancel) { press(Name.stay, nil) } label: { Text.hairSpaced(Text("Cancel")) }
                .disabled(!screen.can(Name.stay))
                .accessibilityIdentifier(Name.stay)
        } header: {
            Text("Change the group's server?")
        }
    }
}

/// The server as a person names it: the project's own by its site.
func serverName(_ server: Cbb_Api_V1_Endpoint) -> String {
    server.project || server.endpoint.isEmpty ? "cbb.tools" : server.endpoint
}

/// The link of a server, which the system opens in the app too (docs/apps.md,
/// "Links").
func isServerLink(_ text: String) -> Bool { text.lowercased().hasPrefix("cbb://server?") }

/// Why the group stays on its server; nil for another error.
func serverText(_ f: ApiFailure, _ bundle: Bundle) -> String? {
    if f.code == "server_link/start" { return String(localized: "This is not the link of a server.", bundle: bundle) }
    if f.code.hasPrefix("server_link/") { return String(localized: "The link is damaged. Copy it whole again.", bundle: bundle) }
    switch f.code {
    case "server/unreachable": return String(localized: "The server does not answer. The group stays on its server.", bundle: bundle)
    case "server/another": return String(localized: "Another server answers at this address: its fingerprint is not that of the link.", bundle: bundle)
    case "server/old_http", "server/broken": return String(localized: "There is no CBB server at this address, or its web server is not set up right.", bundle: bundle)
    case "server/full": return String(localized: "The server has no room left.", bundle: bundle)
    default: return nil
    }
}
