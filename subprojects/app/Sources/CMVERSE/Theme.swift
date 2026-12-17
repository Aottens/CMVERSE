import AppKit
import SwiftUI

// UI-01..04, UI-13. Colours, type and *off* live here and nowhere else.
// Origin: CMDMX's `Theme.swift` (2026-12-16), without its group hues and magenta. The app has its own dark and day
// theme and never follows the Mac's appearance. Colour means state only (UI-03).

struct Theme {
    let chassis, panel, bg, surf, surf2, line, line2: Color
    let fg, fg2, fg3: Color
    /// The search field: near-black, white in the day theme.
    let field: Color
    let red, blue, green, amber, cyan, violet: Color
    /// The one dim level of everything that is off (UI-13).
    let disabled = 0.3

    static let dark = Theme(
        chassis: Color(hex: 0x08090A), panel: Color(hex: 0x16181A), bg: Color(hex: 0x121314),
        surf: Color(hex: 0x1A1C1E), surf2: Color(hex: 0x222427), line: Color(hex: 0x2A2C2F), line2: Color(hex: 0x3A3D41),
        fg: Color(hex: 0xD8DADC), fg2: Color(hex: 0x8A8E93), fg3: Color(hex: 0x55595E), field: Color(hex: 0x0B0C0D),
        red: Color(hex: 0xE5484D), blue: Color(hex: 0x3E8EF7), green: Color(hex: 0x46A758),
        amber: Color(hex: 0xF5A524), cyan: Color(hex: 0x3FB7D9), violet: Color(hex: 0x8E4EC6))

    static let day = Theme(
        chassis: Color(hex: 0xC4C7CB), panel: Color(hex: 0xDFE1E3), bg: Color(hex: 0xE9EAEB),
        surf: Color(hex: 0xF7F7F8), surf2: Color(hex: 0xFFFFFF), line: Color(hex: 0xC9CBCE), line2: Color(hex: 0xA9ACB0),
        fg: Color(hex: 0x111213), fg2: Color(hex: 0x4D5156), fg3: Color(hex: 0x9A9EA3), field: Color(hex: 0xFFFFFF),
        red: Color(hex: 0xD1242F), blue: Color(hex: 0x0B63D6), green: Color(hex: 0x1F7A35),
        amber: Color(hex: 0xB36B00), cyan: Color(hex: 0x0A7EA4), violet: Color(hex: 0x8E4EC6))

    /// Inside a picture of a screen black and white are the picture's own, in both themes.
    static let pictureBlack = Color(hex: 0x000000)
    static let pictureWhite = Color(hex: 0xFFFFFF)

    /// A colour at the off level, for the parts of a control that are off while the rest stays readable.
    func dim(_ color: Color) -> Color { color.opacity(disabled) }
}

extension Color {
    init(hex: UInt32) {
        self.init(red: Double((hex >> 16) & 0xFF) / 255, green: Double((hex >> 8) & 0xFF) / 255, blue: Double(hex & 0xFF) / 255)
    }
}

private struct ThemeKey: EnvironmentKey { static let defaultValue = Theme.dark }

extension EnvironmentValues {
    var theme: Theme {
        get { self[ThemeKey.self] }
        set { self[ThemeKey.self] = newValue }
    }
}

let radius: CGFloat = 2

/// Type (UI-02): three sizes, and `go` for the one word GO.
enum Typo {
    static let small: CGFloat = 10
    static let body: CGFloat = 12
    static let large: CGFloat = 16
    static let go: CGFloat = 24

    /// Condensed SF Pro for names and titles.
    static func legend(_ size: CGFloat = body, _ weight: Font.Weight = .medium) -> Font {
        .system(size: size, weight: weight).width(.condensed)
    }
    /// SF Mono with even digits for every number and time.
    static func mono(_ size: CGFloat = body, _ weight: Font.Weight = .regular) -> Font {
        .system(size: size, weight: weight, design: .monospaced).monospacedDigit()
    }
    /// The type of a picture of a screen: any size, it is the layout's.
    static func picture(_ size: CGFloat) -> Font { .system(size: max(size, 1), weight: .semibold) }
    /// For the clock, which is an AppKit label.
    static func nsMono(_ size: CGFloat = body) -> NSFont { .monospacedDigitSystemFont(ofSize: size, weight: .regular) }
}

/// 1 px separators between flush zones.
struct HLine: View {
    @Environment(\.theme) private var t
    var body: some View { Rectangle().fill(t.line).frame(height: 1) }
}

struct VLine: View {
    @Environment(\.theme) private var t
    var body: some View { Rectangle().fill(t.line).frame(width: 1) }
}

private struct Off: ViewModifier {
    @Environment(\.theme) private var t
    let reason: String?
    let dimmed: Bool

    @ViewBuilder func body(content: Content) -> some View {
        if let reason {
            content.disabled(true).opacity(dimmed ? t.disabled : 1).help(reason)
        } else {
            content
        }
    }
}

/// A button that is only its label. SwiftUI's `.plain` dims a disabled label by itself, so off would be fainter than UI-13's level.
struct FlatButton: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View { configuration.label }
}

extension View {
    /// UI-13: with a reason the control is off: it does nothing, is dimmed to the one level and says why in its help tag.
    /// `dimmed: false` is for a control that colours its own off parts (see `Theme.dim`). `nil` does nothing.
    func off(_ reason: String?, dimmed: Bool = true) -> some View { modifier(Off(reason: reason, dimmed: dimmed)) }
}
