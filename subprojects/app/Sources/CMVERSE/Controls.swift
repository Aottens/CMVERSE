import AppKit
import SwiftUI

// Small controls, after CMDMX's `MainScreen.swift` (Dot, BarToggle, RailItem, LayerClock) and `ProgrammerViews.swift` (KeyButton).

/// A dot and a word: never only colour (UI-03).
struct Dot: View {
    @Environment(\.theme) private var t
    let color: Color
    let label: String
    var body: some View {
        HStack(spacing: 5) {
            Circle().fill(color).frame(width: 6, height: 6)
            Text(label).foregroundStyle(t.fg2)
        }
        .accessibilityElement(children: .combine)
    }
}

/// A switch of the status bar. `off` is the reason it does nothing yet.
struct BarToggle: View {
    @Environment(\.theme) private var t
    let title: String
    var on = false
    /// The colour of a switch that is on, when it is not the plain one.
    var tint: Color?
    var off: String?
    var action: () -> Void = {}

    var body: some View {
        Button(action: action) {
            Text(title).font(Typo.legend(Typo.body, .regular)).foregroundStyle(on ? tint ?? t.fg : t.fg2)
                .padding(.horizontal, 7).padding(.vertical, 2)
                .overlay(RoundedRectangle(cornerRadius: radius).strokeBorder(on ? tint ?? t.fg2 : t.line, lineWidth: tint != nil && on ? 2 : 1))
                .contentShape(Rectangle())
        }
        .buttonStyle(FlatButton())
        .off(off)
    }
}

/// A place of the rail: its name and its key. Only the open one is on.
struct RailItem: View {
    @Environment(\.theme) private var t
    let title: String
    let key: String
    /// ⌘ and this; a place that is off keeps its key off with it.
    let shortcut: KeyEquivalent
    var on = false
    var off: String?
    var action: () -> Void = {}

    var body: some View {
        Button(action: action) {
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(Typo.legend(Typo.body)).foregroundStyle(on ? t.fg : t.fg2).lineLimit(1)
                Text(key).font(Typo.mono(Typo.small)).foregroundStyle(t.fg3)
            }
            .padding(.horizontal, 8).padding(.vertical, 5)
            .frame(maxWidth: .infinity, minHeight: 40, alignment: .leading)
            .background(RoundedRectangle(cornerRadius: radius).fill(on ? t.surf2 : Color.clear))
            .overlay(alignment: .leading) { if on { Rectangle().fill(t.fg).frame(width: 2) } }
            .contentShape(Rectangle())
        }
        .buttonStyle(FlatButton())
        .keyboardShortcut(shortcut, modifiers: .command)
        .off(off)
        .accessibilityAddTraits(on ? .isSelected : [])
    }
}

/// A key of the bottom bar, as a cell: its name top left, its key bottom left (UI-12).
struct KeyButton: View {
    @Environment(\.theme) private var t
    let name: String
    let spec: String
    /// What the key does is on now: a red edge and name (LIV-06, LIV-08).
    var armed = false
    var off: String?
    var action: () -> Void = {}

    var body: some View {
        Button(action: action) {
            VStack(alignment: .leading, spacing: 0) {
                Text(name).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(armed ? t.red : t.fg).lineLimit(1)
                Spacer(minLength: 0)
                Text(spec).font(Typo.mono(Typo.small)).foregroundStyle(t.fg3).lineLimit(1)
            }
            .padding(8)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            .background(RoundedRectangle(cornerRadius: radius).fill(t.surf2))
            .overlay(RoundedRectangle(cornerRadius: radius).strokeBorder(armed ? t.red : t.line, lineWidth: armed ? 2 : 1))
            .contentShape(Rectangle())
        }
        .buttonStyle(FlatButton())
        .off(off)
        .accessibilityAddTraits(armed ? .isSelected : [])
    }
}

/// A title row of a zone: 22 high, uppercase, with something small and mono on the right.
struct TitleRow: View {
    static var height: CGFloat { 22 }
    @Environment(\.theme) private var t
    let title: String
    let right: String?
    /// Words in amber before `right`.
    var note: String?
    /// *Go to live* at the very right (UI-08), when the middle is away from the service.
    var goToLive: (() -> Void)?
    /// A small control at the very right, e.g. the service's `+`.
    var trailing: AnyView?

    var body: some View {
        HStack(spacing: 8) {
            HStack(spacing: 8) {
                Text(title).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.fg).textCase(.uppercase).lineLimit(1)
                Spacer(minLength: 0)
                if let note { Text(note).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.amber).lineLimit(1).layoutPriority(1) }
                if let right { Text(right).font(Typo.mono(Typo.small)).foregroundStyle(t.fg2).lineLimit(1).layoutPriority(1) }
            }
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isHeader)
            if let goToLive {
                Button(action: goToLive) {
                    Text(Words.goToLive).font(Typo.legend(Typo.body, .regular)).foregroundStyle(t.green).lineLimit(1)
                        .padding(.horizontal, 7).padding(.vertical, 1)
                        .overlay(Rectangle().strokeBorder(t.green, lineWidth: 1))
                        .contentShape(Rectangle())
                }
                .buttonStyle(FlatButton())
            }
            if let trailing { trailing }
        }
        .padding(.horizontal, 8)
        .frame(height: Self.height)
    }
}

/// A once-a-second label that sets its own string, so a tick costs no SwiftUI update (CMDMX UI-71).
struct LayerClock: NSViewRepresentable {
    let text: (Date) -> String
    let font: NSFont
    let color: NSColor

    final class Coordinator {
        var timer: Timer?
        var text: (Date) -> String = { _ in "" }
        weak var label: NSTextField?
        func tick() {
            let s = text(Date())
            if let l = label, l.stringValue != s { l.stringValue = s }
        }
        deinit { timer?.invalidate() }
    }

    func makeCoordinator() -> Coordinator { Coordinator() }
    func makeNSView(context: Context) -> NSTextField {
        let l = NSTextField(labelWithString: "")
        l.setContentHuggingPriority(.required, for: .horizontal)
        l.setContentCompressionResistancePriority(.required, for: .horizontal)
        let c = context.coordinator
        c.label = l
        let timer = Timer(timeInterval: 1, repeats: true) { [weak c] _ in c?.tick() }
        RunLoop.main.add(timer, forMode: .common)
        c.timer = timer
        return l
    }
    func updateNSView(_ l: NSTextField, context: Context) {
        l.font = font
        l.textColor = color
        context.coordinator.text = text
        context.coordinator.tick()
    }
    static func dismantleNSView(_ l: NSTextField, coordinator: Coordinator) { coordinator.timer?.invalidate() }
    func sizeThatFits(_ proposal: ProposedViewSize, nsView: NSTextField, context: Context) -> CGSize? { nsView.intrinsicContentSize }
}

/// A number that commits on Return; a value `changing` refuses is not sent and the field shows the old one again.
struct NumberField: View {
    let label: String
    let value: Double
    let commit: (Double) -> Void
    @State private var text = ""
    private var shown: String { Self.shown(value) }
    private static func shown(_ v: Double) -> String { v.formatted(.number.precision(.fractionLength(0...3)).grouping(.never)) }

    var body: some View {
        TextField(label, text: $text)
            .textFieldStyle(.roundedBorder).frame(width: 56).multilineTextAlignment(.trailing)
            .onSubmit {
                if let n = Double(text.replacingOccurrences(of: ",", with: ".")), n != value { commit(n) }
                text = shown
            }
            .onAppear { text = shown }
            .onChange(of: value) { _, new in text = Self.shown(new) }
            .accessibilityLabel(label)
    }
}
