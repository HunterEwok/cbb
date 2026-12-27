// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI

/// Said once, on the first Home: what you copy goes out as the app opens,
/// once iOS lets the app read the clipboard without asking each time.
/// "Allow" asks iOS once, so that Settings, CBB lists "Paste from Other
/// Apps", and opens Settings there; "Later" leaves the system's paste
/// button on Home (docs/apps.md, Home).
struct PasteNote: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette

    var body: some View {
        VStack(spacing: Tokens.spacingLarge) {
            Spacer()
            Image(systemName: "doc.on.clipboard")
                .font(.system(size: 56))
                .foregroundStyle(palette.accent)
                .accessibilityHidden(true)
            Text("Send what you copy by itself")
                .font(.title2.weight(.semibold))
                .multilineTextAlignment(.center)
            Text("Copy something, open CBB, and it goes to your other devices. In Settings, CBB, set Paste from Other Apps to Allow, so that iOS does not ask each time.")
                .multilineTextAlignment(.center)
                .foregroundStyle(palette.textDim)
            Spacer()
            Button { Task { await model.askForClipboard() } } label: { Text("Allow in Settings") }
                .buttonStyle(AccentButtonStyle())
            Button { model.declineClipboard() } label: { Text("Later") }
                .buttonStyle(GlassButtonStyle())
        }
        .padding(Tokens.spacingLarge)
        .sheetBackground()
        .interactiveDismissDisabled()
    }
}

/// A remote invitation for a device far away (docs/protocol.md, section
/// 12), from Home's +: on an admin phone, the button that opens it through
/// the group's server,
/// its QR code, which the new device scans, its file to share as the
/// fallback, and the question about the device that used it, with the
/// fingerprint to compare. Elsewhere it says who makes one.
struct InviteSheet: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.palette) private var palette
    @Environment(\.themeStyle) private var style

    var body: some View {
        NavigationStack {
            Form {
                if model.isRoot {
                    Section {
                        if let invite = model.invite {
                            if let image = QRImage.make(invite.text) {
                                Image(uiImage: image)
                                    .interpolation(.none)
                                    .resizable()
                                    .scaledToFit()
                                    .frame(maxWidth: 260)
                                    .padding(Tokens.spacingMedium)
                                    .background(Color.white, in: RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
                                    .frame(maxWidth: .infinity)
                                    .accessibilityLabel(Text("The invitation's QR code"))
                            }
                            Text("The invitation is open until \(invite.expires.formatted(date: .omitted, time: .shortened)). Show or send its QR code only to the person who joins; its file is the fallback.")
                                .font(.footnote)
                                .foregroundStyle(palette.textDim)
                            if invite.ownServer {
                                Text("The invitation holds the secret path of your group's own server too: whoever has it can use that server.")
                                    .font(.footnote)
                                    .foregroundStyle(palette.textDim)
                            }
                            ShareLink(item: invite.file) { Text("Share the invitation") }
                            Button(role: .destructive) { model.cancelInvite() } label: { Text("Cancel the invitation") }
                        } else {
                            Button { Task { await model.openInvite() } } label: { Text("Make an invitation") }
                        }
                        if let note = model.inviteNote {
                            Text(verbatim: note).font(.caption).foregroundStyle(palette.textDim)
                        }
                    } footer: {
                        Text("On a new phone, open CBB, tap Join with an invitation and scan the code. On a computer, run cbb pair -invite with the file. It works once, for an hour, while this app is open.")
                    }
                    .listRowBackground(palette.surface)
                } else {
                    Section {
                        Text("Send the invitation from the group's main device.")
                    }
                    .listRowBackground(palette.surface)
                }
            }
            .scrollContentBackground(.hidden)
            .sheetBackground()
            .navigationTitle(Text("Send an invitation"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button { dismiss() } label: { Text("Done") } }
            }
            // The code lets whoever sees it ask to join.
            .shielded()
            .alert(Text("Admit \(model.invite?.request?.name ?? "")?"), isPresented: Binding(
                get: { model.invite?.request != nil }, set: { if !$0 { model.answer(false) } }
            )) {
                Button { model.answer(true) } label: { Text("Admit") }
                Button(role: .cancel) { model.answer(false) } label: { Text("Not this one") }
            } message: {
                Text("A device (\(DeviceSays.kind(model.invite?.request?.kind ?? .unspecified))) used the invitation. Admit it only if the device shows the same fingerprint:\n\n\(model.invite?.request?.fingerprint ?? "")")
            }
        }
    }
}
