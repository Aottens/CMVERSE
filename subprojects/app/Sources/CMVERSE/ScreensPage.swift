import SwiftUI

/// OUT-02, OUT-09: every display and the state of each output, in the middle (UI-06).
struct ScreensPage: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient

    var body: some View {
        let displays = engine.state?.displayRows ?? [], outputs = engine.state?.outputRows ?? []
        VStack(spacing: 0) {
            TitleRow(title: Words.displaysTitle, right: nil)
            HLine()
            if displays.isEmpty { Empty(text: Words.noDisplays) }
            ForEach(displays, id: \.number) { d in
                HStack(spacing: 10) {
                    Text(String(d.number)).font(Typo.mono(Typo.body)).foregroundStyle(t.fg3).frame(width: 18, alignment: .leading)
                    Text(d.name).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.fg).lineLimit(1)
                    Text(d.size).font(Typo.mono(Typo.body)).foregroundStyle(t.fg2).lineLimit(1)
                    if let note = d.note { Text(note).font(Typo.legend()).foregroundStyle(d.isProblem ? t.amber : t.fg2).lineLimit(1) }
                    Spacer(minLength: 0)
                    if let output = d.output { Text(output).font(Typo.legend()).foregroundStyle(t.fg2).lineLimit(1) }
                }
                .padding(.horizontal, 10).frame(height: 28)
                .accessibilityElement(children: .combine)
                .accessibilityLabel(Words.displayLabel(d.number, d.name, d.size))
                HLine()
            }
            TitleRow(title: Words.outputsTitle, right: nil)
            HLine()
            if outputs.isEmpty { Empty(text: Words.noOutputs) }
            ForEach(Array(outputs.enumerated()), id: \.offset) { _, o in
                HStack(spacing: 10) {
                    Dot(color: o.standing == .on ? t.green : t.amber, label: o.word).fixedSize()
                        .foregroundStyle(o.standing == .on ? t.green : t.amber)
                    Text(o.name).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.fg).lineLimit(1)
                    Text(o.display).font(Typo.legend()).foregroundStyle(t.fg2).lineLimit(1)
                    Spacer(minLength: 0)
                    Text(o.screens.joined(separator: ", ")).font(Typo.legend()).foregroundStyle(t.fg2).lineLimit(1)
                }
                .padding(.horizontal, 10).frame(height: 28)
                .help(o.why ?? "")
                .accessibilityElement(children: .combine)
                .accessibilityHint(o.why ?? "")
                HLine()
            }
            Spacer(minLength: 0)
        }
        .font(Typo.legend(Typo.body, .regular))
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(t.bg)
        .clipped()
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.screensPage)
    }

    private struct Empty: View {
        @Environment(\.theme) private var t
        let text: String
        var body: some View {
            Text(text).font(Typo.legend()).foregroundStyle(t.fg2).padding(10).frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}
