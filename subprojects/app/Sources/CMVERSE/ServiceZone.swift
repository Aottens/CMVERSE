import SwiftUI

/// UI-05, UI-07: the service, item by item. Headings are small rows; the live item has a green edge and its progress.
struct ServiceZone: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    /// The heading being asked for: where it goes (nil is the end) and its title.
    @State private var asking = false
    @State private var askBelow: String?
    @State private var headingText = ""

    var body: some View {
        VStack(spacing: 0) {
            TitleRow(title: Words.service, right: engine.state.map { Words.items($0.itemCount) },
                     trailing: engine.state.map { state in
                         AnyView(Menu { entries(state, below: ui.shown(state)?.id) } label: {
                             Text(Words.plus).font(Typo.legend(Typo.large, .semibold)).foregroundStyle(t.fg)
                         }
                         .menuStyle(.borderlessButton).menuIndicator(.hidden).fixedSize()
                         .accessibilityLabel(Words.addItem)
                         .off(engine.commandsOff))
                     })
            HLine()
            ScrollViewReader { proxy in
                ScrollView {
                    LazyVStack(spacing: 0) {
                        if let state = engine.state {
                            ForEach(state.service.items, id: \.id) { item in
                                Group {
                                if item.kind == "heading" {
                                    Heading(title: item.title)
                                } else {
                                    // A tap, not a Button: on the Mac a button keeps a drag from starting (SVC-14).
                                    Row(item: item, progress: state.progress(item), live: state.isLive(item), past: state.isPast(item),
                                        shown: ui.shown(state)?.id == item.id, far: far(state, item))
                                    .onTapGesture { ui.look(at: item.id, in: state) }
                                    .accessibilityAddTraits(.isButton)
                                    .accessibilityAction { ui.look(at: item.id, in: state) }
                                    .id(item.id)
                                    HLine()
                                }
                                }
                                .draggable(item.id)
                                .dropDestination(for: String.self) { dragged, _ in
                                    guard let id = dragged.first, let command = state.dropped(id, on: item.id) else { return false }
                                    engine.send(command)
                                    return true
                                }
                                .contextMenu {
                                    Menu(Words.addBelow) { entries(state, below: item.id) }
                                    Button(Words.moveUp) { if let c = state.moved(item.id, by: -1) { engine.send(c) } }
                                        .off(state.moved(item.id, by: -1) == nil ? Words.isFirst : nil)
                                    Button(Words.moveDown) { if let c = state.moved(item.id, by: 1) { engine.send(c) } }
                                        .off(state.moved(item.id, by: 1) == nil ? Words.isLast : nil)
                                    Button(Words.remove) { engine.send(.remove(item: item.id)) }
                                        .off(state.removeOff(item))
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
        .alert(Words.headingTitle, isPresented: $asking) {
            TextField(Words.headingTitle, text: $headingText)
            Button(Words.add) {
                let title = headingText.trimmingCharacters(in: .whitespaces)
                if !title.isEmpty, let state = engine.state { engine.send(state.adding(.heading(title), below: askBelow, id: state.newID())) }
            }
            Button(Words.cancel, role: .cancel) {}
        }
    }

    /// The three things that can be added, below `below` (SVC-13).
    @ViewBuilder private func entries(_ state: EngineState, below: String?) -> some View {
        Menu(Words.songMenu) {
            ForEach(state.songs ?? [], id: \.id) { song in
                Button(Words.songEntry(song.title, song.key)) { engine.send(state.adding(.song(song.id), below: below, id: state.newID())) }
            }
        }
        Button(Words.headingMenu) { headingText = ""; askBelow = below; asking = true }
        Button(Words.blank) { engine.send(state.adding(.blank, below: below, id: state.newID())) }
    }

    /// How far the live item is, 0...1.
    private func far(_ state: EngineState, _ item: EngineState.Item) -> CGFloat {
        guard state.isLive(item), let live = state.live, !item.slides.isEmpty else { return 0 }
        return min(1, CGFloat(live.index + (live.gone == true ? 0 : 1)) / CGFloat(item.slides.count))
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
            let missing = item.kind == "song" && item.title.isEmpty
            let title = Words.itemTitle(item)
            HStack(spacing: 8) {
                Text(Words.kindTag(item.kind)).font(Typo.mono(Typo.small)).foregroundStyle(t.fg2).frame(width: 28, alignment: .leading)
                VStack(alignment: .leading, spacing: 2) {
                    Text(title).font(Typo.legend(Typo.body, .semibold))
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
            .accessibilityLabel(Words.itemLabel(title, item.kind, item.slides.count))
            .accessibilityValue(live ? (progress ?? Words.live) : "")
            .accessibilityAddTraits(shown ? .isSelected : [])
        }
    }
}
