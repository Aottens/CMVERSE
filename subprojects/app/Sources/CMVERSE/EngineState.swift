import Foundation

extension Array {
    subscript(safe index: Int) -> Element? { indices.contains(index) ? self[index] : nil }
}

/// The daemon's state, as `subprojects/engine/INTERFACE.md` has it (UI-05). A key it does not know is skipped.
struct EngineState: Decodable, Equatable {
    struct Service: Decodable, Equatable { let id, name, look: String; let items: [Item] }
    struct Item: Decodable, Equatable { let id, kind, title: String; let key: String?; let slides: [Slide]; let aside: [Slide]? }
    struct Slide: Decodable, Equatable { let label: String?; let text: String; var translations: [String: String]? = nil }
    /// `piece`: which slide of a part from aside; `gone`: the live slide was edited away (LIV-09).
    struct Place: Decodable, Equatable { let item: String; let index: Int; let aside: String?; var piece: Int? = nil; var gone: Bool? = nil }
    struct Scene: Decodable, Equatable { let slide: Picture? }
    struct Picture: Decodable, Equatable { let width, height: Double; let boxes: [Box] }
    struct Box: Decodable, Equatable { let x, y, w, h: Double; let text: String }
    struct Output: Decodable, Equatable { let on, ready: Bool }
    struct Display: Decodable, Equatable { let display, name: String; let width, height: Int; let rate: Double; let main: Bool; let mirrors: String? }
    struct OutputInfo: Decodable, Equatable { let name: String; let display: String?; let screens: [String]; let state: String; let why: String?; let test: Bool? }
    /// OUT-13: the routes of this computer, as `routes.json` holds them.
    struct Rect: Decodable, Equatable {
        let x, y, w, h: Double
        var json: [String: Any] { ["x": x, "y": y, "w": w, "h": h] }
    }
    struct Route: Decodable, Equatable { let screen: String; let part: Rect?; let place: Rect? }
    /// LAY-08: a JSON value, so a layout is sent back as it came (what the editor does not model survives).
    enum JSON: Decodable, Equatable {
        case object([String: JSON]), array([JSON]), string(String), number(Double), bool(Bool), null
        init(from decoder: Decoder) throws {
            let c = try decoder.singleValueContainer()
            if c.decodeNil() { self = .null }
            else if let v = try? c.decode(Bool.self) { self = .bool(v) }
            else if let v = try? c.decode(Double.self) { self = .number(v) }
            else if let v = try? c.decode(String.self) { self = .string(v) }
            else if let v = try? c.decode([JSON].self) { self = .array(v) }
            else { self = .object(try c.decode([String: JSON].self)) }
        }
        var any: Any {
            switch self {
            case .object(let o): return o.mapValues(\.any)
            case .array(let a): return a.map(\.any)
            case .string(let s): return s
            case .number(let n): return NSNumber(value: n)
            case .bool(let b): return b
            case .null: return NSNull()
            }
        }
    }
    struct Zone: Decodable, Equatable { let name: String; let x, y, w, h: Double }
    /// `content` is the kind: `slide`, `next_slide`, … or the key of an object content (`text`, `shape`).
    struct LayoutBox: Decodable, Equatable {
        let rect: Rect; let content: String; let zone: String?
        private enum CodingKeys: String, CodingKey { case x, y, w, h, content, zone }
        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: CodingKeys.self)
            rect = Rect(x: try c.decode(Double.self, forKey: .x), y: try c.decode(Double.self, forKey: .y), w: try c.decode(Double.self, forKey: .w), h: try c.decode(Double.self, forKey: .h))
            if let kind = try? c.decode(String.self, forKey: .content) { content = kind }
            else { content = (try c.decode([String: JSON].self, forKey: .content)).keys.first ?? "" }
            zone = try c.decodeIfPresent(String.self, forKey: .zone)
        }
    }
    struct Layout: Decodable, Equatable {
        let id, name: String; let width, height: Double; let stage: Bool; let zones: [Zone]; let boxes: [LayoutBox]
        /// The whole object as the engine sent it.
        let whole: JSON
        private enum CodingKeys: String, CodingKey { case id, name, width, height, stage, zones, boxes }
        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: CodingKeys.self)
            id = try c.decode(String.self, forKey: .id); name = try c.decode(String.self, forKey: .name)
            width = try c.decode(Double.self, forKey: .width); height = try c.decode(Double.self, forKey: .height)
            stage = try c.decodeIfPresent(Bool.self, forKey: .stage) ?? false
            zones = try c.decodeIfPresent([Zone].self, forKey: .zones) ?? []
            boxes = try c.decode([LayoutBox].self, forKey: .boxes)
            whole = try JSON(from: decoder)
        }
        /// A layout that exists only for this: no boxes, as small as a layout can be.
        init(blank id: String, name: String) {
            self.id = id; self.name = name; width = 16; height = 16; stage = false; zones = []; boxes = []
            whole = .object(["id": .string(id), "name": .string(name), "width": .number(16), "height": .number(16), "boxes": .array([])])
        }
        /// Layout from a dictionary as the engine writes one; nil when it does not read.
        static func read(_ dict: [String: Any]) -> Layout? {
            guard JSONSerialization.isValidJSONObject(dict), let data = try? JSONSerialization.data(withJSONObject: dict) else { return nil }
            return try? JSONDecoder().decode(Layout.self, from: data)
        }
        /// LAY-08: an edit goes into the whole object, so what the app does not model survives; nil when the result does not read.
        func editing(_ edit: (inout [String: Any]) -> Void) -> Layout? {
            guard var object = whole.any as? [String: Any] else { return nil }
            edit(&object)
            return Layout.read(object)
        }
    }
    struct RouteOutput: Decodable, Equatable {
        let name: String; let display: String?; let width, height: Int; let routes: [Route]
        var json: [String: Any] {
            ["name": name, "display": display ?? NSNull(), "width": width, "height": height,
             "routes": routes.map { ["screen": $0.screen, "part": $0.part?.json ?? NSNull(), "place": $0.place?.json ?? NSNull()] as [String: Any] }]
        }
    }
    /// How an output stands; a state this app does not know is waiting.
    enum Standing { case on, test, waiting, gone }
    struct DisplayRow: Equatable { let number: Int; let name, size: String; let note: String?; let isProblem: Bool; let output: String? }
    struct OutputRow: Equatable { let name, word: String; let standing: Standing; let why: String?; let display: String; let screens: [String] }
    struct OutputSays { let word: String; let standing: Standing? }
    struct Message: Decodable, Equatable { let text: String }
    struct Song: Decodable, Equatable { let id, title: String; let key: String? }
    /// What the operator adds; the song case holds the library song's id.
    enum New: Equatable { case song(String), heading(String), blank }

    let service: Service
    let live, next: Place?
    /// The part and the words the screens have, also while an edit waits (UI-10, LIV-09); an older engine has none.
    private let on: Slide?
    /// LIV-03: the song that is on without being in the service, and where the service is meanwhile; an older engine has neither.
    private let offList: Item?
    private let servicePlace: Place?
    func isOffList(_ item: Item) -> Bool { item.id == offList?.id }
    /// The service's items and the song off the list.
    func item(_ id: String) -> Item? { service.items.first { $0.id == id } ?? (offList?.id == id ? offList : nil) }
    /// Where the service is: with a song off the list, not where the screens are.
    private var serviceAt: Place? { offList == nil ? live : servicePlace }
    var serviceItem: String? { serviceAt?.item }
    /// After a start (ENG-08): `live` says where the service was, and every screen is black until a live command.
    let black: Bool?
    /// LIV-06..08: *Black* and the screens it covers now, the cleared slide, and whether *Restore* has something; an older engine has none.
    private let blackOn: Bool?
    private let covered: [String]?
    private let cleared: Bool?
    private let restore: Bool?
    var isBlackOn: Bool { blackOn == true }
    var isCleared: Bool { cleared == true }
    var canRestore: Bool { restore == true }
    /// LIV-09: a screen would look different after `update_live`.
    private let changed: Bool?
    var isChanged: Bool { changed == true }
    let why: String?
    /// Both are newer than the first engines, so an older one is still read.
    let saved: Bool?
    let leading: String?
    /// The library's songs; an older engine has none.
    let songs: [Song]?
    /// SNG-04: the text the engine searches the library with; an older engine has none.
    let search: String?
    /// SNG-04: the ids the search found, in order; an older engine has none.
    private let foundIDs: [String]?

    /// Whether the search has a song of the library, without making the list.
    func finds(_ id: String) -> Bool { foundIDs?.contains(id) ?? true }

    /// The first song of `found`, without making the list (SVC-17).
    var firstFound: Song? {
        guard let ids = foundIDs else { return songs?.first }
        return ids.first.flatMap { id in songs?.first { $0.id == id } }
    }

    /// What the search found; with no `found` from an older engine, every song.
    var found: [Song] {
        let all = songs ?? []
        guard let ids = foundIDs else { return all }
        let byID = Dictionary(all.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
        return ids.compactMap { byID[$0] }
    }

    /// The id after moving `step` in the list; nil or a song no longer found gives the first, the ends hold.
    func picking(_ chosen: String?, _ step: Int) -> String? {
        let list = found
        guard let at = chosen.flatMap({ id in list.firstIndex { $0.id == id } }) else { return list.first?.id }
        return list[safe: min(max(at + step, 0), list.count - 1)]?.id
    }
    /// SNG-15: the title a new song begins with: what was searched for and not found.
    var newTitle: String { found.isEmpty ? (search ?? "").trimmingCharacters(in: .whitespaces) : "" }

    /// Why the list is empty, when it is.
    var songsNote: String? {
        guard songs != nil, found.isEmpty else { return nil }
        let text = search ?? ""
        return text.trimmingCharacters(in: .whitespaces).isEmpty ? CMVERSE.Words.noSongs : CMVERSE.Words.noSong(text)
    }
    /// By name; `nil` when the screen cannot be drawn.
    let screens: [String: Scene?]
    let messages: [Message]
    /// The output the daemon drives; `nil` when there is none (INTERFACE.md, `state`).
    let output: Output?
    /// OUT-02, OUT-09: the displays and each output's state; an older engine sends neither.
    let displays: [Display]?
    let outputs: [OutputInfo]?
    /// OUT-13: what the Screens page edits; an older engine sends none.
    let routes: [RouteOutput]?
    /// OUT-09: *Lock screens*, the engine's; an older engine has none.
    let locked: Bool?
    var isLocked: Bool { locked == true }
    /// LAY-05: the look in use and every look; an older engine sends neither.
    let look: String?
    let looks: [Look]?
    struct Look: Decodable, Equatable { let id, name: String }
    func lookOn(_ l: Look) -> Bool { l.id == look }
    func choosing(_ l: Look) -> Command? { lookOn(l) ? nil : .look(l.id) }
    /// OUT-13: every screen a route can take, also before a look is live; an older engine has none.
    private let names: [String]?
    var screenNames: [String] { names ?? [] }

    /// LAY-08: the layouts of this computer, whole; an older engine has none.
    private let layoutList: [Layout]?
    var layouts: [Layout] { layoutList ?? [] }

    private enum CodingKeys: String, CodingKey {
        case service, live, next, on = "words", offList = "off_list", servicePlace = "service_place", black, blackOn = "black_on", covered, cleared, restore, changed, why, saved, leading, songs, search, foundIDs = "found", screens, messages, output, displays, outputs, routes, locked, look, looks
        case names = "screen_names", layoutList = "layouts"
    }
    var lockSwitch: Command { .lock(!isLocked) }
    var blackSwitch: Command { .black(!isBlackOn) }

    /// `cleared` is the live place with its words off every screen (LIV-06).
    enum Mark { case live, cleared, next }
    /// What the GO block says of a place: where, which part, and the first words.
    struct Words: Equatable { let place: String; let label: String?; let first: String }
    struct Screen { let name: String; let scene: Scene? }

    private func item(_ place: Place?) -> Item? { place.flatMap { item($0.item) } }

    /// The labels a part key can reach (LIV-02): the live item's slides, then what is beside its arrangement.
    var liveParts: [String] {
        guard let item = item(live) else { return [] }
        return (item.slides + (item.aside ?? [])).compactMap(\.label)
    }

    var isBlack: Bool { black == true }

    /// UI-11: what a screen says of its output: the worst state of the outputs that carry it.
    func outputSays(_ screen: String) -> OutputSays {
        guard let outputs else { return OutputSays(word: output == nil ? CMVERSE.Words.noOutput : CMVERSE.Words.onOutput, standing: nil) }
        let all = outputs.filter { $0.screens.contains(screen) }.map(Self.standing)
        guard let worst = all.contains(.gone) ? .gone : all.contains(.waiting) ? .waiting : all.contains(.test) ? .test : all.first else {
            return OutputSays(word: CMVERSE.Words.noOutput, standing: nil)
        }
        return OutputSays(word: Self.word(worst), standing: worst)
    }

    private static func standing(_ o: OutputInfo) -> Standing {
        o.state == "on" ? (o.test == true ? .test : .on) : o.state == "gone" ? .gone : .waiting
    }
    static func word(_ s: Standing) -> String {
        s == .on ? CMVERSE.Words.on : s == .test ? CMVERSE.Words.testPicture : s == .gone ? CMVERSE.Words.gone : CMVERSE.Words.waiting
    }

    /// OUT-02: one row per display, numbered in the order given.
    var displayRows: [DisplayRow] {
        (displays ?? []).enumerated().map { index, d in
            let note = d.main ? CMVERSE.Words.operatorsDisplay : d.mirrors.map(CMVERSE.Words.mirrors)
            return DisplayRow(number: index + 1, name: d.name, size: CMVERSE.Words.size(d.width, d.height, d.rate), note: note,
                              isProblem: d.mirrors != nil && !d.main,
                              output: outputs?.first { $0.display == d.display }.map { CMVERSE.Words.outputName($0.name) })
        }
    }

    /// OUT-09: one row per output.
    var outputRows: [OutputRow] {
        (outputs ?? []).map { o in
            let standing = Self.standing(o)
            return OutputRow(name: CMVERSE.Words.outputName(o.name), word: Self.word(standing), standing: standing, why: o.why,
                             display: displays?.first { $0.display == o.display }?.name ?? CMVERSE.Words.notThere, screens: o.screens)
        }
    }
    /// LIV-08: what a preview says covers its screen; black hides that the slide is cleared.
    func covers(_ screen: String) -> String? {
        if isBlack || covered?.contains(screen) == true { return CMVERSE.Words.black }
        return isCleared ? CMVERSE.Words.cleared : nil
    }

    /// SVC-13: the new item goes below `below`, else at the end; `nil` is the top of an empty service.
    func adding(_ new: New, below: String?, id: String) -> Command {
        .add(id: id, new, after: (below == offList?.id ? nil : below) ?? service.items.last?.id)
    }

    /// SVC-15: dropped at place `gap`: 0 is the top, n below the n-th item; nil outside the service.
    func adding(_ new: New, at gap: Int, id: String) -> Command? {
        guard (0...service.items.count).contains(gap) else { return nil }
        return .add(id: id, new, after: service.items[safe: gap - 1]?.id)
    }

    /// SVC-14: dragged to place `gap`, as above; nil on its own place, above or below itself.
    func moving(_ id: String, to gap: Int) -> Command? {
        guard (0...service.items.count).contains(gap), let from = service.items.firstIndex(where: { $0.id == id }),
              gap != from, gap != from + 1 else { return nil }
        return .move(item: id, after: service.items[safe: gap - 1]?.id)
    }

    /// SVC-15: the upper half of a row is the place above it, the lower half the one below.
    func gap(over id: String, y: CGFloat, height: CGFloat) -> Int? {
        service.items.firstIndex { $0.id == id }.map { y < height / 2 ? $0 : $0 + 1 }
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

    /// SVC-03: the live item stays, also while black after a start; with a song off the list, the item the service is in (LIV-03).
    func removeOff(_ item: Item) -> String? { serviceAt?.item == item.id ? CMVERSE.Words.liveItemStays : nil }

    /// The middle shows the live item, before the first Go the one Go brings.
    var shown: Item? { item(live) ?? item(next) }

    /// UI-07: the item stands before the live one in the service. The place counts also while black.
    func isPast(_ item: Item) -> Bool {
        guard let place = serviceAt, let at = service.items.firstIndex(where: { $0.id == place.item }),
              let this = service.items.firstIndex(where: { $0.id == item.id }) else { return false }
        return this < at
    }

    /// A slide is past when its item is, or it comes before the live one in the live item.
    func isPast(_ item: Item, _ index: Int) -> Bool { isPast(item) || (live?.item == item.id && index < (live?.index ?? 0)) }

    var itemCount: Int { service.items.filter { $0.kind != "heading" }.count }

    func mark(_ item: Item, _ index: Int) -> Mark? {
        if !isBlack, let live, live.item == item.id, live.index == index, live.aside == nil, live.gone != true { return isCleared ? .cleared : .live }
        if let next, next.item == item.id, next.index == index, next.aside == nil { return .next }
        return nil
    }

    /// What the row of the item the service is in says (UI-07): on, cleared (LIV-06), or left for a song off the list (LIV-03).
    enum Stand { case live, cleared, left }
    func stand(_ item: Item) -> Stand? {
        guard !isBlack, serviceAt?.item == item.id else { return nil }
        return offList != nil ? .left : isCleared ? .cleared : .live
    }

    /// How far it is: 0...1.
    func far(_ item: Item) -> Double {
        guard stand(item) != nil, let at = serviceAt, !item.slides.isEmpty else { return 0 }
        return min(1, Double(at.index + (at.gone == true ? 0 : 1)) / Double(item.slides.count))
    }

    /// How far the item the service is in is: `1/4`, or the part's name when it is shown beside the arrangement.
    func progress(_ item: Item) -> String? {
        guard let at = serviceAt, at.item == item.id, at.gone != true, item.slides.indices.contains(at.index) else { return nil }
        return at.aside ?? "\(at.index + 1)/\(item.slides.count)"
    }

    var now: Words? {
        guard let now = words(live), let on else { return words(live) }
        return Words(place: now.place, label: on.label, first: firstLine(on))
    }
    /// The title at the start of `now.place`, and what is after it: only the title gives way when there is no room.
    var nowPlace: (title: String, rest: String) {
        guard let place = now?.place, let item = item(live) else { return ("", "") }
        let title = item.title.isEmpty ? CMVERSE.Words.untitled : item.title
        return place.hasPrefix(title) ? (title, String(place.dropFirst(title.count))) : (place, "")
    }
    var coming: Words? { words(next) }

    /// The daemon's places are never trusted to be inside what it sent.
    private func words(_ place: Place?) -> Words? {
        guard let place, let item = item(place) else { return nil }
        let title = item.title.isEmpty ? CMVERSE.Words.untitled : item.title
        // LIV-03: the app says that the song is not in the service.
        let said = { (where_: String) in isOffList(item) ? "\(where_) · \(CMVERSE.Words.notInService)" : where_ }
        if place.gone == true { return Words(place: said(title), label: nil, first: "") }
        if let aside = place.aside {
            let slide = item.aside?.filter { $0.label == aside }[safe: place.piece ?? 0]
            return Words(place: said(title), label: aside, first: slide.map(firstLine) ?? "")
        }
        guard let slide = item.slides[safe: place.index] else { return nil }
        let first = firstLine(slide)
        return Words(place: said(CMVERSE.Words.place(title, place.index + 1, item.slides.count)), label: slide.label, first: first)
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

// MARK: OUT-13, the routes editor: each change is the whole new list of routes, for `Command.routes`.
extension EngineState {
    /// OUT-03, OUT-02: not the operator's display, not a mirror, not one that has an output.
    var freeDisplays: [Display] {
        (displays ?? []).filter { d in !d.main && d.mirrors == nil && !(routes ?? []).contains { $0.display == d.display } }
    }

    /// OUT-09: *Lock screens* refuses the routes.
    var routesOff: String? { isLocked ? CMVERSE.Words.locked : nil }
    var layoutsOff: String? { isLocked ? CMVERSE.Words.lockedLayouts : nil }

    /// OUT-08: the other way of an output's test picture; `testOff`: the lock refuses both ways.
    func testSwitch(_ output: String) -> Command { .test(output: output, on: outputs?.first { $0.name == output }?.test != true) }
    var testOff: String? { isLocked ? CMVERSE.Words.lockedTest : nil }
    /// OUT-02: *Identify* is refused while locked and for a mirror, which shows another display's picture.
    func identifyOff(_ d: Display) -> String? { isLocked ? CMVERSE.Words.lockedIdentify : d.mirrors != nil ? CMVERSE.Words.identifyMirror : nil }

    private var newRoute: [Route] { (leading ?? screenNames.first).map { [Route(screen: $0, part: nil, place: nil)] } ?? [] }

    func making(on d: Display) -> Command {
        let names = Set((routes ?? []).map(\.name))
        var name = d.name, n = 2
        while names.contains(name) { name = "\(d.name) \(n)"; n += 1 }
        return .routes((routes ?? []) + [RouteOutput(name: name, display: d.display, width: d.width, height: d.height, routes: newRoute)])
    }

    func addingRoute(to output: String) -> Command? { edit(output) { $0 + newRoute } }

    func renaming(_ output: String, to name: String) -> Command? {
        let name = name.trimmingCharacters(in: .whitespaces)
        guard !name.isEmpty, name != output, !(routes ?? []).contains(where: { $0.name == name }),
              let all = routes, let i = all.firstIndex(where: { $0.name == output }) else { return nil }
        var all2 = all
        let o = all[i]
        all2[i] = RouteOutput(name: name, display: o.display, width: o.width, height: o.height, routes: o.routes)
        return .routes(all2)
    }

    func changing(_ output: String, route index: Int, to route: Route) -> Command? {
        func fine(_ r: Rect?, part: Bool) -> Bool {
            guard let r else { return true }
            guard [r.x, r.y, r.w, r.h].allSatisfy(\.isFinite), r.w > 0, r.h > 0 else { return false }
            return !part || (r.x >= 0 && r.y >= 0 && r.x + r.w <= 1 && r.y + r.h <= 1)
        }
        guard fine(route.part, part: true), fine(route.place, part: false) else { return nil }
        return edit(output) { old in
            guard old.indices.contains(index) else { return nil }
            var all = old
            all[index] = route
            return all
        }
    }

    func removingRoute(_ output: String, at index: Int) -> Command? {
        edit(output) { old in
            guard old.indices.contains(index) else { return nil }
            var all = old
            all.remove(at: index)
            return all
        }
    }

    func removing(_ output: String) -> Command { .routes((routes ?? []).filter { $0.name != output }) }

    private func edit(_ output: String, _ change: ([Route]) -> [Route]?) -> Command? {
        guard let all = routes, let i = all.firstIndex(where: { $0.name == output }), let new = change(all[i].routes) else { return nil }
        var next = all
        next[i] = RouteOutput(name: output, display: all[i].display, width: all[i].width, height: all[i].height, routes: new)
        return .routes(next)
    }
}
