// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#if canImport(CBBKit)
import CBBKit
#else
import CBBModel
#endif
import SwiftUI

/// How the exchange stands, as one symbol on a circle: green signal bars, a
/// yellow house while only the local network is on, Wi-Fi in a red
/// prohibition sign while CBB is off, Wi-Fi with a red "!" while something is
/// wrong. The colours are the same in every theme. The iPhone app, the Mac
/// app and the watch share this file.
struct ConnectionMark: View {
    let state: Connection
    var size: CGFloat = 34

    private static let dark = Color(rgb: 0x2B2F36), red = Color(rgb: 0xD92D20)

    var body: some View {
        Canvas { c, area in
            // The signs draw in a box of 37, which the prohibition sign
            // fills; the bars and the house in a box of 24 inside it.
            let small = !state.explained
            let unit = area.width / (small ? 40.8 : 37)
            c.translateBy(x: area.width / 2 - 12 * unit, y: area.height / 2 - 12 * unit)
            c.scaleBy(x: unit, y: unit)
            switch state {
            case .good: Self.line(&c, Self.bars, Color(rgb: 0x0B6B3A), 2.2)
            case .local: Self.line(&c, Self.house, Color(rgb: 0x7A5200), 2.2)
            case .off:
                Self.wifi(&c)
                Self.line(&c, Path(ellipseIn: CGRect(x: -4.6, y: -4.6, width: 33.2, height: 33.2)), Self.red, 2.6)
                Self.line(&c, Path { $0.move(to: CGPoint(x: 0.3, y: 23.7)); $0.addLine(to: CGPoint(x: 23.7, y: 0.3)) }, Self.red, 2.6)
            case .trouble:
                Self.wifi(&c)
                c.fill(Path(ellipseIn: CGRect(x: 6, y: -1, width: 12, height: 12)), with: .color(Self.red))
                Self.line(&c, Path { $0.move(to: CGPoint(x: 12, y: 1.9)); $0.addLine(to: CGPoint(x: 12, y: 5.8)) }, .white, 2)
                c.fill(Self.dot(12, 8.2, 1.05), with: .color(.white))
            }
        }
        .frame(width: size, height: size)
        .background(ground, in: Circle())
        .accessibilityElement()
        .accessibilityLabel(title)
        .accessibilityAddTraits(.isImage)
    }

    private var ground: Color {
        switch state {
        case .good: Color(rgb: 0xDDF3E6)
        case .local: Color(rgb: 0xFFF1C7)
        case .off, .trouble: Color(rgb: 0xFDE3E1)
        }
    }

    /// The symbol in words, for VoiceOver and the pointer's help.
    var title: Text {
        switch state {
        case .good: Text("Connected")
        case .local: Text("Local network only")
        case .off: Text("CBB is off")
        case .trouble: Text("Connection problem")
        }
    }

    private static func line(_ c: inout GraphicsContext, _ path: Path, _ color: Color, _ width: CGFloat) {
        c.stroke(path, with: .color(color), style: StrokeStyle(lineWidth: width, lineCap: .round, lineJoin: .round))
    }

    private static func dot(_ x: CGFloat, _ y: CGFloat, _ r: CGFloat) -> Path {
        Path(ellipseIn: CGRect(x: x - r, y: y - r, width: r * 2, height: r * 2))
    }

    private static func wifi(_ c: inout GraphicsContext) {
        for (x, y, r) in [(3.0, 10.0, 13.0), (6.5, 13.5, 8.0), (9.5, 16.8, 3.5)] { line(&c, arc(x, y, r), dark, 2.2) }
        c.fill(dot(12, 19.8, 1.3), with: .color(dark))
    }

    /// The arc of radius r over the middle, from x to its mirror at 24 - x,
    /// both ends at y.
    private static func arc(_ x: CGFloat, _ y: CGFloat, _ r: CGFloat) -> Path {
        let centre = CGPoint(x: 12, y: y + (r * r - (12 - x) * (12 - x)).squareRoot())
        let half = Angle(radians: Double(asin((12 - x) / r)))
        return Path { $0.addArc(center: centre, radius: r, startAngle: .degrees(-90) - half, endAngle: .degrees(-90) + half, clockwise: false) }
    }

    private static let bars = Path { p in
        for (x, top) in [(4.0, 17.0), (9.0, 13.0), (14.0, 9.0), (19.0, 5.0)] {
            p.move(to: CGPoint(x: x, y: 20))
            p.addLine(to: CGPoint(x: x, y: top))
        }
    }

    private static let house = Path { p in
        p.addLines([CGPoint(x: 3, y: 11), CGPoint(x: 12, y: 4), CGPoint(x: 21, y: 11)])
        p.addLines([CGPoint(x: 5, y: 10), CGPoint(x: 5, y: 20), CGPoint(x: 19, y: 20), CGPoint(x: 19, y: 10)])
    }
}

/// One of the two switches as a round button: the globe for Internet, the
/// power symbol for CBB on this device. Off, the symbol is struck through and
/// the colours stay. VoiceOver reads a switch.
struct RoundSwitch: View {
    enum Kind { case internet, power }

    let kind: Kind
    let on: Bool
    var size: CGFloat = 44, symbol: CGFloat = 22
    let ink: Color, ground: Color
    /// How much of it shows while it is disabled.
    var disabled = 0.4
    let set: (Bool) -> Void

    var body: some View {
        Button { set(!on) } label: {
            Canvas { c, area in
                c.scaleBy(x: area.width / 24, y: area.height / 24)
                let style = StrokeStyle(lineWidth: 2, lineCap: .round)
                c.stroke(kind == .power ? Self.power : Self.globe, with: .color(ink), style: style)
                if !on {
                    c.stroke(Path { $0.move(to: CGPoint(x: 4, y: 4)); $0.addLine(to: CGPoint(x: 20, y: 20)) },
                             with: .color(ink), style: StrokeStyle(lineWidth: 2.4, lineCap: .round))
                }
            }
            .frame(width: symbol, height: symbol)
            .frame(width: size, height: size)
            .background(ground, in: Circle())
            .contentShape(Circle())
        }
        .buttonStyle(RoundSwitchStyle(disabled: disabled))
        .accessibilityRepresentation {
            // The name as a label, not as the switch's text: no text shows,
            // and one laid out in the button's size counts as clipped in
            // Xcode's audit.
            Toggle(isOn: Binding(get: { on }, set: { set($0) })) { EmptyView() }
                .labelsHidden()
                .accessibilityLabel(title)
        }
    }

    var title: Text { kind == .power ? Text(verbatim: "CBB") : Text("Internet") }

    private static let power = Path { p in
        p.move(to: CGPoint(x: 12, y: 3))
        p.addLine(to: CGPoint(x: 12, y: 12))
        // A circle of 8 around (12, 12.3), open at the top.
        let gap = Angle(radians: asin(5.6 / 8.0))
        p.move(to: CGPoint(x: 17.6, y: 6.6))
        p.addArc(center: CGPoint(x: 12, y: 12.31), radius: 8, startAngle: .degrees(-90) + gap, endAngle: .degrees(270) - gap, clockwise: false)
    }

    private static let globe = Path { p in
        p.addEllipse(in: CGRect(x: 3, y: 3, width: 18, height: 18))
        p.addEllipse(in: CGRect(x: 8, y: 3, width: 8, height: 18))
        p.move(to: CGPoint(x: 3, y: 12))
        p.addLine(to: CGPoint(x: 21, y: 12))
    }
}

/// Pale while it is disabled, and a little while it is pressed.
private struct RoundSwitchStyle: ButtonStyle {
    let disabled: Double
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label.opacity(enabled ? (configuration.isPressed ? 0.7 : 1) : disabled)
    }
}
