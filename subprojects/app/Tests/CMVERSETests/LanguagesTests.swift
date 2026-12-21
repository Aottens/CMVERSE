import AppKit
import XCTest
@testable import CMVERSE

/// LAY-04, LAY-06 and LAY-08 (type): the languages of a box, the second's type and the chord type, on the *Layouts* page.
@MainActor final class LanguagesTests: XCTestCase {
    static let yellow = [255, 214, 0, 255]

    /// A slide box, a title, an arrangement and a next slide box.
    static let two: [String: Any] = [
        "id": "two", "name": "Two", "width": 1920, "height": 1080, "safe": 0.05,
        "boxes": [
            ["x": 96, "y": 54, "w": 1728, "h": 500, "content": "slide", "style": ["size": 80, "same_size": true]] as [String: Any],
            ["x": 96, "y": 600, "w": 800, "h": 100, "content": "title"] as [String: Any],
            ["x": 96, "y": 750, "w": 800, "h": 100, "content": "arrangement", "style": ["size": 40]] as [String: Any],
            ["x": 1000, "y": 600, "w": 800, "h": 400, "content": "next_slide"] as [String: Any],
        ],
    ]

    private func draft(chosen: Int = 0) throws -> LayoutDraft {
        var d = LayoutDraft(try layout(Self.two))
        d.chosen = chosen
        return d
    }

    private func box(_ d: LayoutDraft, _ n: Int = 0) throws -> [String: Any] { try XCTUnwrap(boxes(d.layout)[safe: n]) }

    func test_lay_04_a_slide_box_shows_the_first_language_the_second_or_both() throws {
        var d = try draft()
        XCTAssertEqual(d.languages(0), "first", "the core's default")
        for value in ["second", "line_by_line", "under_each_other", "first"] {
            XCTAssertTrue(d.setLanguages(value), value)
            XCTAssertEqual(try box(d)["languages"] as? String, value)
            XCTAssertEqual(d.languages(0), value)
        }
        XCTAssertFalse(d.setLanguages("first"), "no change, no step")
        XCTAssertFalse(d.setLanguages("both"), "not one of the four")
        d.undo()
        XCTAssertEqual(d.languages(0), "under_each_other", "each choice one step")
        XCTAssertEqual(d.languages(3), "first", "the next slide box has languages too")
        XCTAssertNil(d.languages(1), "a title has one language")
        XCTAssertNil(d.languages(2))
        d.chosen = 1
        XCTAssertFalse(d.setLanguages("second"))
        XCTAssertEqual(["slide", "next_slide"], LayoutDraft.kinds.filter(LayoutDraft.hasLanguages))
    }

    /// Without a type of its own the second is drawn in the box's type; one of its own starts as a copy, so the picture stays.
    func test_lay_04_the_second_language_has_a_type_of_its_own_or_the_firsts() throws {
        var d = try draft()
        XCTAssertNil(d.type(0, .second), "none: the first's")
        XCTAssertFalse(d.editType(.second) { $0.size = 60 }, "nothing to edit before it has one")
        XCTAssertTrue(d.ownType(.second, true))
        XCTAssertEqual(try box(d)["second"] as? NSDictionary, try box(d)["style"] as? NSDictionary, "a copy of the first's, every key")
        XCTAssertEqual(d.type(0, .second), d.type(0))
        XCTAssertFalse(d.ownType(.second, true), "it has one already")
        XCTAssertTrue(d.editType(.second) { $0.size = 60; $0.color = [200, 200, 200, 255] })
        XCTAssertEqual(d.type(0, .second)?.size, 60)
        XCTAssertEqual(d.type(0)?.size, 80, "the first keeps its own")
        XCTAssertTrue(d.editType(.second, picking: true) { $0.color = Self.yellow })
        XCTAssertTrue(d.ownType(.second, false))
        XCTAssertNil(try box(d)["second"], "off is left out, as the core writes none")
        d.undo()
        XCTAssertEqual(d.type(0, .second)?.color, Self.yellow, "off was one step")
        XCTAssertEqual(LayoutDraft.kinds.filter(LayoutDraft.hasSecond), ["slide", "next_slide", "arrangement"])
        d.chosen = 1
        XCTAssertFalse(d.ownType(.second, true), "a title has no second")
    }

    /// LAY-06: the live place in the arrangement is drawn in the box's second type, without one in yellow: a type of its own starts so.
    func test_lay_06_the_place_in_the_arrangement_has_the_second_type_starting_yellow() throws {
        var d = try draft(chosen: 2)
        XCTAssertTrue(d.ownType(.second, true))
        XCTAssertEqual(d.type(2, .second)?.color, Self.yellow)
        XCTAssertEqual(d.type(2, .second)?.size, 40, "the rest is the box's")
        XCTAssertNil(d.languages(2), "but no languages")
    }

    /// LAY-06: a slide or next slide box asks for chords with a chord type: font, weight, colour, and its size as a part of the text's.
    func test_lay_06_a_chord_type_starts_bold_yellow_at_60_percent_of_the_text() throws {
        var d = try draft()
        XCTAssertNil(d.type(0, .chords), "no chord type: no chords")
        XCTAssertNil(d.chordPart(0))
        XCTAssertTrue(d.ownType(.chords, true))
        let chords = try XCTUnwrap(try box(d)["chords"] as? [String: Any])
        XCTAssertEqual(chords["weight"] as? Int, 700)
        XCTAssertEqual(chords["color"] as? [Int], Self.yellow)
        XCTAssertEqual(chords["size"] as? Double, 48, "the core stores canvas units: 60 % of 80")
        XCTAssertEqual(d.chordPart(0), 0.6)
        XCTAssertTrue(d.setChordPart(0.5))
        XCTAssertEqual(d.type(0, .chords)?.size, 40)
        XCTAssertFalse(d.setChordPart(0), "a chord has a size")
        XCTAssertFalse(d.setChordPart(.nan))
        // The text's size changes, the chords keep their part, in the same step.
        XCTAssertTrue(d.editType { $0.size = 100 })
        XCTAssertEqual(d.type(0, .chords)?.size, 50)
        XCTAssertEqual(d.chordPart(0), 0.5)
        d.undo()
        XCTAssertEqual(d.type(0)?.size, 80)
        XCTAssertEqual(d.type(0, .chords)?.size, 40, "one step for both")
        XCTAssertTrue(d.editType(.chords) { $0.font = "Georgia"; $0.weight = 400; $0.color = [255, 255, 255, 255] })
        XCTAssertFalse(d.editType(.chords) { $0.size = 10 }, "the size is a part of the text's, set as such")
        XCTAssertFalse(d.editType(.chords) { $0.outline = .init(width: 0.04, color: [0, 0, 0, 255]) }, "LAY-06 names font, weight, colour and size")
        XCTAssertEqual(d.missingFont(0, .chords, among: ["Helvetica Neue"]), "Georgia")
        XCTAssertNil(d.missingFont(0, .chords, among: ["Georgia"]))
        XCTAssertTrue(d.ownType(.chords, false))
        XCTAssertNil(try box(d)["chords"])
        XCTAssertEqual(LayoutDraft.kinds.filter(LayoutDraft.hasChords), ["slide", "next_slide"])
        d.chosen = 2
        XCTAssertFalse(d.ownType(.chords, true), "an arrangement has no chords")
    }
}
