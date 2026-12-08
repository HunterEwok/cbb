// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI
import UIKit

/// No group yet: settings and the language at the top, the name, and the
/// ways in: Create a group (this phone becomes its root and shows the
/// recovery sheet; Home then offers Add a device), Join a group (the camera, or this phone's QR code and six digits),
/// Join with an invitation (from afar: its QR code, file or text, accepted
/// or declined first), and Restore a group with the recovery key, small
/// (docs/apps.md, Start).
struct StartView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette
    @State private var adding = false
    @State private var invited = false
    @State private var settings = false
    @State private var restoring = false
    /// The way in that waits for the notice of what a device allows.
    @State private var notice: Way?
    @AppStorage(JoinNotice.key) private var noticeHidden = false

    private enum Way: Identifiable {
        case code, invitation
        var id: Self { self }
    }
    @Environment(\.horizontalSizeClass) private var sizeClass
    @AppStorage(LanguageChoice.key) private var language = LanguageChoice.system

    var body: some View {
        // A scroll view as tall as the screen: at the largest text sizes and
        // in the longer languages the screen scrolls instead of squeezing
        // or cutting off its texts.
        GeometryReader { screen in
            ScrollView {
                content
                    // A column a hand's width on a big screen, as a phone's.
                    .frame(maxWidth: Tokens.readableWidth)
                    .padding(Tokens.spacingLarge)
                    // Room under the last row, Restore a group, for its text
                    // to grow at larger sizes (in Hindi it doubles) without
                    // meeting the screen's lower edge.
                    .padding(.bottom, 3 * Tokens.spacingLarge)
                    .frame(maxWidth: .infinity, minHeight: screen.size.height)
            }
            .scrollBounceBehavior(.basedOnSize)
        }
        .task { model.prepare() }
        .sheet(isPresented: $adding) { AddDeviceView() }
        // A link opened in the app (AppModel.open): a joining device's code
        // opens Add a device, a window's link the join screen.
        .onChange(of: model.linkedJoiner, initial: true) { _, j in if j != nil { adding = true } }
        .onChange(of: model.linkedWindow, initial: true) { _, w in if w != nil { join(.code) } }
        .sheet(isPresented: $invited) { InvitationView() }
        .sheet(isPresented: $restoring) { RestoreGroupView() }
        // The group just made: its recovery sheet, once; Home comes after.
        .fullScreenCover(item: Binding(get: { adding ? nil : model.newSheet.map(NewSheet.init) }, set: { if $0 == nil { model.sheetKept() } })) { s in
            RecoverySheetView(sheet: s.sheet, group: model.group.groupTag, made: Date()) { model.sheetKept() }
        }
        .sheet(item: $notice) { way in
            JoinNotice(go: { notice = nil; enter(way) }, cancel: { notice = nil })
        }
        .sheet(item: $model.pendingInvite) { p in InvitationAnswerView(invite: p) }
        // Settings cover the whole screen on an iPad, as a sheet does on a
        // phone: a sheet in the middle of an iPad's screen cut its list's
        // last row at its lower edge, in view.
        .sheet(isPresented: Binding(get: { settings && sizeClass != .regular }, set: { settings = $0 })) { settingsPage }
        .fullScreenCover(isPresented: Binding(get: { settings && sizeClass == .regular }, set: { settings = $0 })) { settingsPage }
    }

    private struct NewSheet: Identifiable {
        let sheet: RecoverySheet
        var id: String { sheet.qr }
    }

    /// Joins the way chosen, after the notice unless it was hidden.
    private func join(_ way: Way) {
        if noticeHidden { enter(way) } else { notice = way }
    }

    private func enter(_ way: Way) {
        switch way {
        case .code: model.startJoining()
        case .invitation:
            // The notice's sheet goes first; the invitation's opens after.
            DispatchQueue.main.async { invited = true }
        }
    }

    private var settingsPage: some View {
        NavigationStack {
            SettingsView()
                .toolbar {
                    ToolbarItem(placement: .confirmationAction) { Button("Done") { settings = false } }
                }
        }
    }

    private var content: some View {
        VStack(spacing: Tokens.spacingLarge) {
            HStack {
                Menu {
                    Picker(selection: $language) {
                        ForEach(LanguageChoice.allCases) { Text(verbatim: $0.title).tag($0) }
                    } label: { Text("Language") }
                } label: {
                    Image(systemName: "globe")
                        .font(.title3)
                        .foregroundStyle(palette.text)
                        .glassCircle()
                }
                .accessibilityLabel(Text("Language"))
                Spacer()
                Button { settings = true } label: {
                    Image(systemName: "gearshape")
                        .font(.title3)
                        .foregroundStyle(palette.text)
                        .glassCircle()
                }
                .accessibilityLabel(Text("Settings"))
            }
            Spacer()
            Text("CBB")
                .font(.system(.largeTitle, design: .monospaced).weight(.bold))
                .foregroundStyle(palette.accent)
                // WCAG's large text, for ReadersUITests' contrast (3:1).
                .accessibilityIdentifier("largeText")
            // Bold at title 3 (20 points), WCAG's large text, as the
            // accent stays at 3:1 over the background's glow, not at 4.5:1.
            Text(verbatim: "Connect Beyond Borders")
                .font(.system(.title3, design: .monospaced).weight(.bold))
                .foregroundStyle(palette.accent)
                .accessibilityIdentifier("largeText")
            Text("One clipboard for this phone and your computers.")
                .multilineTextAlignment(.center)
                .foregroundStyle(palette.textDim)
            Spacer()
            Button { Task { await model.createGroup() } } label: {
                if model.busy { ProgressView() } else { Text("Create a group") }
            }
            .buttonStyle(AccentButtonStyle())
            .disabled(model.busy)
            // An iPad may make the group as a phone does; the group's key is
            // best on the device that is always at hand.
            if UIDevice.current.userInterfaceIdiom == .pad {
                Text("The device that makes the group holds its main key: best one that is always with you, such as your phone.")
                    .font(.footnote)
                    .multilineTextAlignment(.center)
                    .foregroundStyle(palette.textDim)
                    // Wraps instead of standing on one clipped line.
                    .fixedSize(horizontal: false, vertical: true)
            }
            Button { join(.code) } label: { Text("Join a group") }
                .buttonStyle(GlassButtonStyle())
            Button { join(.invitation) } label: { Text("Join with an invitation") }
                .buttonStyle(GlassButtonStyle())
            // The recovery key, small (ST9): the group comes back on this
            // phone without joining it first.
            Button { restoring = true } label: {
                // The whole row is the tap target, at least 44 points high;
                // the text keeps its own height, so tall scripts and the
                // largest text wrap instead of being clipped.
                Text("Restore a group")
                    .multilineTextAlignment(.center)
                    .padding(.vertical, 10)
                    .frame(maxWidth: .infinity, minHeight: 44)
                    .contentShape(Rectangle())
            }
                .font(.callout)
                .foregroundStyle(palette.accent)
                .disabled(model.busy)
            // Why the phone is here again, as when the group removed it.
            if let message = model.message {
                Text(message)
                    .font(.footnote)
                    .multilineTextAlignment(.center)
                    .foregroundStyle(palette.textDim)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
    }
}

