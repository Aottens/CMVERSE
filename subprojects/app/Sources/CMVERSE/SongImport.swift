import Foundation

/// SNG-10, 16 to 18: one import as this window has it. Pure: the engine reads, compares and saves; this holds the list, what
/// is chosen in it and how far it is. The engine hears only of the import with this `id`.
struct SongImport: Equatable {
    enum Stage: Equatable {
        case choosing, reading(done: Int, of: Int?), listed, saving(done: Int, of: Int)
        case imported(added: Int, saved: Bool, why: String?)
        /// The connection was lost before it was done.
        case lost
    }
    /// What was chosen, kept to read it once more after the engine was gone.
    enum Source: Equatable { case files([String]), text(String) }
    /// The groups, in the engine's order.
    enum Kind: String, Decodable { case changed, unread, new, same }

    struct Row: Decodable, Equatable {
        let row: Int
        let kind: Kind
        let title, file: String
        let format, against, why: String?
        let differs, says, look: [String]
        private enum Key: String, CodingKey { case row, kind = "is", title, file, format, against, differs, says, look, why }
        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: Key.self)
            row = try c.decode(Int.self, forKey: .row)
            kind = try c.decode(Kind.self, forKey: .kind)
            title = try c.decode(String.self, forKey: .title)
            file = try c.decodeIfPresent(String.self, forKey: .file) ?? ""
            format = try c.decodeIfPresent(String.self, forKey: .format)
            against = try c.decodeIfPresent(String.self, forKey: .against)
            why = try c.decodeIfPresent(String.self, forKey: .why)
            differs = try c.decodeIfPresent([String].self, forKey: .differs) ?? []
            says = try c.decodeIfPresent([String].self, forKey: .says) ?? []
            look = try c.decodeIfPresent([String].self, forKey: .look) ?? []
        }
    }

    struct Group: Equatable { let kind: Kind; var rows: [Row] }

    /// A typed song of `import_row`, as far as it is shown.
    struct Typed: Decodable, Equatable {
        let title, text: String
        let copyright, ccli, key: String?
        let tempo: Double?
        let otherTitles, authors: [String]?
        let arrangements, translations: [String: String]?
        private enum Key: String, CodingKey { case title, text, copyright, ccli, key, tempo, otherTitles = "other_titles", authors, arrangements, translations }
        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: Key.self)
            title = try c.decodeIfPresent(String.self, forKey: .title) ?? ""
            text = try c.decodeIfPresent(String.self, forKey: .text) ?? ""
            copyright = try c.decodeIfPresent(String.self, forKey: .copyright)
            ccli = try c.decodeIfPresent(String.self, forKey: .ccli)
            key = try c.decodeIfPresent(String.self, forKey: .key)
            tempo = try c.decodeIfPresent(Double.self, forKey: .tempo)
            otherTitles = try c.decodeIfPresent([String].self, forKey: .otherTitles)
            authors = try c.decodeIfPresent([String].self, forKey: .authors)
            arrangements = try c.decodeIfPresent([String: String].self, forKey: .arrangements)
            translations = try c.decodeIfPresent([String: String].self, forKey: .translations)
        }
    }

    /// The four messages of the engine about an import.
    struct Message {
        enum Body {
            case progress(saving: Bool, done: Int, of: Int?), list([Row], passed: Int, more: Int, deeper: Int)
            case row(Int, theirs: Typed, yours: Typed?), imported(added: Int, saved: Bool, why: String?)
        }
        let id: String
        let body: Body

        private struct Wire: Decodable {
            let type: String
            let v: Int
            let id: String
            let phase, why: String?
            let done, of, passed, more, deeper, row, added: Int?
            let saved: Bool?
            let rows: [Row]?
            let theirs, yours: Typed?
            enum CodingKeys: String, CodingKey { case type, v, id = "import", phase, why, done, of, passed, more, deeper, row, added, saved, rows, theirs, yours }
        }

        init?(_ text: String) {
            guard let w = try? JSONDecoder().decode(Wire.self, from: Data(text.utf8)), w.v == 1 else { return nil }
            id = w.id
            switch w.type {
            case "import_progress":
                guard let done = w.done else { return nil }
                body = .progress(saving: w.phase == "saving", done: done, of: w.of)
            case "import_list":
                guard let rows = w.rows else { return nil }
                body = .list(rows, passed: w.passed ?? 0, more: w.more ?? 0, deeper: w.deeper ?? 0)
            case "import_row":
                guard let row = w.row, let theirs = w.theirs else { return nil }
                body = .row(row, theirs: theirs, yours: w.yours)
            case "imported":
                guard let added = w.added, let saved = w.saved else { return nil }
                body = .imported(added: added, saved: saved, why: w.why)
            default: return nil
            }
        }
    }

    /// A line of each side of the comparison; `differs` is marked.
    struct Pair: Equatable { let yours, theirs: String?; let differs: Bool }

    private(set) var id = UUID().uuidString.lowercased()
    private(set) var stage = Stage.choosing
    private(set) var source: Source?
    private(set) var groups: [Group] = []
    private(set) var passed = 0
    private(set) var more = 0
    private(set) var deeper = 0
    private var leftOut: Set<Int> = []
    private var both: Set<Int> = []
    /// The changed row whose texts are open, and what the engine sent of it.
    private(set) var looking: Int?
    private(set) var theirs: Typed?
    private(set) var yours: Typed?
    private(set) var pairs: [Pair] = []
    /// What is typed in the field to paste in.
    var pasted = ""
    /// *The same* was opened or closed by hand.
    var sameOpen: Bool?

    /// The engine drops a longer pasted text, and a message over 1 MiB costs the connection.
    static let pasteLimit = 500 * 1024
    static let messageLimit = 1_000_000
    /// The chosen files made a message that was not sent.
    private(set) var tooManyChosen = false

    var pasteTooLong: Bool { pasted.utf8.count > Self.pasteLimit }

    // MARK: What is asked of the engine

    func read(files: [URL]) -> Command { ask("import", ["paths": .array(files.map { .string($0.path) }), "text": .null]) }
    func read(text: String) -> Command { ask("import", ["text": .string(text)]) }
    var cancel: Command { ask("import_cancel") }

    private func ask(_ command: String, _ rest: [String: EngineState.JSON] = [:]) -> Command { .importing(command, id, rest) }

    /// Reads `source`; the same import once more has a new id, so that nothing of the old one is heard.
    /// Nil when the paths would make a message that costs the connection.
    mutating func begin(_ source: Source) -> Command? {
        var next = SongImport()
        next.source = source
        next.pasted = pasted
        next.stage = .reading(done: 0, of: nil)
        let command: Command
        switch source {
        case .files(let paths): command = next.read(files: paths.map { URL(fileURLWithPath: $0) })
        case .text(let text): command = next.read(text: text)
        }
        guard command.json.utf8.count <= Self.messageLimit else {
            tooManyChosen = true
            return nil
        }
        self = next
        return command
    }

    /// Opens the texts of a row and asks for them; the open one closes.
    mutating func look(at row: Int) -> Command? {
        let open = looking == row
        looking = open ? nil : row
        theirs = nil; yours = nil; pairs = []
        return open ? nil : ask("import_row", ["row": .number(Double(row))])
    }

    /// Once: saves what is chosen, when there is something.
    mutating func save() -> Command? {
        guard stage == .listed, count > 0 else { return nil }
        stage = .saving(done: 0, of: count)
        let list = { (rows: Set<Int>) in EngineState.JSON.array(rows.sorted().map { .number(Double($0)) }) }
        return ask("import_save", ["leave": list(leftOut), "both": list(both)])
    }

    // MARK: What is chosen

    private func rows(_ kind: Kind) -> [Row] { groups.first { $0.kind == kind }?.rows ?? [] }

    func isLeft(_ row: Int) -> Bool { leftOut.contains(row) }
    func isBoth(_ row: Int) -> Bool { both.contains(row) }

    /// *Leave out* of a new row.
    mutating func leave(_ row: Int, _ out: Bool) {
        guard rows(.new).contains(where: { $0.row == row }) else { return }
        if out { leftOut.insert(row) } else { leftOut.remove(row) }
    }

    /// *Keep both* of a changed row.
    mutating func keepBoth(_ row: Int, _ on: Bool) {
        guard rows(.changed).contains(where: { $0.row == row }) else { return }
        if on { both.insert(row) } else { both.remove(row) }
    }

    mutating func keepAllBoth(_ on: Bool) { both = on ? Set(rows(.changed).map(\.row)) : [] }

    /// All changed ones have this choice.
    func allAre(both on: Bool) -> Bool { on ? both.count == rows(.changed).count : both.isEmpty }

    var count: Int { rows(.new).count - leftOut.count + both.count }
    var button: String { Words.importSongs(count) }

    /// The titles of the songs that are saved by this import, as Finder sorts them (SNG-18).
    var chosen: [String] {
        (rows(.new).filter { !leftOut.contains($0.row) } + rows(.changed).filter { both.contains($0.row) })
            .map(\.title).sorted { $0.localizedStandardCompare($1) == .orderedAscending }
    }

    var sameIsOpen: Bool { sameOpen ?? (rows(.same).count <= 20) }

    // MARK: What is heard

    mutating func heard(_ message: Message) {
        guard message.id == id else { return }
        switch message.body {
        case .progress(let saving, let done, let of):
            switch stage {
            case .choosing, .reading: if !saving { stage = .reading(done: done, of: of) }
            case .saving: if saving { stage = .saving(done: done, of: of ?? done) }
            default: break
            }
        case .list(let rows, let passed, let more, let deeper):
            switch stage {
            case .choosing, .reading: break
            default: return
            }
            var groups: [Group] = []
            for row in rows {
                if let i = groups.firstIndex(where: { $0.kind == row.kind }) { groups[i].rows.append(row) } else { groups.append(Group(kind: row.kind, rows: [row])) }
            }
            self.groups = groups
            self.passed = passed
            self.more = more
            self.deeper = deeper
            stage = .listed
        case .row(let row, let theirs, let yours):
            guard row == looking else { return }
            self.theirs = theirs
            self.yours = yours
            let differs = rows(.changed).first { $0.row == row }?.differs ?? []
            pairs = Self.compare(yours.map { Self.lines($0, differs) } ?? [], Self.lines(theirs, differs), exact: differs.contains("chords"))
        case .imported(let added, let saved, let why):
            switch stage {
            case .saving, .imported(_, false, _): stage = .imported(added: added, saved: saved, why: why)
            default: break
            }
        }
    }

    /// The songs are being saved, or the engine still tries to.
    var isSaving: Bool {
        switch stage {
        case .saving, .imported(_, false, _): return true
        default: return false
        }
    }

    /// The engine is gone: what it had of this import is too, but for what is on its disk.
    mutating func lost() {
        switch stage {
        case .choosing, .lost, .imported(_, true, _): return
        default: stage = .lost
        }
    }

    // MARK: The two texts

    /// What is compared of a song: the fields that differ, its text, and its translations when those do.
    static func lines(_ song: Typed, _ differs: [String]) -> [String] {
        var lines: [String] = []
        func field(_ key: String, _ name: String, _ value: String?) {
            if differs.contains(key) { lines.append("\(name): \(value ?? Words.importNothing)") }
        }
        field("title", Words.differs("title"), ([song.title] + (song.otherTitles ?? [])).joined(separator: "; "))
        field("authors", Words.differs("authors"), song.authors?.joined(separator: "; "))
        field("copyright", Words.differs("copyright"), song.copyright)
        field("number", Words.differs("number"), song.ccli)
        field("key", Words.differs("key"), song.key)
        field("tempo", Words.differs("tempo"), song.tempo.map { String(format: "%g", $0) })
        if differs.contains("order") {
            for (name, order) in (song.arrangements ?? [:]).sorted(by: { $0.key < $1.key }) {
                lines.append("\(name): \(order.isEmpty ? Words.orderPrompt : order)")
            }
        }
        lines += song.text.components(separatedBy: "\n")
        if differs.contains("translations") {
            for (language, text) in (song.translations ?? [:]).sorted(by: { $0.key < $1.key }) {
                lines += ["", language] + text.components(separatedBy: "\n")
            }
        }
        return lines
    }

    /// Side by side: lines that are in both stand on one row; capitals, accents and punctuation make no difference (SNG-16),
    /// but with other chords every character counts.
    static func compare(_ yours: [String], _ theirs: [String], exact: Bool) -> [Pair] {
        func key(_ line: String) -> String {
            guard !exact else { return line.trimmingCharacters(in: .whitespaces) }
            return line.folding(options: [.caseInsensitive, .diacriticInsensitive], locale: nil).filter { $0.isLetter || $0.isNumber }
        }
        var gone: Set<Int> = [], come: Set<Int> = []
        for change in theirs.map(key).difference(from: yours.map(key)) {
            switch change {
            case .remove(let offset, _, _): gone.insert(offset)
            case .insert(let offset, _, _): come.insert(offset)
            }
        }
        var pairs: [Pair] = [], i = 0, j = 0
        while i < yours.count || j < theirs.count {
            var left: [String] = [], right: [String] = []
            while i < yours.count, gone.contains(i), let line = yours[safe: i] { left.append(line); i += 1 }
            while j < theirs.count, come.contains(j), let line = theirs[safe: j] { right.append(line); j += 1 }
            if left.isEmpty && right.isEmpty {
                pairs.append(Pair(yours: yours[safe: i], theirs: theirs[safe: j], differs: false))
                i += 1; j += 1
            } else {
                for n in 0..<max(left.count, right.count) { pairs.append(Pair(yours: left[safe: n], theirs: right[safe: n], differs: true)) }
            }
        }
        return pairs
    }
}

extension Command {
    /// The message as it goes to the engine.
    var json: String { text }
}
