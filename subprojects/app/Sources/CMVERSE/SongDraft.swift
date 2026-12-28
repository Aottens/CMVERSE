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
    private var typed: [Field: String] = [:]
    var layout: String?
    var text: String
    /// What the last Save sent, until the engine answers.
    private var sent: [String: JSON]?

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
        get { typed[field] ?? Self.shown(base[Self.name(field)]) }
        set { typed[field] = field == .tempo ? String(newValue.filter { $0.isASCII && $0.isNumber }.prefix(3)) : newValue }
    }

    /// The song as it is now: a field nobody changed is as it came.
    private var whole: [String: JSON] {
        var o = base
        func put(_ key: String, _ value: JSON) { if value != .null || o[key] != nil { o[key] = value } }
        for (field, text) in typed where text != Self.shown(base[Self.name(field)]) { put(Self.name(field), Self.value(field, text)) }
        if layout != Self.string(base["layout"]) { put("layout", layout.map(JSON.string) ?? .null) }
        o["text"] = .string(text)
        return o
    }

    var changed: Bool { whole != base }
    /// Has the song broken into slides (SNG-05).
    var breaking: Command { .breakSong(.object(whole)) }

    mutating func save() -> Command {
        let now = whole
        sent = now
        return .song(.object(now))
    }

    /// The engine saved it: what was sent is the saved song; what was typed since stays, as not saved.
    // ponytail: one Save in flight is remembered; with two, the first answer counts for the second.
    mutating func saved() {
        guard let sent else { return }
        base = sent
        self.sent = nil
    }

    mutating func revert() {
        typed = [:]
        layout = Self.string(base["layout"])
        text = Self.string(base["text"]) ?? ""
    }
}
