import AppKit
import SwiftUI

/// SVC-02, 13: where the list can open: the field of the bottom bar, the + and the items of the service.
struct AddAnchors: PreferenceKey {
    static let field = "field", plus = "plus"
    static func item(_ id: String) -> String { "item " + id }
    static let defaultValue: [String: Anchor<CGRect>] = [:]
    static func reduce(value: inout [String: Anchor<CGRect>], nextValue: () -> [String: Anchor<CGRect>]) { value.merge(nextValue()) { $1 } }
}

/// The open list beside the service and never over it (SVC-02, 13), inside the window.
struct AddOverlay: View {
    @EnvironmentObject private var ui: UIState
    let anchors: [String: Anchor<CGRect>]

    var body: some View {
        GeometryReader { window in
            if let from = ui.adding?.from {
                let field = from == .field ? anchors[AddAnchors.field].map { window[$0] } : nil
                Placed(from: from, window: window.size, field: field, top: top(from, window))
                    .id("\(from)")
            }
        }
    }

    /// The height of the + or of the item that was right-clicked.
    private func top(_ from: Adding.From, _ window: GeometryProxy) -> CGFloat {
        if case .item(let id) = from, let row = anchors[AddAnchors.item(id)] { return window[row].minY }
        return anchors[AddAnchors.plus].map { window[$0].maxY } ?? 0
    }
}

/// The list where it opened, until it closes: the height of the + or of the right-clicked item is kept, whatever the service scrolls.
private struct Placed: View {
    let from: Adding.From
    let window: CGSize
    /// The bottom bar's field, for ⌘F.
    let field: CGRect?
    @State private var top: CGFloat

    init(from: Adding.From, window: CGSize, field: CGRect?, top: CGFloat) {
        self.from = from
        self.window = window
        self.field = field
        _top = State(initialValue: top)
    }

    var body: some View { AddList(from: from, panel: panel, fieldAt: field) }

    /// Above the bottom bar for ⌘F; else at its height, under the title row of the slides and above the bottom bar, unless the window is
    /// too low for that.
    private var panel: CGRect {
        let zones = Zones(width: window.width)
        let beside = zones.rail + zones.service + 2, bar = window.height - zones.bottom
        if field != nil {
            let height = max(min(360, bar), 0)
            return CGRect(x: beside, y: bar - height, width: 420, height: height)
        }
        let height = min(360, window.height), titles = zones.status + 1 + TitleRow.height
        let y = min(max(min(top, bar - height), titles), max(window.height - height, 0))
        return CGRect(x: beside, y: y, width: 420, height: height)
    }
}

/// The field, where it adds and the songs that match.
private struct AddList: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    let from: Adding.From
    /// Where the list stands, and for ⌘F where its field is, apart from it; in the window, from the top left.
    let panel: CGRect
    let fieldAt: CGRect?
    /// Counts the clicks in the list: the field gets its keys back after each (SVC-16).
    @State private var clicks = 0
    @State private var asking = false
    @State private var headingText = ""

    var body: some View {
        ZStack(alignment: .topLeading) {
            // On the bottom bar's field the text is at the bottom, apart from the list; else at the top.
            if let fieldAt {
                part(panel, VStack(spacing: 0) {
                    place
                    HLine()
                    list
                })
                part(fieldAt, field)
            } else {
                part(panel, VStack(spacing: 0) {
                    field
                    HLine()
                    place
                    HLine()
                    list
                })
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .background(ElsewhereCloses(parts: [panel] + (fieldAt.map { [$0] } ?? [])) { ui.closeAdding() })
        // SVC-16: after 2 s without results nothing is added.
        .task(id: ui.adding?.waits) {
            guard ui.adding?.waits == true, (try? await Task.sleep(nanoseconds: 2_000_000_000)) != nil else { return }
            ui.gaveUp()
        }
        .alert(Words.headingTitle, isPresented: $asking) {
            TextField(Words.headingTitle, text: $headingText)
            Button(Words.add) {
                let title = headingText.trimmingCharacters(in: .whitespaces)
                if !title.isEmpty { add(.heading(title)) }
                clicks += 1
            }
            Button(Words.cancel, role: .cancel) { clicks += 1 }
        }
    }

    /// What is drawn of the list; only that takes a click.
    private func part(_ at: CGRect, _ content: some View) -> some View {
        content
            .frame(width: at.width, height: at.height)
            .background(t.bg)
            .contentShape(Rectangle())
            .onTapGesture { clicks += 1 }
            .overlay(Rectangle().strokeBorder(t.line2, lineWidth: 1))
            .padding(.leading, at.minX).padding(.top, at.minY)
    }

    private func add(_ new: EngineState.New) {
        if let state = engine.state { engine.send(ui.add(new, state, off: engine.commandsOff)) }
    }

    private var field: some View {
        TextField(Words.findPlaceholder, text: Binding(get: { ui.adding?.text ?? "" }, set: { engine.send(ui.find($0)) }))
            .textFieldStyle(.plain).focusEffectDisabled().autocorrectionDisabled()
            .font(Typo.legend()).foregroundStyle(t.fg)
            .padding(.horizontal, 10).frame(height: 36)
            .background(t.field)
            .background(KeysInText(asked: ["\(clicks)", "\(ui.page)"], atFirst: true, inside: true))
            .accessibilityLabel(Words.findPlaceholder)
    }

    /// Where it adds, how many songs there are, and for the + and *Add below* a heading and a blank.
    private var place: some View {
        VStack(spacing: 4) {
            HStack(spacing: 8) {
                WhereItAdds { clicks += 1 }
                Spacer(minLength: 0)
                if let total = ui.adding?.total { Text(Words.songs(total)).font(Typo.mono(Typo.small)).fixedSize() }
            }
            if from != .field {
                HStack(spacing: 8) {
                    small(Words.headingMenu) { headingText = ""; asking = true }
                    small(Words.blank) { add(.blank); clicks += 1 }
                    Spacer(minLength: 0)
                }
            }
        }
        .font(Typo.legend()).foregroundStyle(t.fg2)
        .padding(.horizontal, 10).padding(.vertical, 6)
    }

    private func small(_ title: String, _ action: @escaping () -> Void) -> some View {
        Button(title, action: action)
            .buttonStyle(FlatButton()).font(Typo.legend()).foregroundStyle(t.fg)
            .padding(.horizontal, 8).frame(minHeight: 24).background(t.surf2).off(engine.commandsOff)
    }

    private var list: some View {
        ScrollViewReader { proxy in
            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(Array((ui.adding?.songs ?? []).enumerated()), id: \.element.id) { index, song in
                        row(song).onAppear { engine.send(ui.seen(index)) }
                    }
                }
            }
            .onChange(of: ui.adding?.chosen) { _, new in if let new { proxy.scrollTo(new) } }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .overlay { if let line { Text(line).font(Typo.legend()).foregroundStyle(t.fg2).padding(8).background(t.surf2) } }
        .accessibilityLabel(Words.songList)
    }

    /// What was not added, or why the list is empty.
    private var line: String? {
        guard let adding = ui.adding else { return nil }
        if let note = adding.note { return note }
        guard adding.songs.isEmpty, let text = adding.answered else { return nil }
        return text.trimmingCharacters(in: .whitespaces).isEmpty ? Words.noSongs : Words.noSong(text)
    }

    private func row(_ song: EngineState.Song) -> some View {
        let on = ui.adding?.chosen == song.id
        return VStack(spacing: 0) {
            HStack(spacing: 10) {
                Text(song.title).font(Typo.legend(Typo.body, on ? .semibold : .regular)).foregroundStyle(t.fg).lineLimit(1)
                Spacer(minLength: 0)
                if let key = song.key { Text(key).font(Typo.mono()).foregroundStyle(t.fg2) }
            }
            .padding(.horizontal, 10).frame(maxWidth: .infinity, minHeight: 28, alignment: .leading)
            .background(on ? t.surf2 : t.bg)
            .overlay(alignment: .leading) { if on { Rectangle().fill(t.blue).frame(width: 3) } }
            .contentShape(Rectangle())
            .onTapGesture {
                clicks += 1
                // SVC-16: the second click of a double click adds nothing.
                if let e = NSApp.currentEvent, e.type == .leftMouseUp || e.type == .leftMouseDown, e.clickCount > 1 { return }
                add(.song(song.id))
            }
            .accessibilityElement(children: .combine)
            .accessibilityLabel(song.key.map { "\(song.title), \($0)" } ?? song.title)
            .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
            .accessibilityAction { add(.song(song.id)) }
            HLine()
        }
        .id(song.id)
    }
}

/// SVC-02, 17: at the end or below which item, and the × that sets it to the end.
struct WhereItAdds: View {
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    var cleared: () -> Void = {}

    var body: some View {
        let state = engine.state
        let at = ui.adding?.own ?? ui.place
        // One that is on its way has no title yet: the one before it says where.
        let target = state.flatMap { state in
            ui.addsBelow(state).flatMap(state.item) ?? at.row.reversed().lazy.compactMap(state.item).first ?? at.clicked.flatMap(state.item)
        }
        let below = at.clicked == nil ? nil : target
        HStack(spacing: 8) {
            Text(below.map { Words.below(Words.itemTitle($0)) } ?? Words.atTheEnd).lineLimit(1)
            if below != nil, ui.adding?.own == nil {
                Button { ui.toTheEnd(); cleared() } label: {
                    Text(Words.cross).font(Typo.legend(Typo.large)).padding(.horizontal, 4).contentShape(Rectangle())
                }
                .buttonStyle(FlatButton())
                .accessibilityLabel(Words.addAtEnd)
            }
        }
    }
}

/// SVC-16: a click elsewhere closes the list, and still does what it always does.
private struct ElsewhereCloses: NSViewRepresentable {
    /// What is drawn of the list, from the top left of the view; a click between or beside these is elsewhere.
    let parts: [CGRect]
    let close: () -> Void

    /// Counts from the top left, and takes no click itself, so that one beside the list reaches what lies under it.
    private final class Passing: NSView {
        var parts: [CGRect] = []
        override var isFlipped: Bool { true }
        override func hitTest(_ point: NSPoint) -> NSView? { nil }
    }

    final class Coordinator { var monitor: Any? }
    func makeCoordinator() -> Coordinator { Coordinator() }

    func makeNSView(context: Context) -> NSView {
        let view = Passing()
        view.parts = parts
        context.coordinator.monitor = NSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown]) { [weak view, close] event in
            MainActor.assumeIsolated {
                guard let view, let window = view.window else { return }
                if event.window === window {
                    let at = view.convert(event.locationInWindow, from: nil)
                    if view.parts.contains(where: { $0.contains(at) }) { return }
                } else if event.window?.sheetParent === window {
                    return
                }
                // Before the click does its own: a field that it hits keeps the keys.
                window.makeFirstResponder(nil)
                close()
            }
            return event
        }
        return view
    }

    func updateNSView(_ view: NSView, context: Context) { (view as? Passing)?.parts = parts }

    static func dismantleNSView(_ view: NSView, coordinator: Coordinator) {
        coordinator.monitor.map(NSEvent.removeMonitor)
        coordinator.monitor = nil
    }
}
