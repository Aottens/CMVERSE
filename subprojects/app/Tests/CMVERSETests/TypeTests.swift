import AppKit
import XCTest
@testable import CMVERSE

/// LAY-02 and LAY-08 (type): the type of the chosen box on the *Layouts* page, edited in the draft as every other change.
@MainActor final class TypeTests: XCTestCase {
    typealias TypeStyle = LayoutDraft.TypeStyle

    /// A slide box with some type and a key the app does not model, a shape, a title with no type at all.
    static let typed: [String: Any] = [
        "id": "typed", "name": "Typed", "width": 1920, "height": 1080, "safe": 0.05,
        "boxes": [
            ["x": 96, "y": 54, "w": 1728, "h": 600, "content": "slide", "style": ["size": 80, "line_spacing": 1.2, "fill_box": true]] as [String: Any],
            ["x": 96, "y": 700, "w": 400, "h": 100, "content": ["shape": [128, 128, 128, 255]]] as [String: Any],
            ["x": 600, "y": 700, "w": 800, "h": 100, "content": "title"] as [String: Any],
        ],
    ]

    private func draft(chosen: Int? = 0) throws -> LayoutDraft {
        var d = LayoutDraft(try layout(Self.typed))
        d.chosen = chosen
        return d
    }

    private func style(_ d: LayoutDraft, _ box: Int = 0, _ key: String = "style") throws -> [String: Any] {
        try XCTUnwrap(boxes(d.layout)[box][key] as? [String: Any], "box \(box) has \(key)")
    }

    func test_lay_02_the_type_of_a_box_is_read_with_the_cores_defaults() throws {
        let d = try draft()
        // What the box leaves out is the core's `TextStyle::default`.
        XCTAssertEqual(d.type(0), TypeStyle(font: "", weight: 700, size: 80, smallest: 0, lineSpacing: 1.2, letterSpacing: 0, capitals: false,
                                            color: [255, 255, 255, 255], align: "center", vertical: "middle", outline: nil, shadow: nil, plate: nil))
        XCTAssertEqual(d.type(2), TypeStyle(), "a box without any type has the defaults")
        XCTAssertNil(d.type(1), "a shape has no type")
        XCTAssertNil(d.type(9), "no such box")
        XCTAssertFalse(LayoutDraft.hasType("shape"))
        for kind in ["slide", "title", "text", "next_slide", "next_title", "part", "arrangement", "note"] { XCTAssertTrue(LayoutDraft.hasType(kind), kind) }
    }

    func test_lay_02_every_value_goes_into_the_boxs_style_each_one_undo_step() throws {
        var d = try draft()
        let edits: [(String, (inout TypeStyle) -> Void, Any)] = [
            ("font", { $0.font = "Helvetica Neue" }, "Helvetica Neue"),
            ("weight", { $0.weight = 400 }, 400),
            ("size", { $0.size = 96 }, 96.0),
            ("smallest", { $0.smallest = 43 }, 43.0),
            ("line_spacing", { $0.lineSpacing = 1.4 }, 1.4),
            ("letter_spacing", { $0.letterSpacing = 0.05 }, 0.05),
            ("capitals", { $0.capitals = true }, true),
            ("color", { $0.color = [255, 214, 0, 255] }, [255, 214, 0, 255]),
            ("align", { $0.align = "left" }, "left"),
            ("vertical", { $0.vertical = "bottom" }, "bottom"),
        ]
        for (key, edit, value) in edits {
            XCTAssertTrue(d.editType(edit), key)
            XCTAssertEqual(try style(d)[key] as? NSObject, value as? NSObject, key)
        }
        XCTAssertEqual(try style(d)["fill_box"] as? Bool, true, "what the app does not model survives")
        XCTAssertEqual(d.layout.boxes.count, 3)
        XCTAssertFalse(d.editType { $0.vertical = "bottom" }, "no change, no step")
        for (key, _, _) in edits.reversed() {
            d.undo()
            XCTAssertNotEqual(try style(d)[key] as? NSObject, edits.first { $0.0 == key }?.2 as? NSObject, "undo of \(key)")
        }
        XCTAssertFalse(d.changed, "each value was one step")
    }

    func test_lay_02_outline_shadow_and_a_plate_per_line_or_per_block() throws {
        var d = try draft()
        XCTAssertTrue(d.editType { $0.outline = .init(width: 0.04, color: [0, 0, 0, 255]) })
        XCTAssertTrue(d.editType { $0.shadow = .init(x: 0.03, y: 0.05, blur: 0.08, color: [0, 0, 0, 200]) })
        XCTAssertTrue(d.editType { $0.plate = .init(perLine: true, margin: 0.2, color: [0, 0, 0, 128]) })
        let s = try style(d)
        XCTAssertEqual(s["outline"] as? NSDictionary, ["width": 0.04, "color": [0, 0, 0, 255]] as NSDictionary)
        XCTAssertEqual(s["shadow"] as? NSDictionary, ["x": 0.03, "y": 0.05, "blur": 0.08, "color": [0, 0, 0, 200]] as NSDictionary)
        XCTAssertEqual(s["plate"] as? NSDictionary, ["per_line": true, "margin": 0.2, "color": [0, 0, 0, 128]] as NSDictionary)
        XCTAssertEqual(d.type(0)?.plate, .init(perLine: true, margin: 0.2, color: [0, 0, 0, 128]), "read back")
        XCTAssertTrue(d.editType { $0.plate?.perLine = false })
        XCTAssertEqual(d.type(0)?.plate?.perLine, false, "one plate behind the block")
        XCTAssertTrue(d.editType { $0.outline = nil })
        XCTAssertNil(try style(d)["outline"], "off is left out, as the core writes none")
        XCTAssertNil(d.type(0)?.outline)
    }

    func test_lay_02_a_value_the_core_cannot_use_is_refused_and_changes_nothing() throws {
        var d = try draft()
        let wrong: [(String, (inout TypeStyle) -> Void)] = [
            ("size 0", { $0.size = 0 }), ("size not a number", { $0.size = .nan }), ("smallest below 0", { $0.smallest = -1 }),
            ("weight 0", { $0.weight = 0 }), ("weight 1001", { $0.weight = 1001 }), ("line spacing 0", { $0.lineSpacing = 0 }),
            ("letter spacing infinite", { $0.letterSpacing = .infinity }), ("colour of three", { $0.color = [1, 2, 3] }),
            ("colour over 255", { $0.color = [256, 0, 0, 255] }), ("align", { $0.align = "middle" }), ("vertical", { $0.vertical = "left" }),
            ("outline below 0", { $0.outline = .init(width: -0.1, color: [0, 0, 0, 255]) }),
            ("blur below 0", { $0.shadow = .init(x: 0, y: 0, blur: -1, color: [0, 0, 0, 255]) }),
            ("margin below 0", { $0.plate = .init(perLine: false, margin: -0.1, color: [0, 0, 0, 255]) }),
        ]
        for (what, edit) in wrong { XCTAssertFalse(d.editType(edit), what) }
        XCTAssertFalse(d.changed)
        d.chosen = 1
        XCTAssertFalse(d.editType { $0.size = 90 }, "a shape has no type")
        d.chosen = nil
        XCTAssertFalse(d.editType { $0.size = 90 }, "no box chosen")
        XCTAssertFalse(d.changed)
    }

    /// The colour panel sends every move of the mouse: one colour picked is one undo step, until another value is edited.
    func test_lay_02_a_colour_picked_in_one_go_is_one_undo_step() throws {
        var d = try draft()
        for g in [10, 20, 30] { XCTAssertTrue(d.editType(picking: true) { $0.color = [255, g, 0, 255] }) }
        XCTAssertEqual(d.type(0)?.color, [255, 30, 0, 255])
        d.undo()
        XCTAssertFalse(d.changed, "three moves, one step")
        XCTAssertTrue(d.editType(picking: true) { $0.color = [1, 2, 3, 255] })
        XCTAssertTrue(d.editType { $0.size = 90 })
        XCTAssertTrue(d.editType(picking: true) { $0.color = [4, 5, 6, 255] })
        d.undo()
        XCTAssertEqual(d.type(0)?.color, [1, 2, 3, 255], "another edit between ends the step")
        XCTAssertEqual(d.type(0)?.size, 90)
    }

    /// LAY-08, undo per step: a pick in another colour well (the outline's after the text's) is a step of its own.
    func test_lay_08_a_pick_in_another_colour_well_is_its_own_undo_step() throws {
        var d = try draft()
        XCTAssertTrue(d.editType { $0.outline = .init(width: 0.04, color: [0, 0, 0, 255]) })
        XCTAssertTrue(d.editType(picking: true) { $0.color = [255, 10, 0, 255] })
        XCTAssertTrue(d.editType(picking: true) { $0.outline?.color = [0, 0, 200, 255] })
        XCTAssertTrue(d.editType(picking: true) { $0.outline?.color = [0, 0, 250, 255] })
        d.undo()
        XCTAssertEqual(d.type(0)?.outline?.color, [0, 0, 0, 255], "the outline's picks undone")
        XCTAssertEqual(d.type(0)?.color, [255, 10, 0, 255], "the text's pick stays")
    }

    /// LAY-02: fonts come from the Mac; one the Mac lacks is named, and the output draws the app's own in its place.
    func test_lay_02_a_font_the_mac_lacks_is_named() throws {
        var d = try draft()
        let families = ["Helvetica Neue", "Georgia"]
        XCTAssertNil(d.missingFont(0, among: families), "the app's own")
        XCTAssertTrue(d.editType { $0.font = "Georgia" })
        XCTAssertNil(d.missingFont(0, among: families))
        XCTAssertTrue(d.editType { $0.font = "Some Church Font" })
        XCTAssertEqual(d.missingFont(0, among: families), "Some Church Font")
        XCTAssertEqual(Words.fontMissing("Some Church Font"), "The screens show Inter: this Mac lacks “Some Church Font”.")
        XCTAssertFalse(LayoutDraft.fonts().isEmpty, "the Mac's font families")
    }

    /// The colour well's colour and the core's RGBA, both ways, in sRGB.
    func test_lay_02_a_colour_is_rgba_in_srgb() throws {
        for rgba in [[255, 214, 0, 255], [0, 0, 0, 128], [18, 52, 86, 0], [255, 255, 255, 255]] {
            XCTAssertEqual(LayoutDraft.rgba(LayoutDraft.color(rgba)), rgba)
        }
        let p3 = try XCTUnwrap(NSColor(displayP3Red: 1, green: 0, blue: 0, alpha: 1))
        XCTAssertEqual(LayoutDraft.rgba(p3).count, 4, "another colour space is turned into sRGB")
        XCTAssertTrue(LayoutDraft.rgba(p3).allSatisfy { (0...255).contains($0) })
    }

    /// The panel under the canvas shows the chosen box's type: its size and spacing are there to type (each field's placeholder is its word).
    func test_lay_08_the_chosen_boxs_type_is_shown_under_the_canvas() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["layouts": [Self.typed], "output": ["on": true, "ready": true]]))
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(try draft(chosen: nil)))
        let desk = Desk(engine, ui)
        defer { desk.close() }
        func labels() -> [String] {
            var all: [String] = [], views: [NSView] = [desk.window.contentView].compactMap { $0 }
            while let v = views.popLast() {
                if let f = v as? NSTextField, f.isEditable { all.append(f.placeholderString ?? "") }
                views += v.subviews
            }
            return all
        }
        XCTAssertFalse(labels().contains(Words.typeSize), "no box chosen, no type")
        ui.draft?.chosen = 0
        desk.wait { labels().contains(Words.typeSize) }
        for label in [Words.typeSize, Words.typeSmallest, Words.lineSpacing, Words.letterSpacing] { XCTAssertTrue(labels().contains(label), "\(label) in \(labels())") }
        ui.draft?.chosen = 1
        desk.wait { !labels().contains(Words.typeSize) }
        XCTAssertFalse(labels().contains(Words.typeSize), "a shape has no type")
    }
}

/// FIX-45: the line of a missing font fits the editor of a 1280 window, the font's name and what is drawn in its place both seen.
final class MissingFontLineTests: XCTestCase {
    func test_lay_02_the_line_of_a_missing_font_fits_the_editor_at_1280() {
        let line = Words.fontMissing("Some Church Font")
        XCTAssertTrue(line.contains("Some Church Font"))
        XCTAssertTrue(line.contains("Inter"))
        let font = NSFont.systemFont(ofSize: Typo.body, weight: .medium)
        let width = (line as NSString).size(withAttributes: [.font: font]).width
        // The editor is 494 points wide at 1280; the line has 10 on each side.
        XCTAssertLessThanOrEqual(width, 474, "“\(line)” is \(Int(width)) points wide")
    }
}
