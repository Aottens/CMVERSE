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
    struct Message: Decodable, Equatable { let text: String }

    let service: Service
    let live, next: Place?
    /// After a start (ENG-08): `live` says where the service was, and every screen is black until a live command.
    let black: Bool?
    let why: String?
    /// Both are newer than the first engines, so an older one is still read.
    let saved: Bool?
    let leading: String?
    /// By name; `nil` when the screen cannot be drawn.
    let screens: [String: Scene?]
    let messages: [Message]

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

    /// The middle shows the live item, before the first Go the one Go brings.
    var shown: Item? { item(live) ?? item(next) }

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
        if let aside = place.aside { return Words(place: title, label: aside, first: "") }
        guard let slide = item.slides[safe: place.index] else { return nil }
        let first = slide.text.split(separator: "\n").first.map { $0.trimmingCharacters(in: .whitespaces) } ?? ""
        return Words(place: CMVERSE.Words.place(title, place.index + 1, item.slides.count), label: slide.label, first: first)
    }

    // ponytail: the contract does not yet say which screen is the room; it is the one named "room". Change when it does.
    var orderedScreens: [Screen] {
        screens.keys.sorted { ($0 == "room" ? 0 : 1, $0) < ($1 == "room" ? 0 : 1, $1) }.map { Screen(name: $0, scene: screens[$0] ?? nil) }
    }
}
