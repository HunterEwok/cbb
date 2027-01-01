// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// Where a button of a notice leads.
enum NoticesWay: Equatable {
    /// AD with the new device that waits.
    case answer(request: String)
    /// LV: the change of the main device was not this person's.
    case leave
    case move
    /// DC of the device with this ID in hex.
    case device(String)
}

/// The notices of the screen NT (docs/scenario.md), over the devices on Home:
/// each in a sentence, with what it leads to. The iPhone app and the Mac app
/// share this file.
struct NoticesCard<Extra: View>: View {
    let screen: SharedScreen
    /// Why the last step did not work, in the app's words.
    let problem: String?
    /// The devices' names by their IDs in hex.
    let names: [String: String]
    let bundle: Bundle
    /// Opens the screen that a notice leads to.
    let go: (NoticesWay) -> Void
    let press: (String, Cbb_Api_V1_ScreenPress.OneOf_With?) -> Void
    /// What only this app does about a notice.
    @ViewBuilder let extra: (Cbb_Api_V1_Notice) -> Extra

    @Environment(\.palette) private var palette
    @State private var notMe = false
    @State private var erases: Cbb_Api_V1_Notice?
    @State private var rid: Cbb_Api_V1_Notice?
    @State private var pin = ""

    private typealias Name = Screens.NT

    var body: some View {
        let rows = screen.notices.notices
        if !rows.isEmpty || problem != nil {
            VStack(alignment: .leading, spacing: Tokens.spacingMedium) {
                ForEach(rows, id: \.notice.id) { row($0) }
                if screen.waits == .card {
                    HStack(spacing: Tokens.spacingSmall) {
                        ProgressView().controlSize(.small)
                        MoveView.waiting(.card).fixedSize(horizontal: false, vertical: true)
                    }
                    .accessibilityElement(children: .combine)
                    .accessibilityIdentifier("NT.wait")
                }
                if let problem {
                    Text(verbatim: problem)
                        .foregroundStyle(palette.danger)
                        .textSelection(.enabled)
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityIdentifier("NT.problem")
                }
            }
            .padding(Tokens.spacingMedium)
            .frame(maxWidth: .infinity, alignment: .leading)
            .glassCard()
            .alert(Text("Someone has the group's recovery key"), isPresented: $notMe) {
                Button(role: .destructive) { go(.leave) } label: { Text("Leave the group") }
                Button(role: .cancel) {} label: { Text("Cancel") }
            } message: {
                Text("Only the recovery key changes the main device, and nothing undoes it. Leave the group on each of your devices, then make a new group and join them to it.")
            }
            .alert(Text("Erase the recovery key from the YubiKey?"), isPresented: shown($erases), presenting: erases) { n in
                SecureField(text: $pin) { Text("The YubiKey's PIN") }
                Button(role: .destructive) { erase(n) } label: { Text("Erase") }
                Button(role: .cancel) { pin = "" } label: { Text("Cancel") }
            } message: { n in
                Text("The recovery key that you used goes from the YubiKey \(n.args["yubikey"] ?? ""). The new recovery key stays good.")
            }
            .alert(Text("Is the recovery key that you used gone?"), isPresented: shown($rid), presenting: rid) { n in
                Button(role: .destructive) { press(Name.gone, of(n)) } label: { n.args["yubikey"] == nil ? Text("The sheet is destroyed") : Text("The YubiKey is gone") }
                Button(role: .cancel) {} label: { Text("Cancel") }
            } message: { _ in
                Text("CBB asks about it no more. Whoever finds that key can take the group of its time over.")
            }
        }
    }

    private func shown(_ of: Binding<Cbb_Api_V1_Notice?>) -> Binding<Bool> { Binding { of.wrappedValue != nil } set: { if !$0 { of.wrappedValue = nil } } }

    private func of(_ n: Cbb_Api_V1_Notice, card: Cbb_Api_V1_ProcessAnswer.Card? = nil) -> Cbb_Api_V1_ScreenPress.OneOf_With {
        var of = Cbb_Api_V1_ScreenPress.OfNotice()
        of.id = n.id
        if let card { of.card = card }
        return .notice(of)
    }

    private func erase(_ n: Cbb_Api_V1_Notice) {
        var card = Cbb_Api_V1_ProcessAnswer.Card()
        card.pin = pin
        pin = ""
        press(Name.erase, of(n, card: card))
    }

    // MARK: A notice

    private func row(_ row: Cbb_Api_V1_NoticesScreen.Row) -> some View {
        let n = row.notice
        return VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
            HStack(alignment: .firstTextBaseline) {
                Label {
                    Text(verbatim: noticeText(row, names: names, bundle)).fixedSize(horizontal: false, vertical: true)
                } icon: { Image(systemName: "info.circle") }
                    .foregroundStyle(palette.text)
                Spacer(minLength: Tokens.spacingSmall)
                if row.buttons.contains(Name.close) {
                    Button { press(Name.close, of(n)) } label: {
                        Image(systemName: "xmark")
                            .frame(minWidth: Self.target, minHeight: Self.target)
                            .contentShape(Rectangle())
                            .accessibilityLabel(Text("Close"))
                    }
                    .buttonStyle(.plain)
                    .foregroundStyle(palette.textDim)
                    .disabled(!screen.can(Name.close))
                    .help(Text("Close"))
                    .accessibilityIdentifier(Name.close)
                }
            }
            let others = row.buttons.filter { $0 != Name.close }
            if !others.isEmpty {
                // Under one another where a line is too short for them.
                ViewThatFits(in: .horizontal) {
                    HStack(spacing: Tokens.spacingSmall) { ForEach(others, id: \.self) { button($0, n) } }
                    VStack(alignment: .leading, spacing: Tokens.spacingSmall) { ForEach(others, id: \.self) { button($0, n) } }
                }
            }
            extra(n)
        }
    }

    /// What a finger hits, or the pointer.
    private static var target: CGFloat {
        #if os(iOS)
        44
        #else
        28
        #endif
    }

    private func button(_ name: String, _ n: Cbb_Api_V1_Notice) -> some View {
        Button { act(name, n) } label: { title(name, n) }
            .buttonStyle(GlassButtonStyle())
            .disabled(!screen.can(name))
            .accessibilityIdentifier(name)
    }

    private func title(_ name: String, _ n: Cbb_Api_V1_Notice) -> Text {
        switch name {
        case Name.notMe: Text.hairSpaced(Text("This wasn't me"))
        case Name.answer: Text("Answer")
        case Name.erase: Text("Erase from the YubiKey")
        case Name.gone: n.args["yubikey"] == nil ? Text("The sheet is destroyed") : Text("The YubiKey is gone")
        case Name.move: Text("Move the group")
        default: Text("Open the device")
        }
    }

    private func act(_ name: String, _ n: Cbb_Api_V1_Notice) {
        switch name {
        case Name.notMe: notMe = true
        case Name.answer: go(.answer(request: n.args["request"] ?? ""))
        case Name.erase: erases = n
        case Name.gone: rid = n
        case Name.move: go(.move)
        default: go(.device(n.args["device"] ?? ""))
        }
    }
}

/// A notice in a sentence.
func noticeText(_ row: Cbb_Api_V1_NoticesScreen.Row, names: [String: String], _ bundle: Bundle) -> String {
    let n = row.notice, device = row.device
    switch n.kind {
    case "change_arriving":
        return String(localized: "A change of the group's main device is on its way.", bundle: bundle)
    case "asks_to_join":
        return String(localized: "\(device) asks to join the group. Forwarded by \(n.args["by"] ?? "").", bundle: bundle)
    case "device_left":
        return String(localized: "\(device) left the group.", bundle: bundle)
    case "action_refused", "action_no_answer", "cancel_refused":
        // Of an action on a device whose card is closed now.
        let code = n.args["code"] ?? ""
        let why = n.kind == "cancel_refused" ? "stays" : code.hasPrefix("command/") ? String(code.dropFirst("command/".count)) : n.kind == "action_refused" ? "" : "late"
        return commandText(why, on: device, bundle)
    case "admins_chip_key":
        // The group moved here, and its admins added devices alone before.
        return String(localized: "The owner key is in the security chip of this device, so you confirm each device yourself.", bundle: bundle)
    case "recovery_not_saved":
        return String(localized: "The group's recovery key is not saved yet: without it, losing this device means making the group again.", bundle: bundle)
    case "root_changed":
        return String(localized: "\(n.args["name"] ?? "") is now the group's main device, in place of \(n.args["from"] ?? "").", bundle: bundle)
    case "group_conflict":
        return String(localized: "There are two different states of this group, so somebody may have a copy of its owner key. Move the group with its recovery key: that makes a new one.", bundle: bundle)
    case "device_key_copied":
        return String(localized: "The key of \(device) was copied: another device uses it too. CBB exchanges nothing with it. Remove it on the main device, then add it again.", bundle: bundle)
    case "refused":
        return refusedText(n, names: names, bundle)
    default:
        return usedKeyText(n.kind, n.args, bundle) ?? n.kind
    }
}

/// The command of another device that this computer refused, for a switch that
/// its user can turn on here.
func refusedText(_ n: Cbb_Api_V1_Notice, names: [String: String], _ bundle: Bundle) -> String {
    let by = n.args["by"].map { names[$0] ?? $0 } ?? ""
    switch n.args["why"] ?? "" {
    case "paste_off": return String(localized: "\(by) tried to paste here, and remote paste is off on this computer.", bundle: bundle)
    case "enter_off": return String(localized: "\(by) tried to paste with Enter or line breaks, which this computer does not take.", bundle: bundle)
    case "console_off": return String(localized: "\(by) tried to paste into a text console, and pasting into consoles is off on this computer.", bundle: bundle)
    case "app_closed": return String(localized: "\(by) tried to paste here while the CBB app was closed or could not type. Keep it open and allowed in Accessibility.", bundle: bundle)
    case "action_off": return String(localized: "\(by) asked for a quick action that is off here.", bundle: bundle)
    case "action_key_in_file": return String(localized: "\(by) asked for a quick action that runs here only for devices whose keys are in hardware.", bundle: bundle)
    default: return String(localized: "This computer refused a command from \(by).", bundle: bundle)
    }
}
