import Foundation

/// LAY-08: a layout as the builder edits it, before Save. Pure: no engine, no view. Undo lasts as long as the draft does.
struct LayoutDraft: Equatable {
    typealias Layout = EngineState.Layout
    typealias Rect = EngineState.Rect

    /// The engine's layout; nil for a new one that was never saved.
    private(set) var base: Layout?
    private(set) var layout: Layout
    /// What the last Save sent, until the engine answers.
    private var sent: Layout?
    private var undos: [Layout] = []
    /// An index into `layout.boxes`.
    var chosen: Int?
    /// The slide the picture shows; nil is the fullest.
    var slide: EngineState.Place?

    init(_ layout: Layout) { base = layout; self.layout = layout }

    var changed: Bool { layout != base }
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
        undos.append(layout)
        if undos.count > 100 { undos.removeFirst() }
        layout = next
        return true
    }

    /// `rect` in canvas units, whole ones; false and nothing changed for a box that is not there, a value that is no number,
    /// a size under 1, or no change.
    @discardableResult mutating func place(_ box: Int, at rect: Rect) -> Bool {
        let o = offset(box)
        let r = Rect(x: rect.x.rounded() - o.x, y: rect.y.rounded() - o.y, w: rect.w.rounded(), h: rect.h.rounded())
        guard layout.boxes.indices.contains(box), [rect.x, rect.y, rect.w, rect.h].allSatisfy(\.isFinite), r.w >= 1, r.h >= 1 else { return false }
        return apply(layout.editing { object in
            guard var boxes = object["boxes"] as? [[String: Any]], boxes.indices.contains(box) else { return }
            boxes[box]["x"] = r.x; boxes[box]["y"] = r.y; boxes[box]["w"] = r.w; boxes[box]["h"] = r.h
            object["boxes"] = boxes
        })
    }

    /// The chosen box, moved; false when none is chosen.
    @discardableResult mutating func nudge(_ dx: Double, _ dy: Double) -> Bool {
        guard let chosen, let r = rect(chosen) else { return false }
        return place(chosen, at: Rect(x: r.x + dx, y: r.y + dy, w: r.w, h: r.h))
    }

    @discardableResult mutating func rename(_ name: String) -> Bool {
        let name = name.trimmingCharacters(in: .whitespacesAndNewlines)
        return !name.isEmpty && apply(layout.editing { $0["name"] = name })
    }

    mutating func undo() { if let last = undos.popLast() { layout = last } }

    /// Drops what was not saved; a new layout stays as it was made.
    mutating func revert() {
        if let base { layout = base }
        undos = []
    }

    mutating func save() -> Command { sent = layout; return .layout(layout) }

    /// The state's layout of this id: what was saved or another app's save comes in where nothing of the builder's is in the way.
    mutating func follow(_ engine: Layout?) {
        guard let engine, engine != base else { return }
        if layout == base || layout == sent { layout = engine }
        base = engine
    }

    /// LAY-08: a plain layout is one slide box over the safe area; a stage one a slide and the next slide, each at least 4 % of the height.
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
        let boxes = stage ? [box(54, 594, "slide"), box(648, 378, "next_slide")] : [["x": 96.0, "y": 54.0, "w": 1728.0, "h": 972.0, "content": "slide"] as [String: Any]]
        var object: [String: Any] = ["id": id, "name": name, "width": 1920.0, "height": 1080.0, "safe": 0.05, "boxes": boxes]
        if stage { object["stage"] = true }
        var draft = LayoutDraft(Layout.read(object) ?? Layout(blank: id, name: name))
        draft.base = nil
        return draft
    }
}
