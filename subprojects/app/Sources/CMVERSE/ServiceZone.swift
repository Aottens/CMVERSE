import SwiftUI

/// UI-05, UI-07: the service, item by item. Headings are small rows; the live item has a green edge and its progress.
struct ServiceZone: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState

    var body: some View {
        VStack(spacing: 0) {
            TitleRow(title: Words.service, right: engine.state.map { Words.items($0.itemCount) })
            HLine()
            ScrollViewReader { proxy in
                ScrollView {
                    LazyVStack(spacing: 0) {
                        if let state = engine.state {
                            ForEach(Array(state.service.items.enumerated()), id: \.offset) { _, item in
                                if item.kind == "heading" {
                                    Heading(title: item.title)
                                } else {
                                    Button { ui.look(at: item.id, in: state) } label: {
                                        Row(item: item, progress: state.progress(item), live: state.isLive(item), past: state.isPast(item),
                                            shown: ui.shown(state)?.id == item.id, far: far(state, item))
                                    }
                                    .buttonStyle(FlatButton())
                                    .id(item.id)
                                    HLine()
                                }
                            }
                        }
                    }
                }
                // UI-07: the item that comes on by itself is in view; one that was clicked is already.
                .onAppear { if let id = engine.state?.shown?.id { proxy.scrollTo(id, anchor: .center) } }
                .onChange(of: engine.state?.shown?.id) { _, id in
                    if let id, ui.looking == nil || ui.looking == id { proxy.scrollTo(id, anchor: .center) }
                }
                // *Go to live*: no further than needed, so that a row that was clicked stays where it is.
                .onChange(of: ui.looking) { _, looking in
                    if looking == nil, let id = engine.state?.shown?.id { proxy.scrollTo(id) }
                }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(t.bg)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.service)
    }

    /// How far the live item is, 0...1.
    private func far(_ state: EngineState, _ item: EngineState.Item) -> CGFloat {
        guard state.isLive(item), let live = state.live, !item.slides.isEmpty else { return 0 }
        return min(1, CGFloat(live.index + 1) / CGFloat(item.slides.count))
    }

    private struct Heading: View {
        @Environment(\.theme) private var t
        let title: String
        var body: some View {
            Text(title).font(Typo.legend(Typo.small, .semibold)).foregroundStyle(t.fg2).textCase(.uppercase).lineLimit(1)
                .padding(.horizontal, 8).frame(maxWidth: .infinity, minHeight: 22, alignment: .leading)
                .background(t.panel)
                .accessibilityAddTraits(.isHeader)
        }
    }

    private struct Row: View {
        @Environment(\.theme) private var t
        let item: EngineState.Item
        let progress: String?
        let live: Bool
        /// Before the live item: darker, its words still readable (UI-15).
        let past: Bool
        /// The item the middle shows: a blue edge, unless it is the live one.
        let shown: Bool
        let far: CGFloat

        var body: some View {
            let missing = item.title.isEmpty
            HStack(spacing: 8) {
                Text(Words.kindTag(item.kind)).font(Typo.mono(Typo.small)).foregroundStyle(t.fg2).frame(width: 28, alignment: .leading)
                VStack(alignment: .leading, spacing: 2) {
                    Text(missing ? Words.missingSong : item.title).font(Typo.legend(Typo.body, .semibold))
                        .foregroundStyle(missing ? t.amber : past ? t.fg2 : t.fg).lineLimit(1)
                    Text(Words.itemLine(item)).font(Typo.mono(Typo.small)).foregroundStyle(t.fg2).lineLimit(1)
                }
                Spacer(minLength: 0)
                if live, let progress {
                    Text(progress).font(Typo.mono(Typo.small)).foregroundStyle(t.green).lineLimit(1).layoutPriority(1)
                }
            }
            .padding(.leading, 8).padding(.trailing, 8)
            .frame(height: 48)
            .background(past ? t.bg : t.surf)
            .overlay(alignment: .leading) { if live { Rectangle().fill(t.green).frame(width: 3) } }
            .overlay(alignment: .bottomLeading) { if live { Rectangle().fill(t.green).frame(height: 2).scaleEffect(x: far, anchor: .leading) } }
            .overlay { if shown && !live { Rectangle().strokeBorder(t.blue, lineWidth: 1) } }
            .contentShape(Rectangle())
            .accessibilityElement(children: .combine)
            .accessibilityLabel(Words.itemLabel(missing ? Words.missingSong : item.title, item.kind, item.slides.count))
            .accessibilityValue(live ? (progress ?? Words.live) : "")
            .accessibilityAddTraits(shown ? .isSelected : [])
        }
    }
}
