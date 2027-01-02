import Foundation

/// What the operator has open in this window and nobody else knows (UI-08, UI-09). Never what is live: that is the engine's.
@MainActor final class UIState: ObservableObject {
    /// With Prepare on a click only chooses; off at every start.
    @Published var prepare = false { didSet { if !prepare { chosen = nil } } }
    @Published private(set) var chosen: EngineState.Place?
    /// The item looked at while the middle does not follow the service (UI-08).
    @Published private(set) var looking: String?

    /// The middle shows the service's slides or the Screens page (UI-06); the rest of the window stays.
    enum Page { case service, layouts, screens, songs }
    /// SNG-04: the song chosen on the Songs page; this window's only.
    @Published var song: String?
    @Published var page: Page = .service
    /// SNG-05: the song open in the editor; it goes when the page is left.
    @Published var songDraft: SongDraft?
    /// SNG-10: the import on the Songs page; only *Cancel*, *Done* or a new one takes it away. `quitWaits`: *Quit* waits for its saving.
    @Published var importing: SongImport?
    @Published var quitWaits = false
    /// *Done* was pressed on a saving that failed; the engine still tries (SNG-18).
    @Published private(set) var unsavedImport: SongImport?

    /// UI-14: what has changes that are not saved.
    enum Unsaved { case song, layout }
    var unsaved: Unsaved? { songDraft?.changed == true ? .song : draft?.changed == true ? .layout : nil }

    /// LAY-08: the layout open on the Layouts page; undo lasts until the page is left.
    @Published var draft: LayoutDraft?
    /// Where the operator is going, or what to open, and what the changes of the draft would lose.
    enum Away: Equatable { case page(Page), draft(LayoutDraft), song(String), newSong(SongDraft), importing }
    @Published private(set) var asking: Away?

    /// For the alert. The setter does nothing on purpose: only the buttons answer, through `leave()` or `stay()`.
    var askingShown: Bool { get { asking != nil } set {} }

    @Published private(set) var removeAsked = false

    /// For the alert. The setter does nothing on purpose: only the buttons answer, through `confirmRemove()` or `keep()`.
    var removingShown: Bool { get { removeAsked } set {} }

    /// SVC-02, 13: the open list, where the next one lands, and the last one added (the service scrolls to it).
    @Published var adding: Adding?
    @Published var place = AddPlace()
    @Published var added: String?
    /// SVC-15: where a dragged song would land; the service draws a line there.
    @Published var dropGap: Int?
    /// SVC-17: the words of the *Songs* page whose first song is added once their results are there.
    @Published var pageWaits: String?
    /// SVC-14: the item whose drag was started last; no line is drawn at its own place. A drag that was cancelled leaves it, which
    /// does no harm: only an item's drag reads it, and each one sets it.
    var dragged: String?

    nonisolated init() {}

    /// At once when nothing would be lost; otherwise `asking` waits for `leave()` or `stay()`.
    func go(_ away: Away) {
        if away == .page(page) { return }
        // The song that is open is no other one: nothing is lost.
        if case .song(let id) = away, id == songDraft?.id { song = id; return }
        if unsaved != nil { asking = away } else { perform(away) }
    }
    func leave() { if let away = asking { asking = nil; perform(away) } }
    func stay() { asking = nil }
    private func perform(_ away: Away) {
        // SVC-02: leaving the Songs page ends a place that only waited for it.
        let onSongs = page == .songs
        defer { if onSongs, page != .songs, place.over { place = AddPlace() } }
        switch away {
        case .page(let p): page = p; if p != .layouts { draft = nil }; if p != .songs { songDraft = nil }
        case .draft(let d): page = .layouts; draft = d; songDraft = nil
        // The open one stays in sight until the engine gives the new one, without what was typed.
        case .song(let id): songDraft?.revert(); song = id
        // SNG-15: it is there at once; no row of the list is its.
        case .newSong(let new): page = .songs; song = nil; songDraft = new; draft = nil
        case .importing: page = .songs; song = nil; songDraft = nil; draft = nil
            // A second import would end the engine's word on the first: the one that is not saved is shown again.
            showUnsavedImport()
            if importing == nil { importing = SongImport() }
        }
    }

    /// The song the page shows as open: a search may have taken its row away.
    var openSong: String? { song ?? songDraft?.id }

    /// Types in that song: not in one that was left and stays in sight until the engine gives the next.
    func type(in id: String, _ change: (inout SongDraft) -> Void) {
        if var draft = songDraft, draft.id == id, openSong == id { change(&draft); songDraft = draft }
    }

    /// A song from the engine: of the open one it is the answer to a Save, of the chosen one it opens it.
    func took(_ new: SongDraft) {
        if songDraft?.id == new.id { songDraft?.saved() } else if song == new.id { songDraft = new }
    }

    /// *Remove*: asks first when the layout is saved or changed; an unsaved, unchanged draft goes at once.
    func remove() -> Command? {
        if let d = draft, d.base != nil || d.edited { removeAsked = true; return nil }
        return removing()
    }
    func confirmRemove() -> Command? {
        guard removeAsked else { return nil }
        removeAsked = false
        return removing()
    }
    func keep() { removeAsked = false }

    /// *Remove*: the draft goes; the engine is asked only for a layout that was saved.
    func removing() -> Command? {
        defer { draft = nil }
        return draft?.base.map { .removeLayout($0.id) }
    }

    /// A click: the slide command, or with Prepare on only the choice.
    func click(_ item: String, _ index: Int) -> Command? {
        guard prepare else { return .slide(item: item, index: index) }
        chosen = EngineState.Place(item: item, index: index, aside: nil)
        return nil
    }

    /// Enter makes the choice live. It stays chosen until the engine says so: a command can get lost.
    func enter() -> Command? {
        guard prepare, let chosen else { return nil }
        return .slide(item: chosen.item, index: chosen.index)
    }

    /// What the middle shows: the item looked at when the service has it, else what the engine's state says.
    func shown(_ state: EngineState) -> EngineState.Item? {
        looking.flatMap(state.item) ?? state.shown
    }

    /// A click on an item of the service: only the view changes, nothing is sent. Another item forgets the choice (UI-09).
    func look(at id: String, in state: EngineState) {
        let before = shown(state)?.id
        looking = id == state.shown?.id ? nil : id
        if place.clicked != id { place = AddPlace(clicked: id) }
        if shown(state)?.id != before { chosen = nil }
    }

    func goToLive() { looking = nil; chosen = nil; place = AddPlace() }

    /// Looking at another item while something is live: *Go to live* shows.
    func isAway(_ state: EngineState) -> Bool { looking != nil && looking != state.shown?.id && state.live != nil && !state.isBlack }

    /// The look goes when that item is live, gone or in another service. The choice goes when it is live, when the
    /// service changed or when the middle shows another item.
    func follow(from old: EngineState?, to new: EngineState) {
        followPlace(from: old, to: new)
        if let id = draft?.layout.id, draft?.base != nil || new.layouts.contains(where: { $0.id == id }) {
            draft?.follow(new.layouts.first { $0.id == id })
        }
        if let looking, new.live?.item == looking || new.item(looking) == nil
            || old.map({ $0.service.id != new.service.id }) == true { self.looking = nil }
        if let song, !new.found.contains(where: { $0.id == song }) { self.song = nil }
        guard let chosen else { return }
        let live = new.live == chosen && !new.isBlack && !new.isCleared
        // Another item edited, moved or added does not take the choice away; its own change or the service's does.
        let own = { (s: EngineState) in s.item(chosen.item) }
        let changed = old.map { $0.service.id != new.service.id || own($0) != own(new) } ?? false
        if live || changed || shown(new)?.id != chosen.item { self.chosen = nil }
    }
}

extension UIState {
    /// SNG-10: a message of the engine about an import; of another one than this window's nothing changes.
    func heard(_ message: SongImport.Message) {
        if importing?.id == message.id { importing?.heard(message) }
        if unsavedImport?.id == message.id {
            unsavedImport?.heard(message)
            if unsavedImport?.isSaving == false { unsavedImport = nil }
        }
    }

    /// The songs are being saved, or the engine still tries to: *Quit* waits (SNG-18).
    var importIsSaving: Bool { importing?.isSaving == true || unsavedImport != nil }

    /// *Done*: the sheet closes; what is not on the disk yet is still waited for (SNG-18).
    func importDone() {
        if let importing, importing.isSaving { unsavedImport = importing }
        importing = nil
    }

    /// The engine is gone, so nobody tries to save any more.
    func importLost() {
        importing?.lost()
        unsavedImport = nil
    }

    /// Puts the one that is not saved back on the sheet, when no other is on it.
    func showUnsavedImport() {
        guard importing == nil, let kept = unsavedImport else { return }
        importing = kept
        unsavedImport = nil
    }
}
