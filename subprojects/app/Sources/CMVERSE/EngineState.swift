import Foundation

extension Array {
    subscript(safe index: Int) -> Element? { indices.contains(index) ? self[index] : nil }
}

/// The daemon's state, as `subprojects/engine/INTERFACE.md` has it (UI-05). A key it does not know is skipped.
struct EngineState: Decodable, Equatable {
    struct Service: Decodable, Equatable { let id, name, look: String; let items: [Item] }
    struct Item: Decodable, Equatable { let id, kind, title: String; let key: String?; let slides: [Slide]; let aside: [Slide]? }
    struct Slide: Decodable, Equatable { let label: String?; let text: String }
    struct Place: Decodable, Equatable { let item: String; let index: Int; let aside: String? }
    struct Scene: Decodable, Equatable { let slide: Picture? }
    struct Picture: Decodable, Equatable { let width, height: Double; let boxes: [Box] }
    struct Box: Decodable, Equatable { let x, y, w, h: Double; let text: String }
    struct Output: Decodable, Equatable { let on, ready: Bool }
    struct Message: Decodable, Equatable { let text: String }
    struct Song: Decodable, Equatable { let id, title: String; let key: String? }
    /// What the operator adds; the song case holds the library song's id.
    enum New: Equatable { case song(String), heading(String), blank }

    let service: Service
    let live, next: Place?
    /// After a start (ENG-08): `live` says where the service was, and every screen is black until a live command.
    let black: Bool?
    let why: String?
    /// Both are newer than the first engines, so an older one is still read.
    let saved: Bool?
    let leading: String?
    /// The library's songs; an older engine has none.
    let songs: [Song]?
    /// By name; `nil` when the screen cannot be drawn.
    let screens: [String: Scene?]
    let messages: [Message]
    /// The output the daemon drives; `nil` when there is none (INTERFACE.md, `state`).
    let output: Output?

    enum Mark { case live, next }
    /// What the GO block says of a place: where, which part, and the first words.
    struct Words: Equatable { let place: String; let label: String?; let first: String }
    struct Screen { let name: String; let scene: Scene? }

    private func item(_ place: Place?) -> Item? { place.flatMap { p in service.items.first { $0.id == p.item } } }

    /// The labels a part key can reach (LIV-02): the live item's slides, then what is beside its arrangement.
    var liveParts: [String] {
        guard let item = item(live) else { return [] }
        return (item.slides + (item.aside ?? [])).compactMap(\.label)
    }

    var isBlack: Bool { black == true }

    /// UI-11: what a screen says of its output, and what covers it.
    var outputSays: String { output == nil ? CMVERSE.Words.noOutput : CMVERSE.Words.onOutput }
    var covers: String? { isBlack ? CMVERSE.Words.black : nil }

    /// SVC-13: the new item goes below `below`, else at the end; `nil` is the top of an empty service.
    func adding(_ new: New, below: String?, id: String) -> Command {
        .add(id: id, new, after: below ?? service.items.last?.id)
    }

    func newID() -> String {
        while true {
            let id = "i" + UUID().uuidString.replacingOccurrences(of: "-", with: "").prefix(8).lowercased()
            if !service.items.contains(where: { $0.id == id }) { return id }
        }
    }

    /// SVC-14: one place up (-1) or down (+1); nil at the ends.
    func moved(_ id: String, by step: Int) -> Command? {
        guard let at = service.items.firstIndex(where: { $0.id == id }), let target = service.items[safe: at + step] else { return nil }
        return dropped(id, on: target.id)
    }

    /// Down lands after the target, up before it.
    func dropped(_ id: String, on target: String) -> Command? {
        let ids = service.items.map(\.id)
        guard let from = ids.firstIndex(of: id), let to = ids.firstIndex(of: target), from != to else { return nil }
        return .move(item: id, after: from < to ? target : (to > 0 ? ids[to - 1] : nil))
    }

    /// SVC-03: the live item stays, also while black after a start.
    func removeOff(_ item: Item) -> String? { live?.item == item.id ? CMVERSE.Words.liveItemStays : nil }

    /// The middle shows the live item, before the first Go the one Go brings.
    var shown: Item? { item(live) ?? item(next) }

    /// UI-07: the item stands before the live one in the service. The place counts also while black.
    func isPast(_ item: Item) -> Bool {
        guard let live, let at = service.items.firstIndex(where: { $0.id == live.item }),
              let this = service.items.firstIndex(where: { $0.id == item.id }) else { return false }
        return this < at
    }

    /// A slide is past when its item is, or it comes before the live one in the live item.
    func isPast(_ item: Item, _ index: Int) -> Bool { isPast(item) || (live?.item == item.id && index < (live?.index ?? 0)) }

    var itemCount: Int { service.items.filter { $0.kind != "heading" }.count }

    func mark(_ item: Item, _ index: Int) -> Mark? {
        if isLive(item), let live, live.index == index, live.aside == nil { return .live }
        if let next, next.item == item.id, next.index == index { return .next }
        return nil
    }

    func isLive(_ item: Item) -> Bool { !isBlack && live?.item == item.id }

    /// How far the live item is: `1/4`, or the part's name when it is shown beside the arrangement.
    func progress(_ item: Item) -> String? {
        guard let live, live.item == item.id, item.slides.indices.contains(live.index) else { return nil }
        return live.aside ?? "\(live.index + 1)/\(item.slides.count)"
    }

    var now: Words? { words(live) }
    var coming: Words? { words(next) }

    /// The daemon's places are never trusted to be inside what it sent.
    private func words(_ place: Place?) -> Words? {
        guard let place, let item = item(place) else { return nil }
        let title = item.title.isEmpty ? CMVERSE.Words.untitled : item.title
        if let aside = place.aside {
            return Words(place: title, label: aside, first: item.aside?.first { $0.label == aside }.map(firstLine) ?? "")
        }
        guard let slide = item.slides[safe: place.index] else { return nil }
        let first = firstLine(slide)
        return Words(place: CMVERSE.Words.place(title, place.index + 1, item.slides.count), label: slide.label, first: first)
    }

    private func firstLine(_ slide: Slide) -> String {
        slide.text.split(separator: "\n").first.map { $0.trimmingCharacters(in: .whitespaces) } ?? ""
    }

    /// UI-10: what the GO block says under GO: the next slide, with its item when Go leaves this one, else why Go brings nothing.
    var goLine: String? {
        guard let coming, let next else { return why }
        if live?.item != next.item, let title = item(next)?.title {
            return CMVERSE.Words.nextItemLine(title.isEmpty ? CMVERSE.Words.untitled : title, coming.label, coming.first)
        }
        return CMVERSE.Words.nextLine(coming.label, coming.first)
    }

    /// UI-05: the leading screen first, the rest by name.
    var orderedScreens: [Screen] {
        screens.keys.sorted { ($0 == leading ? 0 : 1, $0) < ($1 == leading ? 0 : 1, $1) }.map { Screen(name: $0, scene: screens[$0] ?? nil) }
    }
}
