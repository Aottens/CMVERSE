import SwiftUI

/// SNG-04: the library's songs in the middle (UI-06). The engine searches and orders; the page sends the text and shows the list.
struct SongsPage: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    @State private var text = ""
    @FocusState private var focused: Bool
    /// How often Return in the search asked for the keys to go to the open song's text.
    @State private var toText = 0
    /// SVC-17: a waiting add got no results; the page says so until the next key, change of the words or add.
    @State private var gaveUp = false

    private func open() { if let id = ui.song, id != ui.songDraft?.id { engine.send(.openSong(id)) } }
    private func ask() { if let draft = ui.songDraft { engine.send(draft.breaking) } }

    var body: some View {
        HStack(spacing: 0) {
            // The list keeps its place in the tree, so that the field keeps its text and keys when a song opens.
            list.frame(width: ui.songDraft == nil ? nil : 160)
            if let draft = ui.songDraft {
                VLine()
                SongEditor(draft: draft, toText: toText).id(draft.id)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(t.bg)
        .clipped()
        .onAppear { text = engine.state?.search ?? ""; focused = true; open(); ask() }
        .onReceive(engine.songOpened) { ui.took($0) }
        // SVC-17: a song that is chosen ends a waiting add; each new state may be the one it waits for.
        .onChange(of: ui.song) { _, new in if new != nil { takeBack() }; open() }
        .onChange(of: engine.state) { _, new in if let new { engine.send(ui.pageFollows(new, off: engine.commandsOff)) } }
        .task(id: ui.pageWaits) {
            guard ui.pageWaits != nil, (try? await Task.sleep(nanoseconds: 2_000_000_000)) != nil else { return }
            ui.pageWaits = nil
            gaveUp = true
        }
        .onDisappear { ui.pageWaits = nil }
        // The keys go to its title (SNG-15): the search does not ask for them any more.
        .onChange(of: ui.songDraft?.id) { _, _ in if ui.songDraft?.isNew == true { focused = false } }
        .onChange(of: ui.songDraft?.sung) { _, _ in ask() }
        .onChange(of: engine.broken) { _, new in if let new, new.song == ui.songDraft?.id { ui.songDraft?.saw(new.known) } }
        .onChange(of: engine.link) { _, new in if new == .online { open(); ask() } }
        // Another look or layout breaks the songs anew.
        .onChange(of: engine.state?.look) { _, _ in ask() }
        .onChange(of: engine.state?.layouts) { _, _ in ask() }
        .alert(Words.leaveQuestion, isPresented: $ui.askingShown) {
            Button(Words.stay, role: .cancel) { ui.stay() }
            Button(Words.leave, role: .destructive) { ui.leave() }
        } message: { Text(Words.songLeaveLine) }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.songsPage)
    }

    private var list: some View {
        let state = engine.state
        let found = state?.found ?? []
        // SVC-16: both keys are off while the adding list is open.
        let held = ui.adding == nil ? engine.chosenOff(ui.openSong) : Words.listOpen
        let addHeld = ui.adding == nil ? engine.addOff(ui.openSong, typed: text) : Words.listOpen
        return VStack(spacing: 0) {
            TextField(Words.findSong, text: $text)
                .textFieldStyle(.plain).focused($focused).focusEffectDisabled()
                .font(Typo.legend()).foregroundStyle(t.fg)
                .padding(.horizontal, 8).frame(height: 28)
                .background(t.field)
                .padding(8)
                .onChange(of: text) { _, new in takeBack(); engine.send(.search(new)) }
                .onKeyPress(.downArrow) { move(1) }
                .onKeyPress(.upArrow) { move(-1) }
                .onKeyPress(.escape) { takeBack(); text = ""; return .handled }
                .onSubmit { gaveUp = false; toText += 1 }
                .accessibilityLabel(Words.findSong)
            HLine()
            VStack(spacing: 0) {
                ScrollViewReader { proxy in
                    ScrollView {
                        // Only the rows in sight are made (FIX-152).
                        LazyVStack(spacing: 0) {
                            ForEach(found, id: \.id) { song in
                                let on = ui.openSong == song.id
                                VStack(spacing: 0) {
                                    HStack(spacing: 10) {
                                        Text(song.title).font(Typo.legend(Typo.body, on ? .semibold : .regular))
                                            .foregroundStyle(on ? t.fg : t.fg2).lineLimit(1)
                                        Spacer(minLength: 0)
                                        if let key = song.key { Text(key).font(Typo.mono()).foregroundStyle(t.fg2) }
                                    }
                                    .padding(.horizontal, 10).frame(maxWidth: .infinity, minHeight: 28, alignment: .leading)
                                    .background(on ? t.surf2 : t.bg)
                                    .overlay(alignment: .leading) { if on { Rectangle().fill(t.blue).frame(width: 3) } }
                                    .contentShape(Rectangle())
                                    // A tap, not a Button: a button keeps a drag from starting (SVC-15).
                                    .onTapGesture { ui.go(.song(song.id)) }
                                    .draggable(SongDrag(id: song.id))
                                    .accessibilityElement(children: .combine)
                                    .accessibilityLabel(song.key.map { "\(song.title), \($0)" } ?? song.title)
                                    .accessibilityAddTraits(on ? .isSelected : [])
                                    HLine()
                                }
                                .id(song.id)
                            }
                        }
                    }
                    .onChange(of: ui.song) { _, new in if let new { proxy.scrollTo(new) } }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .accessibilityLabel(Words.songList)
                }
                HLine()
                // Beside each other, or under each other in the narrow list beside the editor.
                let wide = ui.songDraft == nil
                let keys = wide ? AnyLayout(HStackLayout(spacing: 16)) : AnyLayout(VStackLayout(alignment: .leading, spacing: 8))
                // SVC-17: where *Add to service* adds: above the keys, in the narrow list right above that one.
                let place = WhereItAdds().font(Typo.legend()).foregroundStyle(t.fg2)
                if wide { place.padding(.horizontal, 8).padding(.top, 8).frame(maxWidth: .infinity, alignment: .leading) }
                keys {
                    Button(Words.newSong) { ui.go(.newSong(.new(title: state?.newTitle ?? ""))) }
                        .buttonStyle(FlatButton()).font(Typo.legend()).foregroundStyle(t.fg)
                        .padding(.horizontal, 8).frame(minHeight: 28).background(t.surf2).off(engine.commandsOff)
                    Button(Words.importSomething) { ui.go(.importing) }
                        .buttonStyle(FlatButton()).font(Typo.legend()).foregroundStyle(t.fg)
                        .padding(.horizontal, 8).frame(minHeight: 28).background(t.surf2).off(engine.commandsOff)
                    if !wide { place }
                    // SVC-17: the chosen song into the service, or the first one found.
                    KeyButton(name: Words.addToService, spec: Words.addKey, off: addHeld, action: add)
                        .frame(width: 120, height: 44)
                    // LIV-03: the chosen song on, without putting it in the service.
                    KeyButton(name: Words.showNow, spec: Words.showNowKey, off: held, action: show)
                    .frame(width: 100, height: 44)
                }
                .padding(8).frame(maxWidth: .infinity, alignment: .leading)
                .background(ReturnKeys(press: press))
            }
            // Why the list is empty, in the middle of all that is under the search.
            .overlay { if let note = state?.songsNote { Text(note).font(Typo.legend()).foregroundStyle(t.fg2) } }
            .overlay(alignment: .top) {
                if gaveUp { Text(Words.nothingAdded).font(Typo.legend()).foregroundStyle(t.fg2).padding(8).background(t.surf2) }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    }

    /// ⌘Return and ⇧⌘Return; `false` while the buttons are off.
    private func press(_ shift: Bool) -> Bool {
        gaveUp = false
        guard ui.adding == nil, (shift ? engine.chosenOff(ui.openSong) : engine.addOff(ui.openSong, typed: text)) == nil else { return false }
        if shift { show() } else { add() }
        return true
    }

    private func show() {
        gaveUp = false
        if let id = ui.openSong { engine.send(.showSong(id)) }
    }

    private func add() {
        // The second click of a double click adds nothing.
        if let e = NSApp.currentEvent, e.type == .leftMouseUp || e.type == .leftMouseDown, e.clickCount > 1 { return }
        gaveUp = false
        if let state = engine.state { engine.send(ui.addFromPage(typed: text, state, off: engine.commandsOff)) }
    }

    /// SVC-17: a waiting add and its line go.
    private func takeBack() {
        ui.pageWaits = nil
        gaveUp = false
    }

    private func move(_ step: Int) -> KeyPress.Result {
        gaveUp = false
        if let id = engine.state?.picking(ui.song, step) { ui.go(.song(id)) }
        return .handled
    }
}

/// The two keys of the page. SwiftUI's `keyboardShortcut` does not tell ⌘Return from ⇧⌘Return, so the flags are read here.
private struct ReturnKeys: NSViewRepresentable {
    let press: (_ shift: Bool) -> Bool

    final class Keys: NSView {
        var press: (Bool) -> Bool = { _ in false }
        override func performKeyEquivalent(with event: NSEvent) -> Bool {
            let mods = event.modifierFlags.intersection([.command, .option, .control, .shift])
            guard event.keyCode == 36 || event.keyCode == 76, mods == .command || mods == [.command, .shift],
                  window?.attachedSheet == nil else { return super.performKeyEquivalent(with: event) }
            // A held key counts once.
            return event.isARepeat || press(mods.contains(.shift))
        }
    }

    func makeNSView(context: Context) -> Keys { Keys() }
    func updateNSView(_ view: Keys, context: Context) { view.press = press }
}
