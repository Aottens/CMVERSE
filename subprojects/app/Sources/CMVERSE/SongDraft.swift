import Foundation

/// SNG-01, SNG-05: a song as it is typed in the editor, before Save. Pure: no engine, no view. It holds the whole object as the
/// engine sent it, so what this app does not know goes back as it came; the text and the slides are the engine's to read.
struct SongDraft: Equatable {
    typealias JSON = EngineState.JSON
    enum Field: CaseIterable { case title, otherTitles, authors, copyright, ccli, language, key, tempo, tags, notes }

    let id: String
    /// The song as it was saved last.
    private var base: [String: JSON]
    /// The fields typed in, as typed: a list is split only when it is sent.
    private var fields: [Field: String] = [:]
    var layout: String?
    var text: String
    /// The arrangements once one was typed in, added or removed (SNG-03); nil is as saved.
    private var arranged: [String: String]?
    private var looked = SongDraft.standard
    /// The languages once one was typed in or added (SNG-02); nil is as saved.
    private var translated: [String: String]?
    private var open: String?
    /// What the last Save sent, until the engine answers.
    private var sent: [String: JSON]?
    /// What the engine knows of the song as typed (SNG-02): sent back to it untouched, and no part of the song.
    private var known: JSON?
    /// What went along with the Save on its way, and with the last one answered.
    private var sentKnown: JSON?
    private var savedKnown: JSON?
    /// A song the library does not have yet (SNG-15), until a Save is answered.
    private(set) var isNew = false

    /// SNG-15: an empty song with an id of its own.
    static func new(title: String) -> SongDraft { SongDraft(new: "song-" + UUID().uuidString.lowercased(), title: title) }

    private init(new id: String, title: String) {
        self.id = id
        text = ""
        base = ["id": .string(id), "title": .string(title), "text": .string("")]
        isNew = true
    }

    init?(_ json: JSON) {
        guard case .object(let o) = json, case .string(let id)? = o["id"], case .string? = o["title"], case .string(let text)? = o["text"] else { return nil }
        self.id = id
        self.text = text
        base = o
        layout = Self.string(o["layout"])
    }

    private static func string(_ value: JSON?) -> String? { if case .string(let s)? = value { return s }; return nil }

    private static func name(_ field: Field) -> String {
        switch field {
        case .title: return "title"
        case .otherTitles: return "other_titles"
        case .authors: return "authors"
        case .copyright: return "copyright"
        case .ccli: return "ccli"
        case .language: return "language"
        case .key: return "key"
        case .tempo: return "tempo"
        case .tags: return "tags"
        case .notes: return "notes"
        }
    }

    private static func shown(_ value: JSON?) -> String {
        switch value {
        case .string(let s)?: return s
        case .number(let n)?: return Int(exactly: n).map(String.init) ?? ""
        case .array(let a)?: return a.compactMap { string($0) }.joined(separator: "; ")
        default: return ""
        }
    }

    private static func value(_ field: Field, _ typed: String) -> JSON {
        switch field {
        case .otherTitles, .authors, .tags:
            return .array(typed.split(separator: ";").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }.map(JSON.string))
        case .key: return typed.trimmingCharacters(in: .whitespaces).isEmpty ? .null : .string(typed)
        case .tempo: return Int(typed).map { .number(Double($0)) } ?? .null
        case .title, .copyright, .ccli, .language, .notes: return .string(typed)
        }
    }

    subscript(field: Field) -> String {
        get { fields[field] ?? Self.shown(base[Self.name(field)]) }
        set { fields[field] = field == .tempo ? String(newValue.filter { $0.isASCII && $0.isNumber }.prefix(3)) : newValue }
    }

    // MARK: Languages (SNG-02)

    private var savedTranslations: [String: String] {
        guard case .object(let o)? = base["translations"] else { return [:] }
        return o.compactMapValues(Self.string)
    }

    private var translations: [String: String] { translated ?? savedTranslations }

    var languages: [String] { translations.keys.sorted() }

    /// The language whose text is open; nil is the song's own. Looking is no change.
    var tab: String? {
        get { open.flatMap { translations[$0] == nil ? nil : $0 } }
        set { open = newValue }
    }

    /// The text of the open tab.
    var typed: String {
        get { tab.flatMap { translations[$0] } ?? text }
        set {
            guard let tab else { text = newValue; return }
            var all = translations
            all[tab] = newValue
            translated = all
        }
    }

    /// A new language begins with the song's headings, as the engine gives them.
    @discardableResult mutating func addLanguage(_ name: String, _ headings: String) -> Bool {
        let name = name.trimmingCharacters(in: .whitespaces)
        let taken = languages + [self[.language].trimmingCharacters(in: .whitespaces)]
        if name.isEmpty || taken.contains(where: { $0.lowercased() == name.lowercased() }) { return false }
        var all = translations
        all[name] = headings
        translated = all
        open = name
        return true
    }

    // MARK: Arrangements (SNG-03)

    static let standard = "Standard"
    /// One chip of an order: a part to put in it, or the one at a place in it.
    enum Chip: Equatable, Codable { case part(String), placed(Int) }

    private var savedLines: [String: String] {
        var lines = [Self.standard: ""]
        if case .object(let o)? = base["arrangements"] {
            for (name, line) in o { lines[name] = Self.string(line) }
        }
        return lines
    }

    private var lines: [String: String] {
        get { arranged ?? savedLines }
        set { arranged = newValue }
    }

    /// The names, Standard first.
    var arrangements: [String] { [Self.standard] + lines.keys.filter { $0 != Self.standard }.sorted() }

    /// The one looked at; looking is no change.
    var arrangement: String {
        get { lines[looked] == nil ? Self.standard : looked }
        set { looked = newValue }
    }

    /// Its line of labels, as typed.
    var order: String {
        get { lines[arrangement] ?? "" }
        set { lines[arrangement] = newValue }
    }

    @discardableResult mutating func addArrangement(_ name: String) -> Bool {
        let name = name.trimmingCharacters(in: .whitespaces)
        if name.isEmpty || lines.keys.contains(where: { $0.lowercased() == name.lowercased() }) { return false }
        lines[name] = ""
        looked = name
        return true
    }

    mutating func removeArrangement() {
        if arrangement == Self.standard { return }
        lines[arrangement] = nil
        looked = Self.standard
    }

    /// The words of the line; an empty line is the order of the text, `parts`, where a part may come twice.
    func ordered(_ parts: [String]) -> [String] {
        let words = order.split(whereSeparator: \.isWhitespace).map(String.init)
        return words.isEmpty ? parts : words
    }

    /// Puts a part before the chip at `at`, or moves one there; `at` one past the last is the end.
    mutating func drop(_ chip: Chip, at: Int, _ parts: [String]) {
        var words = ordered(parts)
        let before = words
        guard at >= 0, at <= words.count else { return }
        switch chip {
        case .part(let label): words.insert(label, at: at)
        case .placed(let from):
            guard words.indices.contains(from) else { return }
            let word = words.remove(at: from)
            words.insert(word, at: at > from ? at - 1 : at)
        }
        if words != before { order = words.joined(separator: " ") }
    }

    mutating func takeOut(_ at: Int, _ parts: [String]) {
        var words = ordered(parts)
        guard words.indices.contains(at) else { return }
        words.remove(at: at)
        order = words.joined(separator: " ")
    }

    /// The song as it is now: a field nobody changed is as it came.
    private var whole: [String: JSON] {
        var o = base
        func put(_ key: String, _ value: JSON) { if value != .null || o[key] != nil { o[key] = value } }
        for (field, text) in fields where text != Self.shown(base[Self.name(field)]) { put(Self.name(field), Self.value(field, text)) }
        if layout != Self.string(base["layout"]) { put("layout", layout.map(JSON.string) ?? .null) }
        o["text"] = .string(text)
        if let arranged, arranged != savedLines { o["arrangements"] = .object(arranged.mapValues(JSON.string)) }
        if let translated, translated != savedTranslations { o["translations"] = .object(translated.mapValues(JSON.string)) }
        return o
    }

    /// What the engine says it knows of the typed song, with each broken answer.
    mutating func saw(_ known: JSON?) { self.known = known }

    private func told(_ song: [String: JSON]) -> JSON {
        var o = song
        o["known"] = known
        return .object(o)
    }

    /// The song as typed, without what the engine knows of it: a change of this asks for new slides.
    var sung: [String: JSON] { whole }
    var changed: Bool { whole != base }
    /// Has the song broken into slides (SNG-05).
    var breaking: Command { .breakSong(told(whole)) }

    mutating func save() -> Command {
        let now = whole
        sent = now
        sentKnown = known
        return .song(told(now))
    }

    /// The engine saved it: what was sent is the saved song; what was typed since stays, as not saved.
    // ponytail: one Save in flight is remembered; with two, the first answer counts for the second.
    mutating func saved() {
        guard let sent else { return }
        base = sent
        savedKnown = sentKnown
        self.sent = nil
        isNew = false
    }

    mutating func revert() {
        fields = [:]
        arranged = nil
        translated = nil
        open = nil
        known = savedKnown
        layout = Self.string(base["layout"])
        text = Self.string(base["text"]) ?? ""
    }
}
