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
        .onChange(of: ui.song) { _, _ in open() }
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
        return VStack(spacing: 0) {
            TextField(Words.findSong, text: $text)
                .textFieldStyle(.plain).focused($focused).focusEffectDisabled()
                .font(Typo.legend()).foregroundStyle(t.fg)
                .padding(.horizontal, 8).frame(height: 28)
                .background(t.field)
                .padding(8)
                .onChange(of: text) { _, new in engine.send(.search(new)) }
                .onKeyPress(.downArrow) { move(1) }
                .onKeyPress(.upArrow) { move(-1) }
                .onKeyPress(.escape) { text = ""; return .handled }
                .onSubmit { toText += 1 }
                .accessibilityLabel(Words.findSong)
            HLine()
            VStack(spacing: 0) {
                ScrollViewReader { proxy in
                    ScrollView {
                        VStack(spacing: 0) {
                            ForEach(state?.found ?? [], id: \.id) { song in
                                let on = ui.openSong == song.id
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
                                .onTapGesture { ui.go(.song(song.id)) }
                                .accessibilityElement(children: .combine)
                                .accessibilityLabel(song.key.map { "\(song.title), \($0)" } ?? song.title)
                                .accessibilityAddTraits(on ? .isSelected : [])
                                .id(song.id)
                                HLine()
                            }
                        }
                    }
                    .onChange(of: ui.song) { _, new in if let new { proxy.scrollTo(new) } }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .accessibilityLabel(Words.songList)
                }
                HLine()
                // Beside each other, or under each other in the narrow list beside the editor.
                let keys = ui.songDraft == nil ? AnyLayout(HStackLayout(spacing: 16)) : AnyLayout(VStackLayout(alignment: .leading, spacing: 8))
                keys {
                    Button(Words.newSong) { ui.go(.newSong(.new(title: state?.newTitle ?? ""))) }
                        .buttonStyle(FlatButton()).font(Typo.legend()).foregroundStyle(t.fg)
                        .padding(.horizontal, 8).frame(minHeight: 28).background(t.surf2).off(engine.commandsOff)
                    Button(Words.importSomething) { ui.go(.importing) }
                        .buttonStyle(FlatButton()).font(Typo.legend()).foregroundStyle(t.fg)
                        .padding(.horizontal, 8).frame(minHeight: 28).background(t.surf2).off(engine.commandsOff)
                    // LIV-03: the chosen song on, without putting it in the service.
                    KeyButton(name: Words.showNow, spec: Words.showNowKey, off: engine.showNowOff(ui.openSong)) {
                        if let id = ui.openSong { engine.send(.showSong(id)) }
                    }
                    .keyboardShortcut(.return, modifiers: .command)
                    .frame(width: 100, height: 44)
                }
                .padding(8).frame(maxWidth: .infinity, alignment: .leading)
            }
            // Why the list is empty, in the middle of all that is under the search.
            .overlay { if let note = state?.songsNote { Text(note).font(Typo.legend()).foregroundStyle(t.fg2) } }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    }

    private func move(_ step: Int) -> KeyPress.Result {
        if let id = engine.state?.picking(ui.song, step) { ui.go(.song(id)) }
        return .handled
    }
}
