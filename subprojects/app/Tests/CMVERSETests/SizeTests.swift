import AppKit
import XCTest
@testable import CMVERSE

/// LAY-08 (the size): a layout's size typed, 16 to 16384 units a side, every zone kept inside the canvas.
@MainActor final class SizeTests: XCTestCase {
    /// A room behind a splitter: three zones of 1920 side by side, a box against the right one.
    static let room: [String: Any] = [
        "id": "room", "name": "Room", "width": 5760, "height": 1080, "safe": 0.05,
        "zones": [
            ["name": "Left", "x": 0, "y": 0, "w": 1920, "h": 1080],
            ["name": "Centre", "x": 1920, "y": 0, "w": 1920, "h": 1080],
            ["name": "Right", "x": 3840, "y": 0, "w": 1920, "h": 1080],
        ],
        "boxes": [
            ["x": 96, "y": 54, "w": 1728, "h": 972, "content": "slide"] as [String: Any],
            ["x": 96, "y": 54, "w": 1728, "h": 300, "content": "title", "zone": "Right"] as [String: Any],
        ],
    ]

    func test_lay_08_the_size_is_typed_16_to_16384_a_side() throws {
        var d = LayoutDraft(try layout(LayoutsPageTests.full))
        XCTAssertTrue(d.resize(width: 5760, height: 1080))
        XCTAssertEqual([d.layout.width, d.layout.height], [5760, 1080])
        XCTAssertEqual(try whole(d.layout)["width"] as? Double, 5760, "it goes into the layout that is sent")
        XCTAssertEqual(d.layout.boxes[0].rect, Rect(x: 96, y: 54, w: 1728, h: 972), "the boxes stay where they are")
        d.undo()
        XCTAssertEqual([d.layout.width, d.layout.height], [1920, 1080], "one undo step")
        XCTAssertTrue(d.resize(width: 16, height: 16384), "both ends")
        XCTAssertTrue(d.resize(width: 1920.4, height: 1079.6))
        XCTAssertEqual([d.layout.width, d.layout.height], [1920, 1080], "whole units")
        for (w, h) in [(15.0, 1080.0), (16385, 1080), (1920, 0), (1920, -1080), (.nan, 1080), (1920, .infinity)] {
            XCTAssertFalse(d.resize(width: w, height: h), "\(w) × \(h)")
            XCTAssertEqual(d.note, Words.sizeRange, "\(w) × \(h) is refused with a line saying why")
        }
        XCTAssertEqual([d.layout.width, d.layout.height], [1920, 1080], "a refused size changes nothing")
        XCTAssertTrue(d.resize(width: 1280, height: 720))
        XCTAssertNil(d.note, "a size that is taken takes the line away")
        XCTAssertFalse(d.resize(width: 1280, height: 720), "no change, no step")
    }

    func test_lay_08_a_size_that_leaves_a_zone_outside_the_canvas_is_refused() throws {
        var d = LayoutDraft(try layout(Self.room))
        XCTAssertFalse(d.resize(width: 3840, height: 1080))
        XCTAssertEqual(d.note, Words.zoneOutside("Right"))
        XCTAssertEqual(d.layout.width, 5760)
        XCTAssertFalse(d.resize(width: 5760, height: 1000))
        XCTAssertTrue(d.resize(width: 7680, height: 2160), "larger keeps every zone inside")
        XCTAssertEqual(d.layout.zones.map(\.x), [0, 1920, 3840], "the zones stay where they are")
    }

    /// With nothing chosen, the fields under the canvas are the layout's: its name and its size; with a box, its place.
    func test_lay_08_the_size_is_typed_under_the_canvas_with_nothing_chosen() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["layouts": [LayoutsPageTests.full], "output": ["on": true, "ready": true]]))
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(LayoutDraft(try layout(LayoutsPageTests.full))))
        let desk = Desk(engine, ui)
        defer { desk.close() }
        let none = fields(desk)
        for label in [Words.layoutName, Words.width, Words.height] { XCTAssertTrue(none.keys.contains(label), "\(label) in \(none)") }
        XCTAssertEqual(none[Words.width], "1920")
        XCTAssertEqual(none[Words.height], "1080")
        ui.draft?.resize(width: 5760, height: 1080)
        desk.wait { fields(desk)[Words.width] == "5760" }
        XCTAssertEqual(fields(desk)[Words.width], "5760", "the field follows at once")
        ui.draft?.chosen = 0
        desk.wait { fields(desk).keys.contains(Words.x) }
        let box = fields(desk)
        for label in [Words.x, Words.y, Words.w, Words.h] { XCTAssertTrue(box.keys.contains(label), "\(label) in \(box)") }
        XCTAssertFalse(box.keys.contains(Words.width), "a box chosen: its place, not the layout's size")
        XCTAssertFalse(box.keys.contains(Words.layoutName), "nor its name: the row holds what is chosen")
    }
}

/// Each editable field of the window by its placeholder, with what it shows.
@MainActor func fields(_ desk: Desk) -> [String: String] {
    var all: [String: String] = [:], views: [NSView] = [desk.window.contentView].compactMap { $0 }
    while let v = views.popLast() {
        if let f = v as? NSTextField, f.isEditable { all[f.placeholderString ?? ""] = f.stringValue }
        views += v.subviews
    }
    return all
}
