import AppKit
import SwiftUI

/// SVC-02, 13: where the list can open: the field of the bottom bar, the + and the items of the service.
struct AddAnchors: PreferenceKey {
    static let field = "field", plus = "plus"
    static func item(_ id: String) -> String { "item " + id }
    static let defaultValue: [String: Anchor<CGRect>] = [:]
    static func reduce(value: inout [String: Anchor<CGRect>], nextValue: () -> [String: Anchor<CGRect>]) { value.merge(nextValue()) { $1 } }
}

/// The open list at its place, inside the window.
struct AddOverlay: View {
    @EnvironmentObject private var ui: UIState
    let anchors: [String: Anchor<CGRect>]

    var body: some View {
        GeometryReader { window in
            if let from = ui.adding?.from {
                let size = CGSize(width: 420, height: min(360, window.size.height))
                let at = origin(from, size, window)
                AddList(from: from)
                    .frame(width: size.width, height: size.height)
                    .padding(.leading, at.x).padding(.top, at.y)
            }
        }
    }

    /// The field lies on the bottom bar's; else under the + or at the item that was right-clicked.
    private func origin(_ from: Adding.From, _ size: CGSize, _ window: GeometryProxy) -> CGPoint {
        let rect = { (key: String) in anchors[key].map { window[$0] } }
        let left = Zones(width: window.size.width).rail + 9
        var at = CGPoint(x: left, y: rect(AddAnchors.plus)?.maxY ?? 0)
        if from == .field, let field = rect(AddAnchors.field) { at = CGPoint(x: field.minX, y: field.maxY - size.height) }
        if case .item(let id) = from, let row = rect(AddAnchors.item(id)) { at = CGPoint(x: row.minX + 8, y: row.maxY) }
        return CGPoint(x: min(max(at.x, 0), max(window.size.width - size.width, 0)), y: min(max(at.y, 0), max(window.size.height - size.height, 0)))
    }
}

/// The field, where it adds and the songs that match.
private struct AddList: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    let from: Adding.From
    /// Counts the clicks in the list: the field gets its keys back after each (SVC-16).
    @State private var clicks = 0
    @State private var asking = false
    @State private var headingText = ""

    var body: some View {
        VStack(spacing: 0) {
            // On the bottom bar's field the text is at the bottom, else at the top.
            if from == .field {
                place
                HLine()
                list
                HLine()
                field
            } else {
                field
                HLine()
                place
                HLine()
                list
            }
        }
        .background(t.bg)
        .contentShape(Rectangle())
        .onTapGesture { clicks += 1 }
        .overlay(Rectangle().strokeBorder(t.line2, lineWidth: 1))
        .background(ElsewhereCloses { ui.closeAdding() })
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
    let close: () -> Void

    final class Coordinator { var monitor: Any? }
    func makeCoordinator() -> Coordinator { Coordinator() }

    func makeNSView(context: Context) -> NSView {
        let view = NSView()
        context.coordinator.monitor = NSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown]) { [weak view, close] event in
            MainActor.assumeIsolated {
                guard let view, let window = view.window else { return }
                if event.window === window {
                    if view.convert(view.bounds, to: nil).contains(event.locationInWindow) { return }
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

    func updateNSView(_ view: NSView, context: Context) {}

    static func dismantleNSView(_ view: NSView, coordinator: Coordinator) {
        coordinator.monitor.map(NSEvent.removeMonitor)
        coordinator.monitor = nil
    }
}
