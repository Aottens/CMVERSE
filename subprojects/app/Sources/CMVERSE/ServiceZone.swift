import SwiftUI
import UniformTypeIdentifiers

/// SVC-15: a song dragged from the *Songs* page. Its type is no text, so that a text field takes nothing of it; a dynamic one needs
/// no declaration in an Info.plist.
struct SongDrag: Codable, Transferable {
    let id: String
    static let type = UTType(tag: "cmversesong", tagClass: .filenameExtension, conformingTo: .data) ?? .data
    static var transferRepresentation: some TransferRepresentation { CodableRepresentation(contentType: type) }
}

/// UI-05, UI-07: the service, item by item. Headings are small rows; the live item has a green edge and its progress.
struct ServiceZone: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    /// The last one added that was brought into view.
    @State private var brought: String?
    /// The row a dragged song is over; only that one takes the line away when the drag leaves it.
    @State private var over: String?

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
                GeometryReader { area in
                ScrollView {
                    VStack(spacing: 0) {
                    LazyVStack(spacing: 0) {
                        if let state = engine.state {
                            let items = state.service.items
                            ForEach(Array(items.enumerated()), id: \.element.id) { index, item in
                                VStack(spacing: 0) {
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
                                .overlay(alignment: .top) { if ui.dropGap == index { line } }
                                .overlay(alignment: .bottom) { if index == items.count - 1, ui.dropGap == items.count { line } }
                                .transformAnchorPreference(key: AddAnchors.self, value: .bounds) { $0[AddAnchors.item(item.id)] = $1 }
                                .draggable(item.id)
                                // One drop place for a song and for an item: two, nested or stacked, are unreliable.
                                .onDrop(of: [SongDrag.type, .utf8PlainText],
                                        delegate: ServiceDrop(item: item.id, height: Self.height(item), engine: engine, ui: ui, over: $over))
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
                    // SVC-15: under the last row, or all of an empty service.
                    if let items = engine.state?.service.items {
                        Color.clear.contentShape(Rectangle())
                            .frame(height: max(area.size.height - items.map(Self.height).reduce(0, +), 0))
                            .overlay(alignment: .top) { if items.isEmpty, ui.dropGap == 0 { line } }
                            .onDrop(of: [SongDrag.type], delegate: ServiceDrop(item: nil, height: 0, engine: engine, ui: ui, over: $over))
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
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(t.bg)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.service)
    }

    /// SVC-15: where the dragged song lands; it lies over the rows, so that nothing moves.
    private var line: some View { Rectangle().fill(t.blue).frame(height: 2).allowsHitTesting(false) }

    /// A heading, or an item with the line under it.
    private static func height(_ item: EngineState.Item) -> CGFloat { item.kind == "heading" ? 22 : 49 }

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

/// SVC-14, 15: what is dropped on a row, or (`item` nil) on the space under the last one: a song, or an item that is moved.
private struct ServiceDrop: DropDelegate {
    let item: String?
    let height: CGFloat
    let engine: EngineClient
    let ui: UIState
    @Binding var over: String?
    private var key: String { item ?? "" }

    private func isSong(_ info: DropInfo) -> Bool { info.hasItemsConforming(to: [SongDrag.type]) }

    /// The line of a song: none without an engine.
    private func aim(_ info: DropInfo) {
        guard isSong(info) else { return }
        let state = engine.commandsOff == nil ? engine.state : nil
        let gap = item.map { state?.gap(over: $0, y: info.location.y, height: height) } ?? state?.service.items.count
        over = key
        if ui.dropGap != gap { ui.dropGap = gap }
    }

    func dropEntered(info: DropInfo) { aim(info) }

    func dropUpdated(info: DropInfo) -> DropProposal? {
        aim(info)
        return DropProposal(operation: isSong(info) && ui.dropGap == nil ? .forbidden : .copy)
    }

    /// The next row may have been entered already: the line is then its own.
    func dropExited(info: DropInfo) {
        guard over == key else { return }
        over = nil
        ui.dropGap = nil
    }

    func performDrop(info: DropInfo) -> Bool {
        let gap = ui.dropGap
        over = nil
        ui.dropGap = nil
        if isSong(info) {
            guard let gap, engine.commandsOff == nil, let provider = info.itemProviders(for: [SongDrag.type]).first else { return false }
            _ = provider.loadDataRepresentation(forTypeIdentifier: SongDrag.type.identifier) { [engine, ui] data, _ in
                guard let data, let song = try? JSONDecoder().decode(SongDrag.self, from: data) else { return }
                Task { @MainActor in
                    guard let state = engine.state else { return }
                    let id = state.newID()
                    guard let command = state.adding(.song(song.id), at: gap, id: id) else { return }
                    engine.send(command)
                    ui.added = id
                }
            }
        } else {
            guard let item, let provider = info.itemProviders(for: [.utf8PlainText]).first else { return false }
            _ = provider.loadDataRepresentation(forTypeIdentifier: UTType.utf8PlainText.identifier) { [engine] data, _ in
                guard let data else { return }
                let dragged = String(decoding: data, as: UTF8.self)
                Task { @MainActor in if let command = engine.state?.dropped(dragged, on: item) { engine.send(command) } }
            }
        }
        return true
    }
}
