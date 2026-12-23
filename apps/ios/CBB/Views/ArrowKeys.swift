// SPDX-License-Identifier: AGPL-3.0-only

import SwiftUI
import UIKit

/// The hardware keyboard of the devices on a big screen: the arrow keys move
/// the choice by one device for a press, Escape closes the card. Stands
/// behind the devices; its view is the window's first responder while no
/// text field is, so each key has one handler, and the system's focus
/// movement does not take the arrows as well.
struct ArrowKeys: UIViewRepresentable {
    /// The way back to the keys after a tap on a device.
    @MainActor final class Holder {
        fileprivate weak var view: KeysView?
        func take() { view?.becomeFirstResponder() }
    }

    let holder: Holder
    /// Whether the arrow keys move the choice now, and Escape closes a card.
    let arrows: Bool, escape: Bool
    let move: (Int) -> Void, close: () -> Void
    @Environment(\.layoutDirection) private var direction

    /// The device a step away from the chosen one, or the first or last one
    /// while none is chosen; the ends have nothing past them.
    static func step<ID: Equatable>(_ by: Int, from chosen: ID?, in ids: [ID]) -> ID? {
        guard let at = chosen.flatMap(ids.firstIndex(of:)) else { return by > 0 ? ids.first : ids.last }
        return ids[max(0, min(ids.count - 1, at + by))]
    }

    func makeUIView(context: Context) -> KeysView {
        let view = KeysView()
        holder.view = view
        return view
    }

    func updateUIView(_ view: KeysView, context: Context) {
        holder.view = view
        (view.arrows, view.escape, view.move, view.close) = (arrows, escape, move, close)
        view.mirrored = direction == .rightToLeft
    }

    final class KeysView: UIView {
        var arrows = false, escape = false, mirrored = false
        var move: (Int) -> Void = { _ in }, close: () -> Void = {}

        override init(frame: CGRect) {
            super.init(frame: frame)
            backgroundColor = .clear
            focusEffect = nil
            // The search field takes the keys while it is edited; they come
            // back when nothing else took them.
            NotificationCenter.default.addObserver(self, selector: #selector(editingEnded), name: UITextField.textDidEndEditingNotification, object: nil)
        }

        @available(*, unavailable) required init?(coder: NSCoder) { fatalError("made in code only") }

        override var canBecomeFirstResponder: Bool { true }
        override var canBecomeFocused: Bool { true }

        override func didMoveToWindow() {
            super.didMoveToWindow()
            if window != nil { becomeFirstResponder() }
        }

        /// Key commands with priority over the system's own use of the same
        /// keys. A press reaches them wherever it comes from, a keyboard or
        /// a UI test. None while a sheet covers the devices.
        override var keyCommands: [UIKeyCommand]? {
            guard window?.rootViewController?.presentedViewController == nil else { return nil }
            var keys: [UIKeyCommand] = []
            if arrows {
                keys += [UIKeyCommand.inputLeftArrow, UIKeyCommand.inputUpArrow, UIKeyCommand.inputRightArrow, UIKeyCommand.inputDownArrow]
                    .map { UIKeyCommand(input: $0, modifierFlags: [], action: #selector(arrow)) }
            }
            if escape { keys.append(UIKeyCommand(input: UIKeyCommand.inputEscape, modifierFlags: [], action: #selector(escaped))) }
            for key in keys {
                key.wantsPriorityOverSystemBehavior = true
                // `mirrored` says which arrow goes on from right to left.
                key.allowsAutomaticMirroring = false
                // Before iPadOS 26 the system repeats the key while it is held.
                if #available(iOS 26, *) { key.repeatBehavior = .nonRepeatable }
            }
            return keys
        }

        @objc func arrow(_ key: UIKeyCommand) {
            switch key.input {
            case UIKeyCommand.inputUpArrow: move(-1)
            case UIKeyCommand.inputDownArrow: move(1)
            case UIKeyCommand.inputLeftArrow: move(mirrored ? 1 : -1)
            default: move(mirrored ? -1 : 1)
            }
        }

        @objc func escaped(_ key: UIKeyCommand) { close() }

        @objc private func editingEnded(_ note: Notification) {
            guard window != nil, (note.object as? UIView)?.window === window else { return }
            // After the field that takes over, if one does, is first.
            DispatchQueue.main.async { [weak self] in
                guard let self, !(UIResponder.first is any UITextInput) else { return }
                becomeFirstResponder()
            }
        }
    }
}

private extension UIResponder {
    private static weak var found: UIResponder?

    /// The app's first responder.
    static var first: UIResponder? {
        found = nil
        UIApplication.shared.sendAction(#selector(UIResponder.tellFirst), to: nil, from: nil, for: nil)
        return found
    }

    @objc func tellFirst() { UIResponder.found = self }
}
