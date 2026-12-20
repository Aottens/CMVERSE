import XCTest
@testable import CMVERSE

/// LAY-08: snapping to edges and middles with a line, and a box of a stage layout that stops against another.
final class SnapTests: XCTestCase {
    private typealias G = LayoutDraft.Guide

    /// 1920 × 1080, safe 5 %: the safe area's edges are at x 96 and 1824, y 54 and 1026; the middle at 960, 540.
    private func plain(stage: Bool = false) throws -> LayoutDraft {
        LayoutDraft(try layout([
            "id": "p", "name": "P", "width": 1920, "height": 1080, "safe": 0.05, "stage": stage,
            "zones": [["name": "Left", "x": 0, "y": 0, "w": 640, "h": 1080]],
            "boxes": [["x": 300, "y": 300, "w": 200, "h": 100, "content": "title"] as [String: Any],
                      ["x": 1200, "y": 800, "w": 300, "h": 100, "content": "slide"] as [String: Any]],
        ]))
    }

    private func snap(_ x: Double, _ y: Double, _ w: Double, _ h: Double, _ edges: LayoutDraft.Edges = .all) throws -> LayoutDraft.Snap {
        try plain().snapped(1, to: Rect(x: x, y: y, w: w, h: h), edges: edges, within: 6)
    }

    func test_lay_08_an_edge_or_the_middle_snaps_to_other_boxes_zones_the_middle_and_the_safe_area() throws {
        // The left edge to another box's right edge.
        var s = try snap(503, 700, 300, 100)
        XCTAssertEqual(s.rect, Rect(x: 500, y: 700, w: 300, h: 100))
        XCTAssertEqual(s.lines, [G.vertical(500)])
        // The middle to the canvas's middle.
        s = try snap(812, 700, 300, 100)
        XCTAssertEqual(s.rect.x, 810)
        XCTAssertEqual(s.lines, [G.vertical(960)])
        // The right edge to the safe area.
        s = try snap(1520, 700, 300, 100)
        XCTAssertEqual(s.rect.x, 1524)
        XCTAssertEqual(s.lines, [G.vertical(1824)])
        // The middle to a zone's middle.
        s = try snap(172, 700, 300, 100)
        XCTAssertEqual(s.rect.x, 170)
        XCTAssertEqual(s.lines, [G.vertical(320)])
        // Both ways at once: the bottom to the safe area.
        s = try snap(503, 925, 300, 100)
        XCTAssertEqual(s.rect, Rect(x: 500, y: 926, w: 300, h: 100))
        XCTAssertEqual(Set(s.lines.map { "\($0)" }), Set([G.vertical(500), G.horizontal(1026)].map { "\($0)" }))
    }

    func test_lay_08_snapping_is_within_6_points_and_the_closest_wins() throws {
        var s = try snap(507, 700, 300, 100)
        XCTAssertEqual(s.rect, Rect(x: 507, y: 700, w: 300, h: 100), "7 away does not snap")
        XCTAssertEqual(s.lines, [])
        s = try snap(321, 700, 76, 100)
        XCTAssertEqual(s.rect.x, 320, "the left edge is 1 from the zone's middle, the right edge 3 from the box's edge")
        XCTAssertEqual(s.lines, [G.vertical(320)])
        s = try snap(1203, 700, 300, 100)
        XCTAssertEqual(s.rect.x, 1203, "not to where the box itself was")
        // 6 points on the screen: at a quarter of the size that is 24 canvas units.
        XCTAssertEqual(LayoutDraft.snapDistance(scale: 0.25), 24)
        XCTAssertEqual(LayoutDraft.snapDistance(scale: 1), 6)
    }

    func test_lay_08_a_handle_snaps_only_the_edges_it_moves() throws {
        var s = try snap(1500, 800, 321, 100, .right)
        XCTAssertEqual(s.rect, Rect(x: 1500, y: 800, w: 324, h: 100))
        XCTAssertEqual(s.lines, [G.vertical(1824)])
        s = try snap(503, 800, 997, 100, .left)
        XCTAssertEqual(s.rect, Rect(x: 500, y: 800, w: 1000, h: 100), "the right edge stays")
        s = try snap(900, 800, 124, 100, .right)
        XCTAssertEqual(s.rect, Rect(x: 900, y: 800, w: 124, h: 100), "a handle does not snap the middle")
        s = try snap(1200, 801, 300, 223, [.bottom])
        XCTAssertEqual(s.rect, Rect(x: 1200, y: 801, w: 300, h: 225))
        XCTAssertEqual(s.lines, [G.horizontal(1026)])
    }

    // MARK: The stage

    /// A (0, 0, 500, 500), B (600, 0, 300, 300), C (0, 700, 400, 300).
    private func stage(_ on: Bool = true) throws -> LayoutDraft {
        LayoutDraft(try layout([
            "id": "s", "name": "S", "width": 1920, "height": 1080, "stage": on,
            "zones": [["name": "Right", "x": 1000, "y": 0, "w": 920, "h": 1080]],
            "boxes": [["x": 0, "y": 0, "w": 500, "h": 500, "content": "slide"] as [String: Any],
                      ["x": 600, "y": 0, "w": 300, "h": 300, "content": "next_slide"] as [String: Any],
                      ["x": 0, "y": 700, "w": 400, "h": 300, "content": "note"] as [String: Any],
                      ["x": 0, "y": 600, "w": 200, "h": 200, "content": "part", "zone": "Right"] as [String: Any]],
        ]))
    }

    func test_lay_08_a_dragged_box_of_a_stage_layout_stops_against_another() throws {
        let d = try stage()
        XCTAssertEqual(d.stopped(1, at: Rect(x: 400, y: 0, w: 300, h: 300), keepsSize: true), Rect(x: 500, y: 0, w: 300, h: 300),
                       "it stops at the other's edge: sharing an edge is no overlap")
        XCTAssertEqual(d.stopped(1, at: Rect(x: 450, y: 450, w: 300, h: 300), keepsSize: true), Rect(x: 500, y: 450, w: 300, h: 300),
                       "it slides along the other")
        XCTAssertEqual(d.stopped(1, at: Rect(x: 300, y: 600, w: 300, h: 300), keepsSize: true), Rect(x: 400, y: 600, w: 300, h: 300),
                       "of the two ways round the others, across first or down first, the one that ends nearest to where it is dragged")
        XCTAssertEqual(d.stopped(1, at: Rect(x: 450, y: 0, w: 450, h: 300), keepsSize: false), Rect(x: 500, y: 0, w: 400, h: 300),
                       "a handle stops too, and the other edge stays")
        // Counted on the canvas, with the zone: the fourth box is at 1000, 600 there.
        XCTAssertEqual(d.stopped(1, at: Rect(x: 800, y: 500, w: 300, h: 300), keepsSize: true), Rect(x: 700, y: 500, w: 300, h: 300))
        XCTAssertEqual(try stage(false).stopped(1, at: Rect(x: 400, y: 0, w: 300, h: 300), keepsSize: true), Rect(x: 400, y: 0, w: 300, h: 300),
                       "only a stage layout")
    }

    func test_lay_08_a_typed_place_that_overlaps_on_the_stage_is_refused() throws {
        var d = try stage()
        XCTAssertFalse(d.place(1, at: Rect(x: 400, y: 0, w: 300, h: 300)))
        XCTAssertEqual(d.note, Words.stageOverlap)
        XCTAssertFalse(d.changed)
        XCTAssertFalse(d.canUndo)
        XCTAssertFalse(d.place(1, at: Rect(x: 900, y: 500, w: 200, h: 200)), "the fourth box is at 1000, 600 on the canvas")
        XCTAssertTrue(d.place(1, at: Rect(x: 500, y: 0, w: 100, h: 300)), "an edge may be shared")
        XCTAssertNil(d.note, "a change that works takes the line away")
        var plain = try stage(false)
        XCTAssertTrue(plain.place(1, at: Rect(x: 400, y: 0, w: 300, h: 300)), "only a stage layout")
    }

    /// FIX-28: the edges are rounded, not the place and the size apart, so the edge a handle does not move stays where it is.
    func test_lay_08_a_half_unit_from_a_handle_does_not_move_the_other_edge() throws {
        var d = LayoutDraft(try layout([
            "id": "h", "name": "H", "width": 1920, "height": 1080, "stage": true,
            "boxes": [["x": 500, "y": 0, "w": 301, "h": 301, "content": "slide"] as [String: Any],
                      ["x": 801, "y": 0, "w": 300, "h": 300, "content": "note"] as [String: Any],
                      ["x": 500, "y": 301, "w": 300, "h": 300, "content": "part"] as [String: Any]],
        ]))
        // The left handle snapped to a middle at 549.5: the right edge stays at 801, against the next box.
        XCTAssertTrue(d.place(0, at: Rect(x: 549.5, y: 0, w: 251.5, h: 301)))
        XCTAssertEqual(d.layout.boxes[0].rect, Rect(x: 550, y: 0, w: 251, h: 301))
        // The top handle the same way: the bottom stays at 301, against the box below.
        XCTAssertTrue(d.place(0, at: Rect(x: 550, y: 100.5, w: 251, h: 200.5)))
        XCTAssertEqual(d.layout.boxes[0].rect, Rect(x: 550, y: 101, w: 251, h: 200))
    }
}
