import XCTest
@testable import CMVERSE

/// LAY-08: boxes of every kind added, removed, and put in front or behind; a new slide box of a stage layout gets 4 % (LAY-06).
final class BoxesTests: XCTestCase {
    private func draft(stage: Bool = false, _ boxes: [[String: Any]]) throws -> LayoutDraft {
        LayoutDraft(try layout(["id": "b", "name": "B", "width": 1920, "height": 1080, "stage": stage, "boxes": boxes]))
    }
    private let three: [[String: Any]] = [
        ["x": 0, "y": 0, "w": 100, "h": 100, "content": "slide"], ["x": 200, "y": 0, "w": 100, "h": 100, "content": "title"],
        ["x": 400, "y": 0, "w": 100, "h": 100, "content": ["text": "Welcome"]],
    ]
    private func smallest(_ d: LayoutDraft, _ i: Int) throws -> Double? {
        ((try boxes(d.layout))[safe: i]?["style"] as? [String: Any])?["smallest"] as? Double
    }

    /// Every kind the core draws (LAY-01, LAY-06); the menu names each in a word of its own.
    func test_lay_08_a_box_of_every_kind_is_added_chosen_and_one_step() throws {
        XCTAssertEqual(LayoutDraft.kinds, ["slide", "title", "text", "shape", "next_slide", "next_title", "part", "arrangement", "note"])
        XCTAssertEqual(Set(LayoutDraft.kinds.map(Words.boxKind)).count, LayoutDraft.kinds.count)
        XCTAssertFalse(LayoutDraft.kinds.map(Words.boxKind).contains(""))
        var d = try draft([])
        for (n, kind) in LayoutDraft.kinds.enumerated() {
            XCTAssertTrue(d.add(kind))
            XCTAssertEqual(d.layout.boxes.count, n + 1)
            XCTAssertEqual(d.layout.boxes.last?.content, kind)
            XCTAssertEqual(d.chosen, n, "the new box is chosen")
            let r = try XCTUnwrap(d.rect(n))
            XCTAssertTrue(r.x >= 0 && r.y >= 0 && r.w >= 1 && r.h >= 1 && r.x + r.w <= 1920 && r.y + r.h <= 1080, "\(kind) inside the canvas: \(r)")
            XCTAssertNil(try smallest(d, n), "only a stage layout's slide boxes get a smallest size")
        }
        let sent = try boxes(d.layout)
        XCTAssertEqual(sent[0]["content"] as? String, "slide")
        XCTAssertNotNil((sent[2]["content"] as? [String: Any])?["text"] as? String)
        XCTAssertEqual(((sent[3]["content"] as? [String: Any])?["shape"] as? [Double])?.count, 4, "a colour: red, green, blue, alpha")
        for _ in LayoutDraft.kinds { d.undo() }
        XCTAssertEqual(d.layout.boxes.count, 0, "each box added was one step")
        XCTAssertFalse(d.add("picture"), "a kind the core does not know")
    }

    func test_lay_08_a_new_box_of_a_stage_layout_finds_room_and_its_slide_boxes_get_4_percent() throws {
        var d = try draft(stage: true, [["x": 0, "y": 0, "w": 1920, "h": 540, "content": "slide"]])
        for kind in ["next_slide", "slide", "title"] { XCTAssertTrue(d.add(kind), kind) }
        for (i, a) in d.layout.boxes.enumerated() {
            for (j, b) in d.layout.boxes.enumerated() where j > i { XCTAssertFalse(overlap(a.rect, b.rect), "\(i) and \(j) overlap") }
        }
        XCTAssertEqual(try XCTUnwrap(try smallest(d, 1)), 1080 * 0.04, accuracy: 0.001, "a new next slide box")
        XCTAssertEqual(try XCTUnwrap(try smallest(d, 2)), 1080 * 0.04, accuracy: 0.001, "a new slide box")
        XCTAssertNil(try smallest(d, 3), "a title")
        var full = try draft(stage: true, [["x": 0, "y": 0, "w": 1920, "h": 1080, "content": "slide"]])
        XCTAssertFalse(full.add("note"), "no room left on the stage")
        XCTAssertEqual(full.note, Words.noRoom)
        XCTAssertFalse(full.changed)
    }

    /// FIX-42: on a stage a new box lands inside the safe area, found from its top left, not above it in the margin.
    func test_lay_08_a_new_box_of_a_stage_layout_lands_inside_the_safe_area() throws {
        let stage: [[String: Any]] = [
            ["x": 96, "y": 216, "w": 1728, "h": 432, "content": "slide"], ["x": 96, "y": 648, "w": 1728, "h": 378, "content": "next_slide"],
        ]
        for (safe, edge) in [(0.05, (x: 96.0, y: 54.0)), (0.1, (x: 192.0, y: 108.0))] {
            var d = LayoutDraft(try layout(["id": "s", "name": "S", "width": 1920, "height": 1080, "safe": safe, "stage": true, "boxes": stage]))
            for kind in ["part", "arrangement"] {
                XCTAssertTrue(d.add(kind), "\(kind) at safe \(safe): \(d.note ?? "")")
                let r = try XCTUnwrap(d.rect(d.layout.boxes.count - 1))
                XCTAssertTrue(r.x >= edge.x && r.y >= edge.y && r.x + r.w <= 1920 - edge.x && r.y + r.h <= 1080 - edge.y,
                              "\(kind) inside the safe area of \(safe): \(r)")
            }
            for (i, a) in d.layout.boxes.enumerated() {
                for (j, b) in d.layout.boxes.enumerated() where j > i { XCTAssertFalse(overlap(a.rect, b.rect), "\(i) and \(j) overlap") }
            }
        }
    }

    /// FIX-38: boxes added one after another on a plain layout each get a spot of their own inside the safe area, a free one where
    /// there is one; each can still be clicked, its top left corner under no box added after it.
    func test_lay_08_boxes_added_on_a_plain_layout_each_land_on_a_spot_of_their_own() throws {
        let slide: [String: Any] = ["x": 96, "y": 54, "w": 1728, "h": 972, "content": "slide"]
        for start in [[], [slide]] {
            var d = try draft(start)
            for _ in 0..<6 { XCTAssertTrue(d.add("text")) }
            let added = try (start.count..<d.layout.boxes.count).map { try XCTUnwrap(d.rect($0)) }
            XCTAssertEqual(Set(added.map { "\($0.x),\($0.y)" }).count, added.count, "one spot each: \(added)")
            for (i, r) in added.enumerated() {
                XCTAssertTrue(r.x >= 96 && r.y >= 54 && r.x + r.w <= 1824 && r.y + r.h <= 1026, "inside the safe area: \(r)")
                for later in added[(i + 1)...] {
                    XCTAssertFalse(later.x < r.x + 1 && r.x + 1 < later.x + later.w && later.y < r.y + 1 && r.y + 1 < later.y + later.h,
                                   "\(r) is clickable at its top left, not under \(later)")
                }
            }
        }
        var empty = try draft([])
        XCTAssertTrue(empty.add("title"))
        XCTAssertTrue(empty.add("note"))
        XCTAssertFalse(overlap(try XCTUnwrap(empty.rect(0)), try XCTUnwrap(empty.rect(1))), "a free place where there is one")
    }

    func test_lay_08_the_chosen_box_is_removed_and_undo_brings_it_back() throws {
        var d = try draft(three)
        XCTAssertFalse(d.removeChosen(), "nothing chosen")
        d.chosen = 1
        XCTAssertTrue(d.removeChosen())
        XCTAssertEqual(d.layout.boxes.map(\.content), ["slide", "text"])
        XCTAssertNil(d.chosen)
        d.undo()
        XCTAssertEqual(d.layout.boxes.map(\.content), ["slide", "title", "text"])
    }

    /// The last box is drawn on top (`subprojects/engine/INTERFACE.md`): in front is last, behind is first.
    func test_lay_08_the_chosen_box_is_put_in_front_or_behind() throws {
        var d = try draft(three)
        d.chosen = 0
        XCTAssertTrue(d.toFront())
        XCTAssertEqual(d.layout.boxes.map(\.content), ["title", "text", "slide"])
        XCTAssertEqual(d.chosen, 2, "the box stays chosen")
        XCTAssertFalse(d.toFront(), "in front already: no step")
        XCTAssertTrue(d.toBack())
        XCTAssertEqual(d.layout.boxes.map(\.content), ["slide", "title", "text"])
        XCTAssertEqual(d.chosen, 0)
        XCTAssertFalse(d.toBack())
        d.undo()
        XCTAssertEqual(d.layout.boxes.map(\.content), ["title", "text", "slide"], "each is a step")
        d.chosen = nil
        XCTAssertFalse(d.toFront())
    }
}
