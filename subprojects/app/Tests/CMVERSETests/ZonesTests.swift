import AppKit
import XCTest
@testable import CMVERSE

/// LAY-08 (zones and size), LAY-07: the size of a layout typed, 16 to 16384 a side; zones added, named, dragged and removed,
/// each inside the canvas with a name of its own; a box placed against a zone, or taken out of one, keeps its place on the canvas.
@MainActor final class ZonesTests: XCTestCase {
    private func room() throws -> LayoutDraft { LayoutDraft(try layout(SizeTests.room)) }


    func test_lay_08_zones_are_added_inside_the_canvas_each_with_a_name_of_its_own() throws {
        var d = LayoutDraft(try layout(LayoutsPageTests.full))
        XCTAssertTrue(d.resize(width: 5760, height: 1080))
        for _ in 0..<3 { XCTAssertTrue(d.addZone()) }
        XCTAssertEqual(d.layout.zones.map(\.name), [Words.numbered(Words.newZone, 1), Words.numbered(Words.newZone, 2), Words.numbered(Words.newZone, 3)])
        XCTAssertEqual(d.layout.zones.map { Rect(x: $0.x, y: $0.y, w: $0.w, h: $0.h) },
                       [Rect(x: 0, y: 0, w: 1920, h: 1080), Rect(x: 1920, y: 0, w: 1920, h: 1080), Rect(x: 3840, y: 0, w: 1920, h: 1080)],
                       "a third of the width, the whole height, side by side: a room behind a splitter of three")
        XCTAssertEqual(d.chosenZone, 2, "the new zone is chosen")
        XCTAssertNil(d.chosen, "and no box")
        XCTAssertTrue(d.addZone(), "a fourth lies over the first")
        XCTAssertEqual(Set(d.layout.zones.map(\.name)).count, 4, "every name its own")
        for z in d.layout.zones { XCTAssertTrue(z.x >= 0 && z.y >= 0 && z.x + z.w <= 5760 && z.y + z.h <= 1080, "\(z) inside the canvas") }
        d.undo()
        XCTAssertEqual(d.layout.zones.count, 3, "one undo step")
        XCTAssertNil(d.chosenZone.flatMap { d.layout.zones.indices.contains($0) ? nil : $0 }, "a chosen zone that went is not chosen")
    }

    func test_lay_08_a_zone_is_named_not_empty_and_not_twice() throws {
        var d = try room()
        XCTAssertTrue(d.renameZone(0, "  Far left "))
        XCTAssertEqual(d.layout.zones[0].name, "Far left", "trimmed")
        XCTAssertFalse(d.renameZone(0, "   "))
        XCTAssertEqual(d.note, Words.zoneNameEmpty)
        XCTAssertFalse(d.renameZone(0, "Centre"))
        XCTAssertEqual(d.note, Words.zoneNameTaken("Centre"))
        XCTAssertEqual(d.layout.zones[0].name, "Far left", "a refused name changes nothing")
        XCTAssertFalse(d.renameZone(0, "Far left"), "no change, no step")
        XCTAssertFalse(d.renameZone(7, "Seven"), "no such zone")
        d.undo()
        XCTAssertEqual(d.layout.zones[0].name, "Left", "one undo step")
    }

    func test_lay_08_a_renamed_zone_keeps_its_boxes() throws {
        var d = try room()
        let before = try XCTUnwrap(d.rect(1))
        XCTAssertTrue(d.renameZone(2, "Stage right"))
        XCTAssertEqual(d.layout.boxes[1].zone, "Stage right", "the box follows the name")
        XCTAssertEqual(d.rect(1), before, "and stays where it was on the canvas")
    }

    func test_lay_08_a_zone_is_dragged_inside_the_canvas_and_takes_its_boxes_along() throws {
        var d = try room()
        XCTAssertEqual(d.rect(1), Rect(x: 3936, y: 54, w: 1728, h: 300), "a box against a zone is counted from its corner")
        XCTAssertTrue(d.placeZone(2, at: Rect(x: 3800.4, y: 0, w: 1960, h: 1080)))
        XCTAssertEqual(d.layout.zones[2].x, 3800, "whole units")
        XCTAssertEqual(d.layout.zones[2].w, 1960)
        XCTAssertEqual(d.rect(1), Rect(x: 3896, y: 54, w: 1728, h: 300), "its box goes along")
        XCTAssertEqual(d.rect(0), Rect(x: 96, y: 54, w: 1728, h: 972), "a box on the canvas does not")
        d.undo()
        XCTAssertEqual(d.layout.zones[2].x, 3840, "one undo step")
        for r in [Rect(x: 3841, y: 0, w: 1920, h: 1080), Rect(x: -1, y: 0, w: 1920, h: 1080), Rect(x: 0, y: 0, w: 1920, h: 1081), Rect(x: 0, y: 0, w: 0, h: 1080)] {
            XCTAssertFalse(d.placeZone(2, at: r), "\(r)")
            XCTAssertEqual(d.note, Words.zoneOutside("Right"), "\(r) is refused with a line saying why")
        }
        XCTAssertFalse(d.placeZone(5, at: Rect(x: 0, y: 0, w: 10, h: 10)), "no such zone")
        // A drag is kept inside the canvas: the zone stops at its edge, its size stays.
        XCTAssertEqual(d.inside(Rect(x: 4000, y: -20, w: 1920, h: 1080)), Rect(x: 3840, y: 0, w: 1920, h: 1080))
        XCTAssertEqual(d.inside(Rect(x: -50, y: 10, w: 9000, h: 500)), Rect(x: 0, y: 10, w: 5760, h: 500), "no larger than the canvas")
        // A handle dragged past the canvas's edge stops there; the other edges stay (review of VSA-05o).
        XCTAssertEqual(d.inside(Rect(x: 3840, y: 0, w: 2000, h: 1080), keepsSize: false), Rect(x: 3840, y: 0, w: 1920, h: 1080))
        XCTAssertEqual(d.inside(Rect(x: -30, y: -5, w: 1950, h: 1085), keepsSize: false), Rect(x: 0, y: 0, w: 1920, h: 1080))
    }

    func test_lay_08_the_arrow_keys_move_the_chosen_zone_with_its_boxes() throws {
        var d = try room()
        d.chosenZone = 1
        XCTAssertTrue(d.nudge(-10, 0))
        XCTAssertEqual(d.layout.zones[1].x, 1910)
        d.chosenZone = 2
        XCTAssertFalse(d.nudge(1, 0), "not past the canvas's edge")
        XCTAssertTrue(d.nudge(-1, 0))
        XCTAssertEqual(d.rect(1)?.x, 3935, "its box went along")
    }

    /// One thing is chosen at a time: a box or a zone.
    func test_lay_08_a_box_or_a_zone_is_chosen_not_both() throws {
        var d = try room()
        d.chosen = 0
        d.chosenZone = 1
        XCTAssertNil(d.chosen)
        d.chosen = 1
        XCTAssertNil(d.chosenZone)
    }

    func test_lay_08_a_box_placed_against_a_zone_or_taken_out_keeps_its_place_on_the_canvas() throws {
        var d = try room()
        let slide = try XCTUnwrap(d.rect(0))
        XCTAssertTrue(d.setZone(0, "Centre"))
        XCTAssertEqual(d.layout.boxes[0].zone, "Centre")
        XCTAssertEqual(d.rect(0), slide, "the same place on the canvas")
        XCTAssertEqual(d.layout.boxes[0].rect.x, 96 - 1920, "counted from the zone's corner")
        XCTAssertTrue(d.placeZone(1, at: Rect(x: 1900, y: 0, w: 1920, h: 1080)))
        XCTAssertEqual(d.rect(0)?.x, 76, "so it goes along with the zone")
        d.undo()
        let title = try XCTUnwrap(d.rect(1))
        XCTAssertTrue(d.setZone(1, nil))
        XCTAssertNil(d.layout.boxes[1].zone)
        XCTAssertNil(try boxes(d.layout)[1]["zone"], "taken out: no zone in what is sent")
        XCTAssertEqual(d.rect(1), title, "taken out, the same place on the canvas")
        XCTAssertEqual(d.layout.boxes[1].rect.x, 3936)
        d.undo()
        XCTAssertEqual(d.layout.boxes[1].zone, "Right", "one undo step")
        XCTAssertFalse(d.setZone(1, "Right"), "no change, no step")
        XCTAssertFalse(d.setZone(1, "Nowhere"), "a zone the layout does not have")
        XCTAssertFalse(d.setZone(9, nil), "no such box")
    }

    func test_lay_08_a_removed_zone_leaves_its_boxes_where_they_were() throws {
        var d = try room()
        let title = try XCTUnwrap(d.rect(1))
        d.chosenZone = 2
        XCTAssertTrue(d.removeZone(2))
        XCTAssertEqual(d.layout.zones.map(\.name), ["Left", "Centre"])
        XCTAssertNil(d.chosenZone, "the removed zone is not chosen")
        XCTAssertNil(d.layout.boxes[1].zone)
        XCTAssertEqual(d.rect(1), title, "its box keeps its place on the canvas")
        d.undo()
        XCTAssertEqual(d.layout.zones.count, 3, "one undo step")
        XCTAssertEqual(d.layout.boxes[1].zone, "Right")
        XCTAssertFalse(d.removeZone(5), "no such zone")
    }

    /// LAY-08, the stage: a zone that would take its boxes onto another box is refused, as a typed place is.
    func test_lay_08_on_a_stage_a_zone_that_takes_a_box_onto_another_is_refused() throws {
        var stage = SizeTests.room
        stage["stage"] = true
        stage["boxes"] = [
            ["x": 96, "y": 54, "w": 1728, "h": 300, "content": "slide", "zone": "Centre"] as [String: Any],
            ["x": 3936, "y": 54, "w": 1728, "h": 300, "content": "next_slide"] as [String: Any],
        ]
        var d = LayoutDraft(try layout(stage))
        XCTAssertFalse(d.placeZone(1, at: Rect(x: 3840, y: 0, w: 1920, h: 1080)), "its box would lie on the next slide")
        XCTAssertEqual(d.note, Words.stageOverlap)
        XCTAssertEqual(d.layout.zones[1].x, 1920)
        XCTAssertTrue(d.placeZone(1, at: Rect(x: 1800, y: 0, w: 1920, h: 1080)))
    }

    /// With a zone chosen the fields under the canvas are its name and its place; with a box, its place.
    func test_lay_08_the_chosen_zones_name_and_place_are_typed_under_the_canvas() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["layouts": [SizeTests.room], "output": ["on": true, "ready": true]]))
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(try room()))
        ui.draft?.chosenZone = 2
        let desk = Desk(engine, ui)
        defer { desk.close() }
        let zone = fields(desk)
        XCTAssertEqual(zone[Words.zoneName], "Right", "\(zone)")
        XCTAssertEqual(zone[Words.x], "3840")
        XCTAssertEqual(zone[Words.w], "1920")
        XCTAssertFalse(zone.keys.contains(Words.layoutName), "a zone chosen: its fields, not the layout's")
        ui.draft?.placeZone(2, at: Rect(x: 3800, y: 0, w: 1920, h: 1080))
        desk.wait()
        XCTAssertEqual(fields(desk)[Words.x], "3800", "the field follows at once")
    }

    /// FIX-47: the name tags of zones that share a corner lie under each other, each on a row of its own, so each can be read and grabbed.
    func test_lay_08_the_tags_of_zones_that_share_a_corner_lie_apart() throws {
        let colour: UInt32 = 0x204060
        let corner: [String: Any] = [
            "id": "corner", "name": "Corner", "width": 1920, "height": 1080, "safe": 0.05,
            "zones": [["name": "Whole", "x": 0, "y": 0, "w": 1920, "h": 1080], ["name": "Quarter", "x": 0, "y": 0, "w": 960, "h": 540]],
            "boxes": [["x": 1100, "y": 700, "w": 700, "h": 300, "content": "slide"] as [String: Any]],
        ]
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["layouts": [corner], "output": ["on": true, "ready": true]]))
        engine.receive(#"{"v":1,"type":"layout_picture","layout":"corner","id":"s1","png":"\#(try png(colour))"}"#)
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(LayoutDraft(try layout(corner))))
        let desk = Desk(engine, ui)
        defer { desk.close() }
        let seen = try desk.picture()
        let c = try XCTUnwrap(canvas(seen, colour))
        // The rows right of the shared corner, clear of the dashed edges, where something other than the picture is drawn: the tags.
        let rows = stride(from: c.minY + 2, to: c.minY + 60, by: 1).filter { y in
            stride(from: c.minX + 10, to: c.minX + 80, by: 1).contains { x in !near(seen[x, y], colour) }
        }
        let bands = rows.indices.filter { $0 == 0 || rows[$0] - rows[$0 - 1] > 1 }.count
        XCTAssertGreaterThanOrEqual(bands, 2, "two tags, each on a row of its own: \(rows)")
    }

}
