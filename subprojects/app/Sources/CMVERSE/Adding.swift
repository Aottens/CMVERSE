import Foundation

/// SVC-02: the engine's answer to `find_songs`: songs `from` on of the `total` that match `text`.
struct SongsFound: Decodable { let text: String; let from, total: Int; let songs: [EngineState.Song] }

/// SVC-02: where the next one lands.
struct AddPlace: Equatable {
    /// The item of the service that was clicked; nil is the end.
    var clicked: String?
    /// What was added in a row, and of those the ones no state has shown yet.
    var row: [String] = [], unseen: Set<String> = []
    /// The clicked item came on or was left while its row goes on: it ends with the list or the Songs page.
    var over = false

    /// The id the next one goes below; nil is the end.
    func target(_ state: EngineState) -> String? {
        let there = { (id: String) in state.service.items.contains { $0.id == id } }
        if let last = row.last(where: { unseen.contains($0) || there($0) }), clicked != nil || unseen.contains(last) { return last }
        return clicked.flatMap { there($0) ? $0 : nil }
    }
    mutating func sent(_ id: String) { row.append(id); unseen.insert(id) }
    mutating func follow(_ state: EngineState) { unseen.subtract(state.service.items.map(\.id)) }
}

/// SVC-02, 13, 16: the open list.
struct Adding: Equatable {
    /// The field of the bottom bar, the + of the service or *Add below* of an item.
    enum From: Equatable { case field, plus, item(String) }
    let from: From
    /// *Add below*: that item, until the list closes.
    var own: AddPlace?
    var text = ""
    var songs: [EngineState.Song] = []
    var total: Int?
    /// The text `songs` belong to.
    var answered: String?
    var chosen: String?
    /// SVC-16: Enter waits for the results of its text.
    var waits = false
    var note: String?
    /// The `from` of the last further 50 that was asked.
    var asked = 0
    /// Arrows pressed before the results were there.
    var steps: [Int] = []

    init(_ from: From) {
        self.from = from
        if case .item(let id) = from { own = AddPlace(clicked: id) }
    }

    /// Enter adds the first only when there are words.
    var hasWords: Bool { text.contains { $0.isLetter || $0.isNumber } }

    mutating func seen(_ index: Int) -> [Command] {
        guard answered == text, let total, songs.count < total, index >= songs.count - 10, asked != songs.count else { return [] }
        asked = songs.count
        return [.findSongs(text, from: songs.count)]
    }

    mutating func choose(_ step: Int) -> [Command] {
        guard answered == text else { steps.append(step); return [] }
        guard !songs.isEmpty else { return [] }
        let at = songs.firstIndex { $0.id == chosen }.map { min(max($0 + step, 0), songs.count - 1) } ?? 0
        chosen = songs[safe: at]?.id
        return seen(at)
    }
}

extension UIState {
    func openAdding(_ from: Adding.From) -> [Command] {
        closeAdding()
        pageWaits = nil
        adding = Adding(from)
        return [.findSongs("", from: 0)]
    }

    func closeAdding() {
        adding = nil
        if place.over { place = AddPlace() }
    }

    func find(_ text: String) -> [Command] {
        guard var list = adding, list.text != text else { return [] }
        list.text = text
        list.chosen = nil; list.waits = false; list.note = nil; list.steps = []; list.asked = 0
        adding = list
        return [.findSongs(text, from: 0)]
    }

    /// SVC-16: any other key takes a waiting Enter and its line back.
    func takeBack() {
        if adding?.waits == true { adding?.waits = false }
        if adding?.note != nil { adding?.note = nil }
    }

    func seen(_ index: Int) -> [Command] { adding?.seen(index) ?? [] }

    func choose(_ step: Int) -> [Command] {
        takeBack()
        return adding?.choose(step) ?? []
    }

    /// Enter adds the chosen one, else the first; before the results of its text it waits for them (SVC-16).
    func enter(_ state: EngineState, off: String? = nil) -> [Command] {
        takeBack()
        guard let list = adding else { return [] }
        if let off { adding?.note = off; return [] }
        guard list.answered == list.text else {
            if list.hasWords || !list.steps.isEmpty { adding?.waits = true }
            return []
        }
        let song = list.chosen.flatMap { id in list.songs.first { $0.id == id } } ?? (list.hasWords ? list.songs.first : nil)
        return song.map { add(.song($0.id), state) } ?? []
    }

    /// Also with the list closed. The field is then empty and the list stays.
    func add(_ new: EngineState.New, _ state: EngineState, off: String? = nil) -> [Command] {
        if let off { adding?.note = off; return [] }
        var at = adding?.own ?? place
        let id = state.newID()
        var commands = [state.adding(new, below: at.target(state), id: id)]
        at.sent(id)
        if adding?.own != nil { adding?.own = at } else { place = at }
        added = id
        if var list = adding {
            list.chosen = nil; list.waits = false; list.note = nil; list.steps = []
            if !list.text.isEmpty {
                list.text = ""; list.asked = 0
                commands.append(.findSongs("", from: 0))
            }
            adding = list
        }
        return commands
    }

    /// SVC-17: *Add to service* on the *Songs* page: the chosen song, else the first one found for the words typed, now or when it is there.
    func addFromPage(typed: String, _ state: EngineState, off: String?) -> [Command] {
        pageWaits = nil
        guard off == nil else { return [] }
        if let id = openSong { return add(.song(id), state) }
        guard typed.contains(where: { $0.isLetter || $0.isNumber }) else { return [] }
        guard state.search == typed else { pageWaits = typed; return [] }
        return state.firstFound.map { add(.song($0.id), state) } ?? []
    }

    /// SVC-17: at each new state. Adds once when the results are those of the words waited for; a song chosen meanwhile ends the wait.
    func pageFollows(_ state: EngineState, off: String?) -> [Command] {
        guard let words = pageWaits else { return [] }
        if openSong == nil, state.search != words { return [] }
        pageWaits = nil
        guard openSong == nil, off == nil else { return [] }
        return state.firstFound.map { add(.song($0.id), state) } ?? []
    }

    /// An answer to another text is passed by; the first 50 replace, the next ones are added.
    func heard(_ found: SongsFound, _ state: EngineState, off: String? = nil) -> [Command] {
        guard var list = adding, found.text == list.text else { return [] }
        if found.from == 0 {
            list.songs = found.songs; list.total = found.total; list.answered = found.text; list.asked = 0
            if !found.songs.contains(where: { $0.id == list.chosen }) { list.chosen = nil }
        } else if list.answered == list.text, found.from == list.songs.count {
            // The library changed in between: from the start again.
            if found.total != list.total {
                list.asked = 0
                adding = list
                return [.findSongs(list.text, from: 0)]
            }
            list.songs += found.songs
        } else {
            return []
        }
        var commands: [Command] = []
        let steps = list.steps
        list.steps = []
        for step in steps { commands += list.choose(step) }
        let waited = list.waits
        list.waits = false
        adding = list
        return waited ? commands + enter(state, off: off) : commands
    }

    /// The connection is back: the text is asked again.
    func askAgain() -> [Command] {
        guard let text = adding?.text else { return [] }
        adding?.asked = 0
        return [.findSongs(text, from: 0)]
    }

    /// SVC-16: Esc empties the field, and closes the list when it is empty.
    func escape() -> [Command] {
        takeBack()
        if adding?.text.isEmpty == false { return find("") }
        closeAdding()
        return []
    }

    /// SVC-16: 2 s without results.
    func gaveUp() {
        guard adding?.waits == true else { return }
        adding?.waits = false
        adding?.note = Words.nothingAdded
    }

    /// The × beside where it adds.
    func toTheEnd() { place = AddPlace() }

    func addsBelow(_ state: EngineState) -> String? { (adding?.own ?? place).target(state) }

    /// The engine is gone: what was sent to it may never come.
    func addingLost() {
        place.unseen = []
        adding?.own?.unseen = []
    }

    /// SVC-02: how long the clicked item counts.
    func followPlace(from old: EngineState?, to new: EngineState) {
        place.follow(new)
        adding?.own?.follow(new)
        guard let old else { return }
        if old.service.id != new.service.id {
            place = AddPlace()
        } else if old.serviceItem != new.serviceItem, let clicked = place.clicked, old.serviceItem == clicked || new.serviceItem == clicked {
            if !place.row.isEmpty, adding != nil || page == .songs { place.over = true } else { place = AddPlace() }
        }
    }
}
