import AppKit
import Foundation

/// LAY-08: a layout as the builder edits it, before Save. Pure: no engine, no view. Undo lasts as long as the draft does.
struct LayoutDraft: Equatable {
    typealias Layout = EngineState.Layout
    typealias Rect = EngineState.Rect

    /// The engine's layout; nil for a new one that was never saved.
    private(set) var base: Layout?
    private(set) var layout: Layout
    /// The layout as it was given, for Revert of a new one.
    private let origin: Layout
    /// What the last Save sent, until the engine answers.
    private var sent: Layout?
    private var undos: [Layout] = []
    /// The colour well being picked: the picks in it since the last other change are one undo step.
    private var picked: Pick?
    private struct Pick: Equatable { var box: Int; var which: Which; var well: Int }
    /// An index into `layout.boxes`.
    var chosen: Int? { didSet { if chosen != nil { chosenZone = nil } } }
    /// An index into `layout.zones`; a box or a zone is chosen, not both.
    var chosenZone: Int? { didSet { if chosenZone != nil { chosen = nil } } }
    /// The slide the picture shows; nil is the fullest.
    var slide: EngineState.Place?
    /// A line for the builder: why the last typed place was refused.
    var note: String?

    init(_ layout: Layout) { base = layout; origin = layout; self.layout = layout }

    var changed: Bool { layout != base }
    /// Different from how it was given: unlike `changed`, a new layout nobody touched is not edited.
    var edited: Bool { layout != (base ?? origin) }
    var canUndo: Bool { !undos.isEmpty }
    var drawing: Command { .drawLayout(layout, item: slide?.item, index: slide?.index ?? 0) }

    /// The place of a box on the canvas: stored against its zone, when it has one the layout has.
    private func offset(_ box: Int) -> (x: Double, y: Double) {
        guard let name = layout.boxes[safe: box]?.zone, let zone = layout.zones.first(where: { $0.name == name }) else { return (0, 0) }
        return (zone.x, zone.y)
    }

    func rect(_ box: Int) -> Rect? {
        guard let b = layout.boxes[safe: box] else { return nil }
        let o = offset(box)
        return Rect(x: b.rect.x + o.x, y: b.rect.y + o.y, w: b.rect.w, h: b.rect.h)
    }

    private mutating func apply(_ next: Layout?) -> Bool {
        guard let next, next != layout else { return false }
        picked = nil
        undos.append(layout)
        if undos.count > 100 { undos.removeFirst() }
        layout = next
        return true
    }

    /// `rect` in canvas units, whole ones: the edges are rounded, not the size, so an edge that did not move stays (FIX-28).
    /// False and nothing changed for a box that is not there, a value that is no number, a size under 1, or no change.
    @discardableResult mutating func place(_ box: Int, at rect: Rect) -> Bool {
        let o = offset(box)
        let (left, top) = (rect.x.rounded(), rect.y.rounded())
        let r = Rect(x: left - o.x, y: top - o.y, w: (rect.x + rect.w).rounded() - left, h: (rect.y + rect.h).rounded() - top)
        guard layout.boxes.indices.contains(box), [rect.x, rect.y, rect.w, rect.h].allSatisfy(\.isFinite), r.w >= 1, r.h >= 1 else { return false }
        if layout.stage, others(box).contains(where: { Self.overlap($0, Rect(x: r.x + o.x, y: r.y + o.y, w: r.w, h: r.h)) }) {
            note = Words.stageOverlap
            return false
        }
        let done = apply(layout.editing { object in
            guard var boxes = object["boxes"] as? [[String: Any]], boxes.indices.contains(box) else { return }
            boxes[box]["x"] = r.x; boxes[box]["y"] = r.y; boxes[box]["w"] = r.w; boxes[box]["h"] = r.h
            object["boxes"] = boxes
        })
        if done { note = nil }
        return done
    }

    /// LAY-08: the size in whole units, 16 to 16384 a side, every zone kept inside. False and nothing changed when refused (with a note) or when nothing changes.
    @discardableResult mutating func resize(width: Double, height: Double) -> Bool {
        guard width.isFinite, height.isFinite else { note = Words.sizeRange; return false }
        let (w, h) = (width.rounded(), height.rounded())
        guard (16...16384).contains(w), (16...16384).contains(h) else { note = Words.sizeRange; return false }
        if let z = layout.zones.first(where: { $0.x + $0.w > w || $0.y + $0.h > h }) { note = Words.zoneOutside(z.name); return false }
        let done = apply(layout.editing { $0["width"] = w; $0["height"] = h })
        if done { note = nil }
        return done
    }

    // MARK: Snapping and the stage (LAY-08)

    struct Edges: OptionSet {
        let rawValue: Int
        static let left = Edges(rawValue: 1), right = Edges(rawValue: 2), top = Edges(rawValue: 4), bottom = Edges(rawValue: 8)
        static let all: Edges = [.left, .right, .top, .bottom]
    }
    /// A line across the whole canvas.
    enum Guide: Equatable { case vertical(Double), horizontal(Double) }
    struct Snap: Equatable { let rect: Rect; let lines: [Guide] }

    /// 6 points on the screen, in canvas units.
    static func snapDistance(scale: Double) -> Double { 6 / max(scale, 0.000_001) }

    private static func overlap(_ a: Rect, _ b: Rect) -> Bool { a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h }

    /// The other boxes, on the canvas.
    private func others(_ box: Int) -> [Rect] { layout.boxes.indices.filter { $0 != box }.compactMap { rect($0) } }

    /// One axis: the feature (low edge, middle when moving, high edge) closest to a target within reach goes onto it.
    private static func snapAxis(_ lo: Double, _ size: Double, edges: (low: Bool, high: Bool), moving: Bool, targets: [Double], within: Double) -> (lo: Double, size: Double, line: Double?) {
        var best: (d: Double, t: Double, f: Double, kind: Int)?
        let features = [(0, lo, edges.low), (1, lo + size / 2, moving), (2, lo + size, edges.high)]
        for (kind, f, on) in features where on {
            for t in targets where abs(t - f) <= within && abs(t - f) < (best?.d ?? .infinity) { best = (abs(t - f), t, f, kind) }
        }
        guard let best else { return (lo, size, nil) }
        if moving { return (lo + best.t - best.f, size, best.t) }
        let (l, s) = best.kind == 0 ? (best.t, lo + size - best.t) : (lo, best.t - lo)
        return s >= 1 ? (l, s, best.t) : (lo, size, nil)
    }

    /// The safe-area fraction of the layout.
    private var safe: Double { ((layout.whole.any as? [String: Any])?["safe"] as? Double) ?? 0.05 }

    func snapped(_ box: Int, to r: Rect, edges: Edges, within: Double) -> Snap {
        let all = others(box) + layout.zones.map { Rect(x: $0.x, y: $0.y, w: $0.w, h: $0.h) }
        let xs = all.flatMap { [$0.x, $0.x + $0.w / 2, $0.x + $0.w] } + [layout.width / 2, layout.width * safe, layout.width * (1 - safe)]
        let ys = all.flatMap { [$0.y, $0.y + $0.h / 2, $0.y + $0.h] } + [layout.height / 2, layout.height * safe, layout.height * (1 - safe)]
        let moving = edges == .all
        let x = Self.snapAxis(r.x, r.w, edges: (edges.contains(.left), edges.contains(.right)), moving: moving, targets: xs, within: within)
        let y = Self.snapAxis(r.y, r.h, edges: (edges.contains(.top), edges.contains(.bottom)), moving: moving, targets: ys, within: within)
        return Snap(rect: Rect(x: x.lo, y: y.lo, w: x.size, h: y.size), lines: [x.line.map(Guide.vertical), y.line.map(Guide.horizontal)].compactMap { $0 })
    }

    /// One axis of `stopped`: `lo`/`size` is wanted, `from` the old range; `before` and `after` are the other boxes' ranges on this axis that lie in the way.
    private static func clamp(_ lo: Double, _ size: Double, from old: (lo: Double, size: Double), others: [(lo: Double, size: Double)], keepsSize: Bool) -> (lo: Double, size: Double) {
        var low = -Double.infinity, high = Double.infinity
        for o in others {
            if o.lo + o.size <= old.lo { low = max(low, o.lo + o.size) } else if o.lo >= old.lo + old.size { high = min(high, o.lo) }
        }
        if keepsSize { return (min(max(lo, low), high - size), size) }
        let l = max(lo, low), h = min(lo + size, high)
        return (l, max(1, h - l))
    }

    private static func transposed(_ r: Rect) -> Rect { Rect(x: r.y, y: r.x, w: r.h, h: r.w) }

    /// Across, then down with the new x-range.
    private static func acrossThenDown(_ old: Rect, _ wanted: Rect, _ rest: [Rect], _ keepsSize: Bool) -> Rect {
        let x = clamp(wanted.x, wanted.w, from: (old.x, old.w), others: rest.filter { $0.y < old.y + old.h && old.y < $0.y + $0.h }.map { ($0.x, $0.w) }, keepsSize: keepsSize)
        let y = clamp(wanted.y, wanted.h, from: (old.y, old.h), others: rest.filter { $0.x < x.lo + x.size && x.lo < $0.x + $0.w }.map { ($0.y, $0.h) }, keepsSize: keepsSize)
        return Rect(x: x.lo, y: y.lo, w: x.size, h: y.size)
    }

    /// LAY-08: in a stage layout a box stops against the others instead of overlapping them; across first or down first, whichever ends nearer to `wanted`.
    func stopped(_ box: Int, at wanted: Rect, keepsSize: Bool) -> Rect {
        guard layout.stage, let old = rect(box) else { return wanted }
        let rest = others(box)
        let a = Self.acrossThenDown(old, wanted, rest, keepsSize)
        let b = Self.transposed(Self.acrossThenDown(Self.transposed(old), Self.transposed(wanted), rest.map(Self.transposed), keepsSize))
        func dist(_ r: Rect) -> Double { pow(r.x - wanted.x, 2) + pow(r.y - wanted.y, 2) + pow(r.w - wanted.w, 2) + pow(r.h - wanted.h, 2) }
        return dist(b) < dist(a) ? b : a
    }

    /// The chosen box or zone, moved; false when none is chosen.
    @discardableResult mutating func nudge(_ dx: Double, _ dy: Double) -> Bool {
        if let z = chosenZone, let zone = layout.zones[safe: z] {
            return placeZone(z, at: Rect(x: zone.x + dx, y: zone.y + dy, w: zone.w, h: zone.h))
        }
        guard let chosen, let r = rect(chosen) else { return false }
        return place(chosen, at: Rect(x: r.x + dx, y: r.y + dy, w: r.w, h: r.h))
    }

    @discardableResult mutating func rename(_ name: String) -> Bool {
        let name = name.trimmingCharacters(in: .whitespacesAndNewlines)
        return !name.isEmpty && apply(layout.editing { $0["name"] = name })
    }

    mutating func undo() { note = nil; picked = nil; if let last = undos.popLast() { layout = last; keepChosen() } }

    /// Drops what was not saved: back to the engine's layout, or for a new one to how it was made.
    mutating func revert() {
        layout = base ?? origin
        undos = []
        picked = nil
        note = nil
        keepChosen()
    }

    private mutating func keepChosen() {
        if let c = chosen, !layout.boxes.indices.contains(c) { chosen = nil }
        if let c = chosenZone, !layout.zones.indices.contains(c) { chosenZone = nil }
    }

    // MARK: Zones (LAY-07, LAY-08)

    /// The zones of the layout, edited as the core's JSON holds them; the boxes may be edited with them.
    private mutating func editZones(_ edit: @escaping (inout [[String: Any]], inout [[String: Any]]) -> Void) -> Bool {
        let done = apply(layout.editing { object in
            var zones = object["zones"] as? [[String: Any]] ?? []
            var boxes = object["boxes"] as? [[String: Any]] ?? []
            edit(&zones, &boxes)
            object["zones"] = zones
            object["boxes"] = boxes
        })
        if done { note = nil }
        return done
    }

    /// A third of the width, the whole height, at the first of 0, w, 2w where no zone starts; chosen.
    @discardableResult mutating func addZone() -> Bool {
        let w = (layout.width / 3).rounded(.down)
        let x = [0, w, 2 * w].first { x in !layout.zones.contains { $0.x == x } } ?? 0
        var n = 1
        while layout.zones.contains(where: { $0.name == Words.numbered(Words.newZone, n) }) { n += 1 }
        let zone: [String: Any] = ["name": Words.numbered(Words.newZone, n), "x": x, "y": 0.0, "w": w, "h": layout.height]
        guard editZones({ zones, _ in zones.append(zone) }) else { return false }
        chosenZone = layout.zones.count - 1
        return true
    }

    /// A rect kept inside the canvas: no larger than it, then moved in.
    /// With `keepsSize` false (sizing) the rect is clipped to the canvas instead, each edge on its own.
    func inside(_ r: Rect, keepsSize: Bool = true) -> Rect {
        if !keepsSize {
            let (l, t) = (min(max(r.x, 0), layout.width - 1), min(max(r.y, 0), layout.height - 1))
            let (right, bottom) = (min(max(r.x + r.w, l + 1), layout.width), min(max(r.y + r.h, t + 1), layout.height))
            return Rect(x: l, y: t, w: right - l, h: bottom - t)
        }
        let (w, h) = (min(r.w, layout.width), min(r.h, layout.height))
        return Rect(x: min(max(r.x, 0), layout.width - w), y: min(max(r.y, 0), layout.height - h), w: w, h: h)
    }

    /// The zone in whole units, inside the canvas; its boxes go along. False and nothing changed (with a note) when it lies outside or a stage box would overlap.
    @discardableResult mutating func placeZone(_ index: Int, at wanted: Rect) -> Bool {
        guard let zone = layout.zones[safe: index], [wanted.x, wanted.y, wanted.w, wanted.h].allSatisfy(\.isFinite) else { return false }
        let (left, top) = (wanted.x.rounded(), wanted.y.rounded())
        let r = Rect(x: left, y: top, w: (wanted.x + wanted.w).rounded() - left, h: (wanted.y + wanted.h).rounded() - top)
        guard r.x >= 0, r.y >= 0, r.w >= 1, r.h >= 1, r.x + r.w <= layout.width, r.y + r.h <= layout.height else {
            note = Words.zoneOutside(zone.name)
            return false
        }
        if layout.stage {
            let all = layout.boxes.indices.compactMap { i -> Rect? in
                guard var c = rect(i) else { return nil }
                if layout.boxes[i].zone == zone.name { c = Rect(x: c.x - zone.x + r.x, y: c.y - zone.y + r.y, w: c.w, h: c.h) }
                return c
            }
            let clash = all.indices.contains { i in all.indices.contains { $0 > i && Self.overlap(all[i], all[$0]) } }
            if clash { note = Words.stageOverlap; return false }
        }
        return editZones { zones, _ in
            guard zones.indices.contains(index) else { return }
            zones[index]["x"] = r.x; zones[index]["y"] = r.y; zones[index]["w"] = r.w; zones[index]["h"] = r.h
        }
    }

    /// Trimmed, not empty, not another zone's name; its boxes follow the name.
    @discardableResult mutating func renameZone(_ index: Int, _ name: String) -> Bool {
        guard let zone = layout.zones[safe: index] else { return false }
        let name = name.trimmingCharacters(in: .whitespacesAndNewlines)
        if name.isEmpty { note = Words.zoneNameEmpty; return false }
        if layout.zones.enumerated().contains(where: { $0.offset != index && $0.element.name == name }) { note = Words.zoneNameTaken(name); return false }
        let old = zone.name
        return editZones { zones, boxes in
            guard zones.indices.contains(index) else { return }
            zones[index]["name"] = name
            for i in boxes.indices where boxes[i]["zone"] as? String == old { boxes[i]["zone"] = name }
        }
    }

    /// Its boxes keep their place on the canvas.
    @discardableResult mutating func removeZone(_ index: Int) -> Bool {
        guard let zone = layout.zones[safe: index] else { return false }
        guard editZones({ zones, boxes in
            for i in boxes.indices where boxes[i]["zone"] as? String == zone.name {
                boxes[i]["x"] = (boxes[i]["x"] as? Double ?? 0) + zone.x
                boxes[i]["y"] = (boxes[i]["y"] as? Double ?? 0) + zone.y
                boxes[i]["zone"] = nil
            }
            zones.remove(at: index)
        }) else { return false }
        if let c = chosenZone { chosenZone = c == index ? nil : c > index ? c - 1 : c }
        return true
    }

    /// A box against a zone of the layout, or nil for the canvas; its place on the canvas stays.
    @discardableResult mutating func setZone(_ box: Int, _ name: String?) -> Bool {
        guard let b = layout.boxes[safe: box], let r = rect(box), b.zone != name else { return false }
        var origin = (x: 0.0, y: 0.0)
        if let name {
            guard let z = layout.zones.first(where: { $0.name == name }) else { return false }
            origin = (z.x, z.y)
        }
        return editZones { _, boxes in
            guard boxes.indices.contains(box) else { return }
            boxes[box]["x"] = r.x - origin.x; boxes[box]["y"] = r.y - origin.y
            if let name { boxes[box]["zone"] = name } else { boxes[box]["zone"] = nil }
        }
    }

    // MARK: Boxes (LAY-08)

    /// Every kind the core draws.
    static let kinds = ["slide", "title", "text", "shape", "next_slide", "next_title", "part", "arrangement", "note"]

    /// A new box on top, chosen: half the safe area's width and a fifth of its height, in the middle; where that overlaps a box, in a free place inside the safe area, or half as big. On a stage with no free place nothing is added; on a plain layout the box goes where no box has its top left corner, so each stays clickable.
    @discardableResult mutating func add(_ kind: String) -> Bool {
        guard Self.kinds.contains(kind) else { return false }
        let (cw, ch) = (layout.width, layout.height)
        // The core does not bound `safe`: one that leaves no area of its own counts as none.
        let m = (0...0.4).contains(safe) ? safe : 0
        let (x0, y0) = ((cw * m).rounded(.up), (ch * m).rounded(.up))
        let (x1, y1) = ((cw * (1 - m)).rounded(.down), (ch * (1 - m)).rounded(.down))
        let taken = layout.boxes.indices.compactMap { rect($0) }
        func free(_ r: Rect) -> Bool { !taken.contains { Self.overlap($0, r) } }
        /// The middle, then the safe area scanned from its top left.
        func candidates(_ scale: Double) -> [Rect] {
            let (w, h) = (((x1 - x0) / 2 * scale).rounded(), ((y1 - y0) / 5 * scale).rounded())
            var all = [Rect(x: ((cw - w) / 2).rounded(), y: ((ch - h) / 2).rounded(), w: w, h: h)]
            let (dx, dy) = ((cw / 20).rounded(.up), (ch / 20).rounded(.up))
            var y = y0
            while y + h <= y1 {
                var x = x0
                while x + w <= x1 { all.append(Rect(x: x, y: y, w: w, h: h)); x += dx }
                y += dy
            }
            return all
        }
        var spot = [1.0, 0.5].lazy.compactMap { candidates($0).first(where: free) }.first
        if spot == nil, !layout.stage {
            let all = candidates(1)
            spot = all.first { c in !taken.contains { $0.x == c.x && $0.y == c.y } } ?? all.first
        }
        guard let spot else { note = Words.noRoom; return false }
        var box: [String: Any] = ["x": spot.x, "y": spot.y, "w": spot.w, "h": spot.h]
        switch kind {
        case "text": box["content"] = ["text": Words.newText]
        case "shape": box["content"] = ["shape": [128, 128, 128, 255]]
        default: box["content"] = kind
        }
        if layout.stage, kind == "slide" || kind == "next_slide" { box["style"] = ["smallest": ch * 0.04] }
        guard apply(layout.editing { $0["boxes"] = (($0["boxes"] as? [[String: Any]]) ?? []) + [box] }) else { return false }
        chosen = layout.boxes.count - 1
        note = nil
        return true
    }

    @discardableResult mutating func removeChosen() -> Bool {
        guard let c = chosen, apply(layout.editing { object in
            guard var boxes = object["boxes"] as? [[String: Any]], boxes.indices.contains(c) else { return }
            boxes.remove(at: c)
            object["boxes"] = boxes
        }) else { return false }
        chosen = nil
        return true
    }

    @discardableResult mutating func toFront() -> Bool { move(toEnd: true) }
    @discardableResult mutating func toBack() -> Bool { move(toEnd: false) }

    private mutating func move(toEnd: Bool) -> Bool {
        guard let c = chosen, apply(layout.editing { object in
            guard var boxes = object["boxes"] as? [[String: Any]], boxes.indices.contains(c) else { return }
            let box = boxes.remove(at: c)
            if toEnd { boxes.append(box) } else { boxes.insert(box, at: 0) }
            object["boxes"] = boxes
        }) else { return false }
        chosen = toEnd ? layout.boxes.count - 1 : 0
        return true
    }

    mutating func save() -> Command { sent = layout; return .layout(layout) }

    /// The state's layout of this id: what was saved or another app's save comes in where nothing of the builder's is in the way.
    mutating func follow(_ engine: Layout?) {
        guard let engine, engine != base else { return }
        if layout == base || layout == sent { layout = engine }
        base = engine
    }

    /// LAY-08: a plain layout is one slide box over the safe area; a stage one a slide and the next slide under a free row at the top (for the part and the arrangement), each at least 4 % of the height.
    static func new(stage: Bool, in state: EngineState) -> LayoutDraft {
        var id: String
        repeat { id = "layout-" + UUID().uuidString.replacingOccurrences(of: "-", with: "").prefix(8).lowercased() }
        while state.layouts.contains { $0.id == id }
        let title = stage ? Words.newStageLayout : Words.newLayout
        var name = title, n = 1
        while state.layouts.contains(where: { $0.name == name }) { n += 1; name = Words.numbered(title, n) }
        func box(_ y: Double, _ h: Double, _ content: String) -> [String: Any] {
            ["x": 96.0, "y": y, "w": 1728.0, "h": h, "content": content, "style": ["smallest": 1080 * 0.04]]
        }
        let boxes = stage ? [box(216, 432, "slide"), box(648, 378, "next_slide")] : [["x": 96.0, "y": 54.0, "w": 1728.0, "h": 972.0, "content": "slide"] as [String: Any]]
        var object: [String: Any] = ["id": id, "name": name, "width": 1920.0, "height": 1080.0, "safe": 0.05, "boxes": boxes]
        if stage { object["stage"] = true }
        var draft = LayoutDraft(Layout.read(object) ?? Layout(blank: id, name: name))
        draft.base = nil
        return draft
    }
}

// MARK: Type (LAY-02, LAY-08)

extension LayoutDraft {
    /// The core's `TextStyle`; what a box leaves out is its default. Letter spacing, outline width, shadow and plate margin are parts of the size.
    struct TypeStyle: Equatable {
        struct Outline: Equatable { var width: Double; var color: [Int] }
        struct Shadow: Equatable { var x, y, blur: Double; var color: [Int] }
        struct Plate: Equatable { var perLine: Bool; var margin: Double; var color: [Int] }

        var font = ""
        var weight = 700
        var size = 80.0, smallest = 0.0, lineSpacing = 1.2, letterSpacing = 0.0
        var capitals = false
        var color = [255, 255, 255, 255]
        var align = "center", vertical = "middle"
        var outline: Outline?, shadow: Shadow?, plate: Plate?

        /// What the core can use.
        var valid: Bool {
            func rgba(_ c: [Int]) -> Bool { c.count == 4 && c.allSatisfy { (0...255).contains($0) } }
            var all: [Double] = [size, smallest, lineSpacing, letterSpacing]
            if let o = outline { guard o.width >= 0, rgba(o.color) else { return false }; all.append(o.width) }
            if let s = shadow { guard s.blur >= 0, rgba(s.color) else { return false }; all += [s.x, s.y, s.blur] }
            if let p = plate { guard p.margin >= 0, rgba(p.color) else { return false }; all.append(p.margin) }
            guard (1...1000).contains(weight), all.allSatisfy({ $0.isFinite }), size > 0, smallest >= 0, lineSpacing > 0 else { return false }
            return rgba(color) && ["left", "center", "right"].contains(align) && ["top", "middle", "bottom"].contains(vertical)
        }
    }

    static func hasType(_ kind: String) -> Bool { kinds.contains(kind) && kind != "shape" }

    private static func number(_ v: Any?) -> Double? { (v as? NSNumber).map(\.doubleValue) }
    private static func rgba(_ v: Any?) -> [Int]? { (v as? [Any])?.compactMap { number($0).map { Int($0) } } }

    /// A style as the core's JSON holds it; a key that is missing is the default.
    private static func read(style d: [String: Any]) -> TypeStyle {
        var s = TypeStyle()
        s.font = d["font"] as? String ?? s.font
        s.weight = number(d["weight"]).map { Int($0) } ?? s.weight
        s.size = number(d["size"]) ?? s.size
        s.smallest = number(d["smallest"]) ?? s.smallest
        s.lineSpacing = number(d["line_spacing"]) ?? s.lineSpacing
        s.letterSpacing = number(d["letter_spacing"]) ?? s.letterSpacing
        s.capitals = d["capitals"] as? Bool ?? s.capitals
        s.color = rgba(d["color"]) ?? s.color
        s.align = d["align"] as? String ?? s.align
        s.vertical = d["vertical"] as? String ?? s.vertical
        if let o = d["outline"] as? [String: Any] { s.outline = .init(width: number(o["width"]) ?? 0, color: rgba(o["color"]) ?? [0, 0, 0, 255]) }
        if let o = d["shadow"] as? [String: Any] { s.shadow = .init(x: number(o["x"]) ?? 0, y: number(o["y"]) ?? 0, blur: number(o["blur"]) ?? 0, color: rgba(o["color"]) ?? [0, 0, 0, 255]) }
        if let o = d["plate"] as? [String: Any] { s.plate = .init(perLine: o["per_line"] as? Bool ?? false, margin: number(o["margin"]) ?? 0, color: rgba(o["color"]) ?? [0, 0, 0, 255]) }
        return s
    }

    /// `s` into a style dictionary: the keys the app does not model stay; no outline, shadow or plate leaves its key out.
    private static func write(_ s: TypeStyle, into d: inout [String: Any]) {
        d["font"] = s.font; d["weight"] = s.weight; d["size"] = s.size; d["smallest"] = s.smallest
        d["line_spacing"] = s.lineSpacing; d["letter_spacing"] = s.letterSpacing; d["capitals"] = s.capitals
        d["color"] = s.color; d["align"] = s.align; d["vertical"] = s.vertical
        d["outline"] = s.outline.map { ["width": $0.width, "color": $0.color] as [String: Any] }
        d["shadow"] = s.shadow.map { ["x": $0.x, "y": $0.y, "blur": $0.blur, "color": $0.color] as [String: Any] }
        d["plate"] = s.plate.map { ["per_line": $0.perLine, "margin": $0.margin, "color": $0.color] as [String: Any] }
    }

    /// What a type edits: the text's, the second language's (the live place of an arrangement), the chords'.
    enum Which { case first, second, chords
        var key: String { self == .first ? "style" : self == .second ? "second" : "chords" }
    }

    static func hasLanguages(_ kind: String) -> Bool { kind == "slide" || kind == "next_slide" }
    static func hasSecond(_ kind: String) -> Bool { hasLanguages(kind) || kind == "arrangement" }
    static func hasChords(_ kind: String) -> Bool { hasLanguages(kind) }
    private static func has(_ kind: String, _ which: Which) -> Bool {
        switch which { case .first: return hasType(kind); case .second: return hasSecond(kind); case .chords: return hasChords(kind) }
    }

    /// The boxes as the core's JSON holds them.
    private var rawBoxes: [[String: Any]] { (layout.whole.any as? [String: Any])?["boxes"] as? [[String: Any]] ?? [] }

    /// The type of a box that has one: its `style`, or its `second` or `chords` when it has those; read from the whole layout.
    func type(_ box: Int, _ which: Which = .first) -> TypeStyle? {
        guard let b = layout.boxes[safe: box], Self.has(b.content, which), let raw = rawBoxes[safe: box] else { return nil }
        if which == .first { return Self.read(style: raw["style"] as? [String: Any] ?? [:]) }
        return (raw[which.key] as? [String: Any]).map(Self.read(style:))
    }

    /// The chosen box's type, edited: one undo step. False and nothing changed with no box, no such type, a value the core cannot use, or no change.
    /// `picking`: the colour panel sends every move of the mouse; the picks in a row on one box and type are one step.
    /// The chords' size is a part of the text's (`setChordPart`); when the text's size changes the chords keep their part.
    @discardableResult mutating func editType(picking: Bool = false, _ edit: (inout TypeStyle) -> Void) -> Bool { editType(.first, picking: picking, edit) }

    @discardableResult mutating func editType(_ which: Which, picking: Bool = false, _ edit: (inout TypeStyle) -> Void) -> Bool {
        guard let box = chosen, let before = type(box, which) else { return false }
        var s = before
        edit(&s)
        if which == .chords {
            var t = s
            t.font = before.font; t.weight = before.weight; t.color = before.color
            guard t == before else { return false }
        }
        guard s.valid, let next = layout.editing({ object in
            guard var boxes = object["boxes"] as? [[String: Any]], boxes.indices.contains(box) else { return }
            var d = boxes[box][which.key] as? [String: Any] ?? [:]
            if which == .chords { d["font"] = s.font; d["weight"] = s.weight; d["color"] = s.color } else { Self.write(s, into: &d) }
            boxes[box][which.key] = d
            if which == .first, s.size != before.size, var c = boxes[box]["chords"] as? [String: Any], let size = Self.number(c["size"]) {
                c["size"] = size * s.size / before.size
                boxes[box]["chords"] = c
            }
            object["boxes"] = boxes
        }), next != layout else { return false }
        // The well is the colour that changed: text, outline, shadow or plate.
        let wells = [s.color != before.color, s.outline?.color != before.outline?.color, s.shadow?.color != before.shadow?.color, s.plate?.color != before.plate?.color]
        let pick = Pick(box: box, which: which, well: wells.firstIndex(of: true) ?? 0)
        if picking, picked == pick { layout = next } else if !apply(next) { return false }
        picked = picking ? pick : nil
        note = nil
        return true
    }

    /// The box's font when the Mac does not have it.
    func missingFont(_ box: Int, _ which: Which = .first, among families: [String]) -> String? {
        guard let font = type(box, which)?.font, !font.trimmingCharacters(in: .whitespaces).isEmpty, !families.contains(font) else { return nil }
        return font
    }

    /// The chosen box, its raw dictionary edited: one undo step.
    private mutating func change(_ edit: @escaping (inout [String: Any]) -> Void) -> Bool {
        guard let box = chosen else { return false }
        return apply(layout.editing { object in
            guard var boxes = object["boxes"] as? [[String: Any]], boxes.indices.contains(box) else { return }
            edit(&boxes[box])
            object["boxes"] = boxes
        })
    }

    /// LAY-04: first, second, line_by_line or under_each_other; nil for a box without languages.
    func languages(_ box: Int) -> String? {
        guard let b = layout.boxes[safe: box], Self.hasLanguages(b.content) else { return nil }
        return rawBoxes[safe: box]?["languages"] as? String ?? "first"
    }

    @discardableResult mutating func setLanguages(_ value: String) -> Bool {
        guard let box = chosen, languages(box) != nil, ["first", "second", "line_by_line", "under_each_other"].contains(value) else { return false }
        return change { $0["languages"] = value }
    }

    static let chordColour = [255, 214, 0, 255]

    /// A type of its own for the second or the chords, or none. The second starts as a copy of the text's, so the picture stays;
    /// the live place of an arrangement starts yellow, as it is without one. The chords start bold, yellow, 60 % of the text's size.
    @discardableResult mutating func ownType(_ which: Which, _ on: Bool) -> Bool {
        guard let box = chosen, which != .first, let kind = layout.boxes[safe: box]?.content, Self.has(kind, which),
              (type(box, which) != nil) != on else { return false }
        let size = type(box)?.size ?? 80
        return change { b in
            guard on else { b[which.key] = nil; return }
            if which == .chords {
                b["chords"] = ["weight": 700, "size": size * 0.6, "color": Self.chordColour] as [String: Any]
            } else {
                var d = b["style"] as? [String: Any] ?? [:]
                if kind == "arrangement" { d["color"] = Self.chordColour }
                b["second"] = d
            }
        }
    }

    /// The chords' size as a part of the text's.
    func chordPart(_ box: Int) -> Double? {
        guard let c = type(box, .chords), let t = type(box) else { return nil }
        return c.size / t.size
    }

    @discardableResult mutating func setChordPart(_ part: Double) -> Bool {
        guard let box = chosen, part.isFinite, part > 0, let t = type(box), type(box, .chords) != nil else { return false }
        return change { b in
            var c = b["chords"] as? [String: Any] ?? [:]
            c["size"] = part * t.size
            b["chords"] = c
        }
    }

    static func fonts() -> [String] { NSFontManager.shared.availableFontFamilies.sorted() }

    static func rgba(_ color: NSColor) -> [Int] {
        guard let c = color.usingColorSpace(.sRGB) else { return [255, 255, 255, 255] }
        return [c.redComponent, c.greenComponent, c.blueComponent, c.alphaComponent].map { min(255, max(0, Int(($0 * 255).rounded()))) }
    }

    static func color(_ rgba: [Int]) -> NSColor {
        func part(_ i: Int) -> CGFloat { CGFloat(rgba[safe: i] ?? 255) / 255 }
        return NSColor(srgbRed: part(0), green: part(1), blue: part(2), alpha: part(3))
    }
}
