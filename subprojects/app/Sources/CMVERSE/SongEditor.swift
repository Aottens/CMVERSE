import SwiftUI
import UniformTypeIdentifiers

extension SongDraft.Chip: Transferable {
    /// A type that is no text, so that a chip dropped on a text field or in the service puts nothing there; a dynamic one
    /// needs no declaration in an Info.plist.
    private static let type = UTType(tag: "cmversechip", tagClass: .filenameExtension, conformingTo: .data) ?? .data
    static var transferRepresentation: some TransferRepresentation { CodableRepresentation(contentType: type) }
}

/// SNG-05, SNG-01: the open song: its fields, its text and beside it the slides as the engine breaks them. The page gives it an
/// identity per song, so that no typing and no ⌘Z of one song reaches another.
struct SongEditor: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    let draft: SongDraft
    let toText: Int
    /// The name of a new arrangement being asked for.
    @State private var naming = false
    @State private var newName = ""
    @State private var namingLanguage = false
    @State private var newLanguage = ""
    /// How often a tab was clicked: the open one too gives its text the keys.
    @State private var taps = 0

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
            arrangements.padding(.horizontal, 8).padding(.vertical, 4)
            HLine()
            HStack(spacing: 0) {
                text
                VLine()
                slides.frame(width: 190)
            }
            .frame(maxHeight: .infinity)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .alert(Words.newLanguageTitle, isPresented: $namingLanguage) {
            TextField(Words.languageName, text: $newLanguage)
            Button(Words.add) {
                let name = newLanguage
                let headings = engine.broken.flatMap { $0.song == draft.id ? $0.headings : nil } ?? ""
                type { $0.addLanguage(name, headings) }
            }
            Button(Words.cancel, role: .cancel) {}
        }
        .alert(Words.newArrangementTitle, isPresented: $naming) {
            TextField(Words.arrangementName, text: $newName)
            Button(Words.add) { let name = newName; type { $0.addArrangement(name) } }
            Button(Words.cancel, role: .cancel) {}
        }
    }

    /// SNG-02: the tabs, the text of the open one and, in a language's, what the engine finds wrong.
    private var text: some View {
        let tab = draft.tab
        let notes = engine.languageNotes(draft).joined(separator: " ")
        return VStack(spacing: 0) {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 0) {
                    tabButton(ownName, nil)
                    ForEach(draft.languages, id: \.self) { tabButton($0, $0) }
                    Button { newLanguage = ""; namingLanguage = true } label: {
                        Text(Words.addTab).font(Typo.legend(Typo.body, .regular)).foregroundStyle(t.fg)
                            .padding(.horizontal, 10).frame(height: 24).contentShape(Rectangle())
                    }
                    .buttonStyle(FlatButton())
                    .help(Words.addLanguage)
                    .accessibilityLabel(Words.addLanguage)
                }
            }
            .frame(height: 24)
            HLine()
            TextEditor(text: Binding(get: { now.tab == tab ? now.typed : draft.typed }, set: { new in type { if $0.tab == tab { $0.typed = new } } }))
                .font(Typo.legend(Typo.body, .regular)).foregroundStyle(t.fg)
                .scrollContentBackground(.hidden).autocorrectionDisabled()
                .padding(4).frame(maxWidth: .infinity, maxHeight: .infinity)
                .background(t.field)
                .accessibilityLabel(Words.songText)
                // One per tab, so that ⌘Z never carries text from one into another.
                .id(tab)
            if tab != nil {
                Text(notes).font(Typo.legend(Typo.small)).foregroundStyle(t.amber).lineLimit(1)
                    .padding(.horizontal, 8)
                    .frame(maxWidth: .infinity, minHeight: 16, maxHeight: 16, alignment: .leading)
                    .help(notes)
                    .accessibilityHidden(notes.isEmpty)
            }
        }
        // A tab chosen or added has the keys in its text (FIX-41). Not behind the editor itself, which is a new one per tab.
        .background(KeysInText(asked: [tab ?? "", String(toText), String(taps)]))
    }

    private var ownName: String {
        let name = draft[.language].trimmingCharacters(in: .whitespaces)
        return name.isEmpty ? Words.textTab : name
    }

    private func tabButton(_ name: String, _ tab: String?) -> some View {
        let open = draft.tab == tab
        // A part renamed in the song's text leaves its translation behind: that is seen without opening the tab.
        let notes = tab.map { engine.languageNotes(draft, of: $0).joined(separator: " ") } ?? ""
        return Button {
            type { $0.tab = tab }
            taps += 1
        } label: {
            Text(name).font(Typo.legend(Typo.body, open ? .semibold : .regular)).foregroundStyle(!notes.isEmpty ? t.amber : open ? t.fg : t.fg2).lineLimit(1)
                .padding(.horizontal, 10).frame(height: 24)
                .background(open ? t.surf2 : t.bg)
                .overlay(alignment: .bottom) { if open { Rectangle().fill(t.blue).frame(height: 2) } }
                .contentShape(Rectangle())
        }
        .buttonStyle(FlatButton())
        .help(notes)
        .accessibilityHint(notes)
        .accessibilityAddTraits(open ? .isSelected : [])
    }

    /// The song as it is typed this moment. A field reads itself back right after a key, before this view is made anew: with
    /// `draft` it got the text without that key, was filled again and lost its cursor.
    private var now: SongDraft { ui.songDraft.flatMap { $0.id == draft.id ? $0 : nil } ?? draft }

    private func type(_ change: (inout SongDraft) -> Void) { ui.type(in: draft.id, change) }

    private func typed(_ field: SongDraft.Field) -> Binding<String> {
        Binding(get: { now[field] }, set: { new in type { $0[field] = new } })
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
        let notes = field == .title ? engine.titleNotes(draft).joined(separator: " ") : ""
        return VStack(alignment: .leading, spacing: 2) {
            // On the label's line, so that nothing moves when a note comes (SNG-15).
            HStack(spacing: 8) {
                Text(name).font(Typo.legend(Typo.small)).foregroundStyle(t.fg2).lineLimit(1)
                if !notes.isEmpty { Text(notes).font(Typo.legend(Typo.small)).foregroundStyle(t.amber).lineLimit(1).help(notes) }
            }
            Group {
                if field == .notes {
                    // Not a TextField: there Return takes the whole note in hand, and the next letter replaces it.
                    TextEditor(text: typed(field)).scrollContentBackground(.hidden).autocorrectionDisabled()
                        .padding(.horizontal, -5).frame(height: 30)
                } else {
                    TextField(name, text: typed(field), prompt: Text(prompt))
                }
            }
            .textFieldStyle(.plain).focusEffectDisabled()
            .font(Typo.legend(Typo.body, .regular)).foregroundStyle(t.fg)
            .padding(.horizontal, 6).padding(.vertical, 3)
            .background(t.field)
            .accessibilityLabel(name)
            // A new song is typed from its title on (SNG-15).
            .background { if field == .title { KeysInText(asked: [], atFirst: draft.isNew) } }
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

    /// SNG-03: the arrangement, its line, the line as chips, the parts to drag from and what the engine finds wrong.
    private var arrangements: some View {
        let broken = engine.broken.flatMap { $0.song == draft.id ? $0 : nil }
        let parts = broken?.labels ?? [], textOrder = broken?.order ?? []
        let words = draft.ordered(textOrder)
        let asText = draft.order.trimmingCharacters(in: .whitespaces).isEmpty
        let notes = engine.orderNotes(draft).joined(separator: " ")
        return VStack(alignment: .leading, spacing: 2) {
            HStack(spacing: 8) {
                Menu(draft.arrangement) {
                    ForEach(draft.arrangements, id: \.self) { name in Button(name) { type { $0.arrangement = name } } }
                    Divider()
                    Button(Words.newArrangement) { newName = ""; naming = true }
                }
                .menuStyle(.borderlessButton).menuIndicator(.visible)
                .frame(width: 110, height: 21, alignment: .leading)
                .accessibilityLabel(Words.arrangement)
                .accessibilityValue(draft.arrangement)
                TextField(Words.orderLine, text: Binding(get: { now.order }, set: { new in type { $0.order = new } }), prompt: Text(Words.orderPrompt))
                    .textFieldStyle(.plain).focusEffectDisabled().autocorrectionDisabled()
                    .font(Typo.mono()).foregroundStyle(t.fg)
                    .padding(.horizontal, 6).padding(.vertical, 3)
                    .background(t.field)
                    .accessibilityLabel(Words.orderLine)
                Button(Words.remove) { type { $0.removeArrangement() } }
                    .buttonStyle(FlatButton()).foregroundStyle(t.fg)
                    .off(draft.arrangement == SongDraft.standard ? Words.standardStays : nil)
            }
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 4) {
                    ForEach(Array(words.enumerated()), id: \.offset) { i, word in
                        chip(word, asText ? t.fg2 : t.fg)
                            .draggable(SongDraft.Chip.placed(i))
                            .dropDestination(for: SongDraft.Chip.self) { dragged, _ in drop(dragged, at: i, textOrder) }
                            .contextMenu { Button(Words.takeOut) { type { $0.takeOut(i, textOrder) } } }
                            .accessibilityLabel(word)
                            .accessibilityAction(named: Text(Words.takeOut)) { type { $0.takeOut(i, textOrder) } }
                    }
                }
            }
            .frame(height: 18)
            .contentShape(Rectangle())
            .dropDestination(for: SongDraft.Chip.self) { dragged, _ in drop(dragged, at: words.count, textOrder) }
            .accessibilityElement(children: .contain)
            .accessibilityLabel(Words.order)
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 4) {
                    ForEach(parts, id: \.self) { part in
                        let add = { type { $0.drop(.part(part), at: $0.ordered(textOrder).count, textOrder) } }
                        // A tap, not a Button: on the Mac a button keeps a drag from starting.
                        chip(part, t.fg)
                            .onTapGesture(perform: add)
                            .draggable(SongDraft.Chip.part(part))
                            .help(Words.addsToOrder)
                            .accessibilityLabel(part)
                            .accessibilityHint(Words.addsToOrder)
                            .accessibilityAddTraits(.isButton)
                            .accessibilityAction(.default, add)
                    }
                }
            }
            .frame(height: 18)
            .accessibilityElement(children: .contain)
            .accessibilityLabel(Words.songParts)
            // Its place is kept when there is nothing to say, so that the text does not jump while typing.
            Text(notes).font(Typo.legend(Typo.small)).foregroundStyle(t.amber).lineLimit(1)
                .frame(maxWidth: .infinity, minHeight: 12, maxHeight: 12, alignment: .leading)
                .help(notes)
                .accessibilityHidden(notes.isEmpty)
        }
    }

    private func chip(_ label: String, _ color: Color) -> some View {
        Text(label).font(Typo.mono()).foregroundStyle(color)
            .padding(.horizontal, 6).frame(height: 18)
            .background(t.surf2)
            .contentShape(Rectangle())
    }

    private func drop(_ dragged: [SongDraft.Chip], at: Int, _ textOrder: [String]) -> Bool {
        guard let chip = dragged.first else { return false }
        type { $0.drop(chip, at: at, textOrder) }
        return true
    }

    /// The slides of this song; those of another never show.
    private var slides: some View {
        let slides = engine.broken.flatMap { $0.song == draft.id ? $0.slides : nil } ?? []
        return ScrollView {
            LazyVStack(spacing: 0) {
                ForEach(slides.indices, id: \.self) { i in
                    if let slide = slides[safe: i] {
                        Beside(song: draft.id, index: i, slide: slide, second: draft.tab.flatMap { slide.translations?[$0] })
                        HLine()
                    }
                }
            }
        }
        .frame(maxHeight: .infinity)
        .accessibilityLabel(Words.songSlides)
    }
}

/// One slide beside the text: its label and picture, its words until that comes, and under it the open language's.
private struct Beside: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var pictures: SlidePictures
    let song: String
    let index: Int
    let slide: EngineState.Slide
    let second: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            if let label = slide.label { Text(label).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.fg) }
            // Its place is that of the picture, also without one, so that the slides under it do not jump while typing.
            ZStack(alignment: .topLeading) {
                Color.clear.aspectRatio(16 / 9, contentMode: .fit)
                if let picture = pictures.picture(.song(song), index, slide.text) {
                    SlidePicture(image: picture).aspectRatio(16 / 9, contentMode: .fit)
                } else {
                    Text(slide.text).font(Typo.legend(Typo.body, .regular)).foregroundStyle(t.fg2)
                }
            }
            if let second { Text(second).font(Typo.legend(Typo.body, .regular)).foregroundStyle(t.fg) }
        }
        .padding(6).frame(maxWidth: .infinity, alignment: .leading)
        .onAppear { pictures.see(.song(song), index, true) }
        .onDisappear { pictures.see(.song(song), index, false) }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Words.slideLabel(index + 1, slide.label, slide.text, second))
    }
}

/// Behind a text: gives it the keys when `asked` changes, and when it first appears only with `atFirst`. By AppKit, as SwiftUI's
/// `@FocusState` did not reach a text view that is new in the same turn on macOS 15.
struct KeysInText: NSViewRepresentable {
    let asked: [String]
    var atFirst = false
    /// Only a field that lies inside this view's width and on its middle: not one of the window under it.
    var inside = false

    final class Coordinator { var asked: [String]? }
    func makeCoordinator() -> Coordinator { Coordinator() }
    func makeNSView(context: Context) -> NSView { NSView() }

    func updateNSView(_ view: NSView, context: Context) {
        let before = context.coordinator.asked
        context.coordinator.asked = asked
        guard before == nil ? atFirst : before != asked else { return }
        // The next turn of the run loop, when the new text view is in the window.
        let inside = inside
        RunLoop.main.perform { MainActor.assumeIsolated { Self.take(view, inside: inside, tries: 40) } }
    }

    /// Until the text still has the keys at the next look, for 2 s at most: a slow Mac has the text there later, and on macOS 15
    /// SwiftUI can give them back to the search.
    private static func take(_ view: NSView, inside: Bool, tries: Int) {
        if had(view, inside: inside) || tries == 0 { return }
        // A timer, not the main queue: that one stands still while a run loop turns inside work of its own.
        let again = Timer(timeInterval: 0.05, repeats: false) { [weak view] _ in
            MainActor.assumeIsolated { if let view { take(view, inside: inside, tries: tries - 1) } }
        }
        RunLoop.main.add(again, forMode: .common)
    }

    /// Whether the text had the keys already; if not, it gets them.
    private static func had(_ view: NSView, inside: Bool) -> Bool {
        guard let window = view.window else { return false }
        let here = view.convert(view.bounds, to: nil)
        var views = [window.contentView].compactMap { $0 }
        while let v = views.popLast() {
            let editable = (v as? NSTextView).map { $0.isEditable && !$0.isFieldEditor } ?? (v as? NSTextField)?.isEditable ?? false
            // Its own bounds too: since macOS 14 what is visible of a view can be more than the view.
            let there = v.convert(v.visibleRect.intersection(v.bounds), to: nil)
            let fits = !inside || (there.minX >= here.minX - 4 && there.maxX <= here.maxX + 4 && abs(there.midY - here.midY) < 8)
            if editable, fits, here.intersects(there) {
                if window.firstResponder === v { return true }
                if let editor = (v as? NSTextField)?.currentEditor(), window.firstResponder === editor { return true }
                window.makeFirstResponder(v)
                // A field takes all its text in hand: the cursor goes after it instead (SNG-15).
                if v is NSTextField, let editor = window.firstResponder as? NSTextView {
                    editor.setSelectedRange(NSRange(location: editor.string.utf16.count, length: 0))
                }
                return false
            }
            views += v.subviews
        }
        return false
    }
}
