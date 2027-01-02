import SwiftUI

/// UI-05, UI-07: the service, item by item. Headings are small rows; the live item has a green edge and its progress.
struct ServiceZone: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    /// The last one added that was brought into view.
    @State private var brought: String?

    var body: some View {
        VStack(spacing: 0) {
            TitleRow(title: Words.service, right: engine.state.map { Words.items($0.itemCount) },
                     trailing: engine.state.map { state in
                         AnyView(Button { engine.send(ui.openAdding(.plus)) } label: {
                             Text(Words.plus).font(Typo.legend(Typo.large, .semibold)).foregroundStyle(t.fg)
                                 .padding(.horizontal, 4).contentShape(Rectangle())
                         }
                         .buttonStyle(FlatButton())
                         .accessibilityLabel(Words.addItem)
                         .off(engine.commandsOff)
                         .transformAnchorPreference(key: AddAnchors.self, value: .bounds) { $0[AddAnchors.plus] = $1 })
                     })
            HLine()
            ScrollViewReader { proxy in
                ScrollView {
                    LazyVStack(spacing: 0) {
                        if let state = engine.state {
                            ForEach(state.service.items, id: \.id) { item in
                                Group {
                                if item.kind == "heading" {
                                    Heading(title: item.title).id(item.id)
                                } else {
                                    // A tap, not a Button: on the Mac a button keeps a drag from starting (SVC-14).
                                    Row(item: item, progress: state.progress(item), stand: state.stand(item), past: state.isPast(item),
                                        shown: ui.shown(state)?.id == item.id, far: state.far(item))
                                    .onTapGesture { ui.look(at: item.id, in: state) }
                                    .accessibilityAddTraits(.isButton)
                                    .accessibilityAction { ui.look(at: item.id, in: state) }
                                    .id(item.id)
                                    HLine()
                                }
                                }
                                .transformAnchorPreference(key: AddAnchors.self, value: .bounds) { $0[AddAnchors.item(item.id)] = $1 }
                                .draggable(item.id)
                                .dropDestination(for: String.self) { dragged, _ in
                                    guard let id = dragged.first, let command = state.dropped(id, on: item.id) else { return false }
                                    engine.send(command)
                                    return true
                                }
                                .contextMenu {
                                    Button(Words.addBelow) { engine.send(ui.openAdding(.item(item.id))) }
                                        .off(engine.commandsOff)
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
                .onAppear { brought = ui.added; if let id = engine.state?.shown?.id { proxy.scrollTo(id, anchor: .center) } }
                .onChange(of: engine.state?.service.items.map(\.id)) { _, _ in bring(proxy) }
                .onChange(of: ui.added) { _, _ in bring(proxy) }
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

    /// SVC-02: what was added comes into view once it is there, no further than needed.
    private func bring(_ proxy: ScrollViewProxy) {
        guard let id = ui.added, id != brought, engine.state?.service.items.contains(where: { $0.id == id }) == true else { return }
        brought = id
        proxy.scrollTo(id)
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
        let stand: EngineState.Stand?
        /// Before the live item: darker, its words still readable (UI-15).
        let past: Bool
        /// The item the middle shows: a blue edge, unless the service is in it.
        let shown: Bool
        let far: Double
        private var mark: Color? { stand.map { [.live: t.green, .cleared: t.red][$0] ?? t.fg2 } }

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
                if let mark, let progress {
                    Text(progress).font(Typo.mono(Typo.small)).foregroundStyle(mark).lineLimit(1).layoutPriority(1)
                }
            }
            .padding(.leading, 8).padding(.trailing, 8)
            .frame(height: 48)
            .background(past ? t.bg : t.surf)
            .overlay(alignment: .leading) { if let mark { Rectangle().fill(mark).frame(width: 3) } }
            .overlay(alignment: .bottomLeading) { if let mark { Rectangle().fill(mark).frame(height: 2).scaleEffect(x: far, anchor: .leading) } }
            .overlay { if shown && stand == nil { Rectangle().strokeBorder(t.blue, lineWidth: 1) } }
            .contentShape(Rectangle())
            .accessibilityElement(children: .combine)
            .accessibilityLabel(Words.itemLabel(title, item.kind, item.slides.count))
            .accessibilityValue(stand == .live ? (progress ?? Words.live) : stand == .cleared ? Words.cleared : "")
            .accessibilityAddTraits(shown ? .isSelected : [])
        }
    }
}
