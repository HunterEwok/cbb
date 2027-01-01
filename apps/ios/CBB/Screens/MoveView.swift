// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// The screen MV: the group moves to this device, or comes back on it
/// (docs/scenario.md). It draws what the shared logic says (docs/screens.md)
/// and decides nothing. Each control has the name of its button as its
/// accessibility identifier. The new recovery key has a view of its own in
/// each app. The iPhone app and the Mac app share this file.
struct MoveView: View {
    let screen: SharedScreen
    /// Why the last step did not work, in the app's words.
    let problem: String?
    let press: (_ button: String, _ with: Cbb_Api_V1_ScreenPress.OneOf_With?) -> Void
    @Environment(\.palette) private var palette
    @State private var typed = RecoveryGrid()
    @State private var pin = ""
    @State private var card = false
    /// The person adds the key of an earlier move.
    @State private var addsEarlier = false
    /// The camera read a code. It rests then, or it would read the same one
    /// again and again.
    @State private var scanned = false

    private typealias Name = Screens.MV
    private var move: Cbb_Api_V1_MoveScreen { screen.move }

    var body: some View {
        Form {
            if let problem {
                Section {
                    Text(verbatim: problem)
                        .foregroundStyle(palette.danger)
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityIdentifier("MV.problem")
                }
            }
            if screen.hasWait {
                Section {
                    HStack(spacing: Tokens.spacingMedium) {
                        ProgressView()
                        Self.waiting(screen.wait.what).fixedSize(horizontal: false, vertical: true)
                    }
                    .accessibilityElement(children: .combine)
                    .accessibilityIdentifier("MV.wait")
                }
            }
            switch move.step {
            case .keysInFile: keysInFile
            case .key: key(sheet: Name.keySheet, card: Name.keyCard)
            case .devices where addsEarlier && screen.button(Name.earlierSheet) != nil: earlier
            case .devices: devices
            default: again
            }
        }
        .formStyle(.grouped)
        .onChange(of: move.step) { forget() }
        .onChange(of: move.again) { forget() }
        .onDisappear { forget() }
    }

    /// No key stays in the fields once the logic has it.
    private func forget() {
        (typed, pin, card, addsEarlier, scanned) = (RecoveryGrid(), "", false, false, false)
    }

    // MARK: The steps

    @ViewBuilder private var again: some View {
        if screen.can(Name.retry) {
            Section { button(Name.retry) { Text("Try again") } }
        }
    }

    private var keysInFile: some View {
        Section {
            button(Name.keysInFile) { Text("Continue") }
        } header: {
            Text("Keep the group's keys in a file?")
        } footer: {
            Text("This computer has no hardware that keeps them. Whoever copies that file can act as the group's main device. A group made on a phone keeps its keys in the phone's hardware.")
        }
    }

    /// The recovery key: the sheet's QR code, its text, or a YubiKey.
    @ViewBuilder private func key(sheet: String, card cardName: String) -> some View {
        let able = screen.can(sheet)
        Section {
            if card {
                SecureField(text: $pin) { Text("The YubiKey's PIN") }
                    .autocorrectionDisabled()
                    #if os(iOS)
                    .keyboardType(.asciiCapable)
                    .textInputAutocapitalization(.never)
                    #endif
                    .accessibilityIdentifier("MV.pin")
                button(cardName, fits: (6...8).contains(pin.utf8.count)) { Text("Use the YubiKey") } with: {
                    var c = Cbb_Api_V1_ProcessAnswer.Card()
                    c.pin = pin
                    pin = ""
                    return .card(c)
                }
            } else {
                if QRScanner.available, scanned {
                    Button { scanned = false } label: { Text("Scan again") }.accessibilityIdentifier("MV.scan")
                } else if QRScanner.available, able {
                    QRScanner { text in
                        guard !scanned else { return }
                        scanned = true
                        var s = Cbb_Api_V1_ProcessAnswer.Sheet()
                        s.qr = text
                        press(sheet, .sheet(s))
                    }
                    .frame(height: 260)
                    .listRowInsets(EdgeInsets())
                }
                RecoveryKeyField($typed)
                button(sheet, fits: !typed.isEmpty) { Text("Continue") } with: {
                    var s = Cbb_Api_V1_ProcessAnswer.Sheet()
                    s.text = typed.text
                    return .sheet(s)
                }
            }
            Button { card.toggle() } label: {
                card ? Text("Use the sheet instead") : Text("Use a YubiKey instead")
            }
            .accessibilityIdentifier("MV.other")
        } footer: {
            keyHint.fixedSize(horizontal: false, vertical: true)
        }
        .disabled(!able)
    }

    private var keyHint: Text {
        #if os(iOS)
        card ? Text("Type the YubiKey's PIN, then hold the YubiKey to the phone or plug it into the USB-C port until it is done.")
            : Text("Scan the code on the group's recovery sheet, or type its text. The key stays on this phone only for this change.")
        #else
        card ? Text("Plug the YubiKey in, type its PIN, then touch it when it blinks.")
            : Text("Type the recovery key from the sheet, or paste its QR code's text. The key stays on this device only for this change.")
        #endif
    }

    @ViewBuilder private var earlier: some View {
        Section {
            Text("If the group moved to the lost main device with this same recovery key, give the key that was made then.")
                .fixedSize(horizontal: false, vertical: true)
        }
        key(sheet: Name.earlierSheet, card: Name.earlierCard)
        Section {
            Button { addsEarlier = false } label: { Text("Back") }.accessibilityIdentifier("MV.back")
        }
    }

    /// Who stays. This device is there without a choice.
    @ViewBuilder private var devices: some View {
        Section {
            if move.older {
                note("The group has changed since this copy was made: a device that was removed meanwhile may be in the list again. Untick it.",
                     "exclamationmark.triangle", "MV.older")
            }
            if move.alone {
                note("No other device of the group answered, so the group may have changed since this copy was made.",
                     "exclamationmark.triangle", "MV.alone")
            }
            if move.again {
                note("The devices that the lost main device added are not in this list. Add them again after the move.",
                     "info.circle", "MV.again")
            }
            ForEach(move.devices, id: \.device.id) { row($0) }
        } header: {
            Text("Who stays in the group")
        } footer: {
            VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                if let copy { Text("The copy of the group: \(copy)").accessibilityIdentifier("MV.copy") }
                Text("An unticked device is removed, and joins again only as a new device.")
            }
            .fixedSize(horizontal: false, vertical: true)
        }
        Section {
            if screen.button(Name.moveAgain) != nil {
                button(Name.moveAgain) {
                    #if os(iOS)
                    Text("Make this phone the main device")
                    #else
                    Text("Make this device the main device")
                    #endif
                }
            } else {
                button(Name.devicesNext) { Text("Continue") }
            }
        }
        if screen.button(Name.earlierSheet) != nil {
            Section {
                Button { addsEarlier = true } label: { Text("Add an earlier key") }
                    .disabled(!screen.can(Name.earlierSheet))
                    .accessibilityIdentifier("MV.earlier")
            }
        }
    }

    private func row(_ row: Cbb_Api_V1_MoveScreen.Row) -> some View {
        Toggle(isOn: Binding(get: { row.stays }, set: { stays in
            var d = Cbb_Api_V1_ScreenPress.DeviceChoice()
            (d.device, d.stays) = (row.device.id, stays)
            press(Name.device, .device(d))
        })) {
            VStack(alignment: .leading) {
                Text(verbatim: row.device.name.isEmpty ? row.device.id.hex : row.device.name)
                Group {
                    if row.main { Text("Main device until now") }
                    if row.me { Text("This device") } else { row.stays ? Text("Stays") : Text("Removed") }
                }
                .font(.footnote)
                .foregroundStyle(palette.textDim)
            }
        }
        .disabled(row.me || !screen.can(Name.device))
        .accessibilityIdentifier(Name.device + "." + row.device.id.hex)
    }

    /// The device that had the copy, and when the main device made it.
    private var copy: String? {
        let made = move.madeMs > 0 ? Date(timeIntervalSince1970: Double(move.madeMs) / 1000).formatted(date: .abbreviated, time: .shortened) : nil
        let parts = [move.from.isEmpty ? nil : move.from, made].compactMap { $0 }
        return parts.isEmpty ? nil : parts.joined(separator: ", ")
    }

    // MARK: Parts

    private func note(_ text: LocalizedStringKey, _ symbol: String, _ id: String) -> some View {
        Label { Text(text).fixedSize(horizontal: false, vertical: true) } icon: { Image(systemName: symbol) }
            .accessibilityElement(children: .combine)
            .accessibilityIdentifier(id)
    }

    /// A button of the logic. `fits`: what the person typed has the form.
    private func button(_ name: String, fits: Bool = true, @ViewBuilder _ label: () -> some View,
                        with: @escaping () -> Cbb_Api_V1_ScreenPress.OneOf_With? = { nil }) -> some View {
        Button { press(name, with()) } label: { label() }
            .disabled(!screen.can(name) || !fits)
            .accessibilityIdentifier(name)
    }

    /// What the screen waits for.
    static func waiting(_ what: Cbb_Api_V1_Screen.Wait.What) -> Text {
        switch what {
        case .copy: return Text("Looking for a copy of the group…")
        case .card:
            #if os(iOS)
            return Text("Keep the YubiKey plugged in, or at the top of the phone. Touch it when it blinks.")
            #else
            return Text("Touch the YubiKey when it blinks, and keep it plugged in until this message goes.")
            #endif
        case .engine: return Text("CBB does not answer. This goes on by itself once it is back.")
        case .move:
            #if os(iOS)
            return Text("Making this phone the main device…")
            #else
            return Text("Making this device the main device…")
            #endif
        default: return Text("One moment…")
        }
    }
}
