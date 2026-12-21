import SwiftUI

/// SNG-04: the library's songs in the middle (UI-06). The engine searches and orders; the page sends the text and shows the list.
struct SongsPage: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    @State private var text = ""
    @FocusState private var focused: Bool

    var body: some View {
        let state = engine.state
        VStack(spacing: 0) {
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
                .accessibilityLabel(Words.findSong)
            HLine()
            ScrollViewReader { proxy in
                ScrollView {
                    VStack(spacing: 0) {
                        ForEach(state?.found ?? [], id: \.id) { song in
                            let on = ui.song == song.id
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
                            .onTapGesture { ui.song = song.id }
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
                .overlay { if let note = state?.songsNote { Text(note).font(Typo.legend()).foregroundStyle(t.fg2) } }
                .accessibilityLabel(Words.songList)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(t.bg)
        .clipped()
        .onAppear { text = engine.state?.search ?? ""; focused = true }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.songsPage)
    }

    private func move(_ step: Int) -> KeyPress.Result {
        if let state = engine.state { ui.song = state.picking(ui.song, step) }
        return .handled
    }
}
