import SwiftUI

/// SNG-05, SNG-01: the open song: its fields, its text and beside it the slides as the engine breaks them. The page gives it an
/// identity per song, so that no typing and no ⌘Z of one song reaches another.
struct SongEditor: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    let draft: SongDraft
    let inText: FocusState<Bool>.Binding

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 10) {
                Button(Words.revert) { ui.songDraft?.revert() }
                    .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(draft.changed ? nil : Words.nothingToRevert)
                Button(Words.save) { if let c = ui.songDraft?.save() { engine.send(c) } }
                    .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(engine.saveOff(draft))
                Spacer(minLength: 0)
            }
            .padding(.horizontal, 10).frame(height: 28)
            HLine()
            fields.padding(8)
            HLine()
            HStack(spacing: 0) {
                TextEditor(text: Binding(get: { draft.text }, set: { new in type { $0.text = new } }))
                    .font(Typo.legend(Typo.body, .regular)).foregroundStyle(t.fg)
                    .scrollContentBackground(.hidden).autocorrectionDisabled()
                    .focused(inText)
                    .padding(4).frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background(t.field)
                    .accessibilityLabel(Words.songText)
                VLine()
                slides.frame(width: 190)
            }
            .frame(maxHeight: .infinity)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    }

    private func type(_ change: (inout SongDraft) -> Void) { ui.type(in: draft.id, change) }

    private func typed(_ field: SongDraft.Field) -> Binding<String> {
        Binding(get: { draft[field] }, set: { new in type { $0[field] = new } })
    }

    private var fields: some View {
        VStack(alignment: .leading, spacing: 6) {
            field(.title)
            HStack(spacing: 8) { field(.otherTitles, prompt: Words.separate); field(.authors, prompt: Words.separate) }
            HStack(spacing: 8) { field(.copyright); field(.ccli).frame(width: 130) }
            HStack(alignment: .bottom, spacing: 8) {
                field(.language)
                field(.key).frame(width: 60)
                field(.tempo).frame(width: 60)
                layoutMenu
            }
            HStack(alignment: .top, spacing: 8) { field(.tags, prompt: Words.separate); field(.notes) }
        }
    }

    private func field(_ field: SongDraft.Field, prompt: String = "") -> some View {
        let name = Words.songField(field)
        return VStack(alignment: .leading, spacing: 2) {
            Text(name).font(Typo.legend(Typo.small)).foregroundStyle(t.fg2).lineLimit(1)
            Group {
                if field == .notes {
                    TextField(name, text: typed(field), axis: .vertical).lineLimit(2, reservesSpace: true)
                } else {
                    TextField(name, text: typed(field), prompt: Text(prompt))
                }
            }
            .textFieldStyle(.plain).focusEffectDisabled()
            .font(Typo.legend(Typo.body, .regular)).foregroundStyle(t.fg)
            .padding(.horizontal, 6).padding(.vertical, 3)
            .background(t.field)
            .accessibilityLabel(name)
        }
    }

    private var layoutMenu: some View {
        let layouts = engine.state?.layouts ?? []
        let name = draft.layout.map { id in layouts.first { $0.id == id }?.name ?? id } ?? Words.noSongLayout
        return VStack(alignment: .leading, spacing: 2) {
            Text(Words.songLayout).font(Typo.legend(Typo.small)).foregroundStyle(t.fg2)
            Menu(name) {
                Button(Words.noSongLayout) { type { $0.layout = nil } }
                ForEach(layouts, id: \.id) { l in Button(l.name) { type { $0.layout = l.id } } }
            }
            .menuStyle(.borderlessButton).menuIndicator(.visible)
            .frame(width: 120, height: 21, alignment: .leading)
            .accessibilityLabel(Words.songLayout)
        }
    }

    /// The slides of this song; those of another never show.
    private var slides: some View {
        let slides = engine.broken.flatMap { $0.song == draft.id ? $0.slides : nil } ?? []
        return ScrollView {
            LazyVStack(spacing: 0) {
                ForEach(slides.indices, id: \.self) { i in
                    if let slide = slides[safe: i] {
                        VStack(alignment: .leading, spacing: 2) {
                            if let label = slide.label { Text(label).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.fg) }
                            Text(slide.text).font(Typo.legend(Typo.body, .regular)).foregroundStyle(t.fg2)
                        }
                        .padding(6).frame(maxWidth: .infinity, alignment: .leading)
                        .accessibilityElement(children: .combine)
                        HLine()
                    }
                }
            }
        }
        .frame(maxHeight: .infinity)
        .accessibilityLabel(Words.songSlides)
    }
}
