import AppKit
import XCTest
@testable import CMVERSE

typealias Layout = EngineState.Layout
typealias Rect = EngineState.Rect

/// A layout as the engine writes it, from a dictionary.
func layout(_ dict: [String: Any]) throws -> Layout {
    try XCTUnwrap(decoded(changed(["layouts": [dict]])).layouts.first)
}

/// What a layout sends back, as a dictionary.
func whole(_ l: Layout) throws -> [String: Any] { try XCTUnwrap(l.whole.any as? [String: Any]) }
func boxes(_ l: Layout) throws -> [[String: Any]] { try XCTUnwrap(whole(l)["boxes"] as? [[String: Any]]) }

/// Two boxes overlap when they share more than an edge (LAY-08).
func overlap(_ a: Rect, _ b: Rect) -> Bool { a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h }

/// A PNG of one colour, as the output sends a `layout_picture`.
func png(_ hex: UInt32, width: Int = 160, height: Int = 90) throws -> String {
    let rep = try XCTUnwrap(NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height, bitsPerSample: 8, samplesPerPixel: 3,
                                             hasAlpha: false, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0))
    let color = NSColor(deviceRed: CGFloat(hex >> 16 & 0xFF) / 255, green: CGFloat(hex >> 8 & 0xFF) / 255, blue: CGFloat(hex & 0xFF) / 255, alpha: 1)
    for x in 0..<width { for y in 0..<height { rep.setColor(color, atX: x, y: y) } }
    return try XCTUnwrap(rep.representation(using: .png, properties: [:])).base64EncodedString()
}

/// Where the canvas lies in the window: the bounds of the pixels of its one-colour picture, inside the page's middle.
func canvas(_ seen: Picture, _ hex: UInt32) -> CGRect? {
    let zones = Zones(width: 1280)
    var found: CGRect?
    for y in stride(from: zones.status + 1, to: 800 - zones.bottom - 1, by: 1) {
        for x in stride(from: zones.rail + zones.service + 2 + 151, to: 1280 - zones.screens - 1, by: 1) where near(seen[x, y], hex) {
            found = found?.union(CGRect(x: x, y: y, width: 1, height: 1)) ?? CGRect(x: x, y: y, width: 1, height: 1)
        }
    }
    return found
}

/// LAY-08 and UI-06: the *Layouts* page (⌘4): the list, new and remove, the canvas with the picture, typed places, the arrow keys,
/// undo, *Save* and *Revert*.
@MainActor final class LayoutsPageTests: XCTestCase {
    static let full: [String: Any] = [
        "id": "full", "name": "Full text", "width": 1920, "height": 1080, "safe": 0.05,
        "boxes": [["x": 96, "y": 54, "w": 1728, "h": 972, "content": "slide", "style": ["size": 80, "line_spacing": 1.2]] as [String: Any]],
    ]
    private var tasks: [Task<Void, Never>] = []
    override func tearDown() async throws { tasks.forEach { $0.cancel() }; tasks = [] }

    private func state(_ keys: [String: Any] = [:]) throws -> EngineState {
        var all: [String: Any] = ["layouts": [Self.full, StateTests.singers], "output": ["on": true, "ready": true]]
        all.merge(keys) { $1 }
        return try decoded(changed(all))
    }
    private func draft() throws -> LayoutDraft { LayoutDraft(try layout(Self.full)) }

    // MARK: The draft: typed places, undo, revert

    func test_lay_08_a_layout_of_the_list_is_edited_as_a_draft_and_sent_back_whole() throws {
        var d = try draft()
        XCTAssertFalse(d.changed)
        XCTAssertEqual(d.base, try layout(Self.full))
        XCTAssertTrue(d.place(0, at: Rect(x: 100, y: 60, w: 1700, h: 900)))
        XCTAssertTrue(d.changed)
        XCTAssertEqual(d.layout.boxes[0].rect, Rect(x: 100, y: 60, w: 1700, h: 900))
        XCTAssertEqual(d.base, try layout(Self.full), "the engine's layout is not touched before Save")
        // What the app does not model survives: the box's type, the layout's safe area.
        let sent = try boxes(d.layout)[0]
        XCTAssertEqual(sent["style"] as? NSDictionary, ["size": 80, "line_spacing": 1.2] as NSDictionary)
        XCTAssertEqual(try whole(d.layout)["safe"] as? Double, 0.05)
        XCTAssertEqual([sent["x"], sent["y"], sent["w"], sent["h"]] as? [Double], [100, 60, 1700, 900])
        // Places are whole canvas units, so what the engine sends back is what was sent.
        XCTAssertTrue(d.place(0, at: Rect(x: 100.4, y: 60.6, w: 1700.2, h: 899.5)))
        XCTAssertEqual(d.layout.boxes[0].rect, Rect(x: 100, y: 61, w: 1701, h: 899), "the edges are rounded (FIX-28)")
        XCTAssertFalse(d.place(0, at: Rect(x: 100, y: 61, w: 1701, h: 899)), "nothing changes, no step")
        XCTAssertFalse(d.place(5, at: Rect(x: 0, y: 0, w: 10, h: 10)), "no such box")
        XCTAssertFalse(d.place(0, at: Rect(x: 0, y: 0, w: 0, h: 10)), "a box has a size")
        XCTAssertFalse(d.place(0, at: Rect(x: .nan, y: 0, w: 10, h: 10)))
    }

    func test_lay_08_undo_is_per_step_100_steps() throws {
        var d = try draft()
        XCTAssertFalse(d.canUndo)
        for x in [100.0, 200, 300] { d.place(0, at: Rect(x: x, y: 54, w: 1728, h: 972)) }
        d.undo()
        XCTAssertEqual(d.layout.boxes[0].rect.x, 200)
        d.undo(); d.undo()
        XCTAssertEqual(d.layout, d.base)
        XCTAssertFalse(d.changed)
        XCTAssertFalse(d.canUndo)
        d.undo()
        XCTAssertEqual(d.layout, d.base, "nothing to undo is nothing")
        for x in 1...101 { d.place(0, at: Rect(x: Double(x), y: 54, w: 1728, h: 972)) }
        for _ in 0..<100 { XCTAssertTrue(d.canUndo); d.undo() }
        XCTAssertFalse(d.canUndo, "100 steps")
        XCTAssertEqual(d.layout.boxes[0].rect.x, 1)
    }

    func test_lay_08_revert_drops_what_was_not_saved() throws {
        var d = try draft()
        d.place(0, at: Rect(x: 1, y: 2, w: 3, h: 4))
        d.revert()
        XCTAssertEqual(d.layout, d.base)
        XCTAssertFalse(d.changed)
        XCTAssertFalse(d.canUndo)
    }

    /// Review of #44: *Revert* of a layout never saved goes back to it as it was made.
    /// FIX-33: the line of a refused place goes with *Revert* and *Undo*, when nothing is refused any more.
    func test_lay_08_revert_and_undo_take_the_line_of_a_refused_place_away() throws {
        var d = LayoutDraft(try layout(StateTests.singers))
        XCTAssertTrue(d.layout.stage)
        let r = try XCTUnwrap(d.rect(0))
        XCTAssertTrue(d.place(0, at: Rect(x: r.x, y: r.y, w: r.w - 1, h: r.h)))
        let other = try XCTUnwrap(d.rect(1))
        XCTAssertFalse(d.place(0, at: other), "on top of the other box")
        XCTAssertEqual(d.note, Words.stageOverlap)
        d.revert()
        XCTAssertNil(d.note, "Revert")
        XCTAssertTrue(d.place(0, at: Rect(x: r.x, y: r.y, w: r.w - 1, h: r.h)))
        XCTAssertFalse(d.place(0, at: other))
        d.undo()
        XCTAssertNil(d.note, "Undo")
    }

    /// FIX-49: *Save* takes the line of a refusal away, as *Revert* and *Undo* do (FIX-33): what is saved is not refused.
    func test_lay_08_save_takes_the_line_of_a_refusal_away() throws {
        var d = try draft()
        XCTAssertTrue(d.place(0, at: Rect(x: 100, y: 54, w: 1728, h: 972)))
        XCTAssertFalse(d.resize(width: 15, height: 1080))
        XCTAssertEqual(d.note, Words.sizeRange)
        _ = d.save()
        XCTAssertNil(d.note, "a refused size")
        var stage = LayoutDraft(try layout(StateTests.singers))
        let r = try XCTUnwrap(stage.rect(0)), other = try XCTUnwrap(stage.rect(1))
        XCTAssertTrue(stage.place(0, at: Rect(x: r.x, y: r.y, w: r.w - 1, h: r.h)))
        XCTAssertFalse(stage.place(0, at: other))
        XCTAssertEqual(stage.note, Words.stageOverlap)
        _ = stage.save()
        XCTAssertNil(stage.note, "a refused place")
    }

    /// FIX-48: the line of a refusal has its room under the canvas always, so the canvas stays where it is when it comes and goes.
    func test_lay_08_the_line_of_a_refusal_does_not_move_the_canvas() throws {
        let colour: UInt32 = 0x204060
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["layouts": [Self.full], "output": ["on": true, "ready": true]]))
        engine.receive(#"{"v":1,"type":"layout_picture","layout":"full","id":"s1","png":"\#(try png(colour))"}"#)
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(try draft()))
        let desk = Desk(engine, ui)
        defer { desk.close() }
        let before = try XCTUnwrap(canvas(try desk.picture(), colour), "the canvas without a line")
        XCTAssertEqual(ui.draft?.resize(width: 15, height: 1080), false)
        XCTAssertEqual(ui.draft?.note, Words.sizeRange)
        desk.wait()
        let seen = try desk.picture()
        XCTAssertEqual(canvas(seen, colour), before, "the line came: the canvas stays")
        let zones = Zones(width: 1280)
        let under = CGRect(x: zones.rail + zones.service + 2 + 151, y: before.maxY, width: 1280 - zones.screens - 1 - (zones.rail + zones.service + 2 + 151),
                           height: 800 - zones.bottom - 1 - before.maxY)
        XCTAssertGreaterThan(seen.count(0xF5A524, in: under), 5, "the line is drawn under the canvas, in amber")
        ui.draft?.revert()
        desk.wait()
        XCTAssertEqual(canvas(try desk.picture(), colour), before, "the line went: the canvas stays")
    }

    func test_lay_08_revert_of_a_new_layout_goes_back_to_it_as_it_was_made() throws {
        var d = LayoutDraft.new(stage: false, in: try state())
        let made = d.layout
        XCTAssertTrue(d.add("text"))
        XCTAssertTrue(d.place(1, at: Rect(x: 100, y: 60, w: 1000, h: 500)))
        d.revert()
        XCTAssertEqual(d.layout, made)
        XCTAssertFalse(d.canUndo)
        XCTAssertNil(d.base)
        XCTAssertTrue(d.changed, "still not saved")
    }

    func test_lay_08_the_arrow_keys_move_the_chosen_box_1_unit_10_with_shift() throws {
        var d = try draft()
        XCTAssertFalse(d.nudge(1, 0), "no box chosen")
        d.chosen = 0
        XCTAssertTrue(d.nudge(1, 0))
        XCTAssertTrue(d.nudge(0, -10))
        XCTAssertEqual(d.layout.boxes[0].rect, Rect(x: 97, y: 44, w: 1728, h: 972))
        d.undo()
        XCTAssertEqual(d.layout.boxes[0].rect, Rect(x: 97, y: 54, w: 1728, h: 972), "each key is a step")
    }

    /// On the Layouts page with a box chosen the arrows are the box's, never Go or Back; anywhere else they stay Go and Back.
    func test_lay_08_the_arrows_move_a_box_on_the_layouts_page_and_are_not_go() throws {
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 10, height: 10), styleMask: .borderless, backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        defer { window.close() }
        let ui = UIState()
        var sent: [Command] = []
        let keys = LiveKeys(ui: ui) { sent.append($0) }
        let arrow: NSEvent.ModifierFlags = [.numericPad, .function]
        func press(_ code: UInt16, _ flags: NSEvent.ModifierFlags = []) throws -> Bool {
            let c = code == 124 ? "\u{F703}" : code == 123 ? "\u{F702}" : code == 125 ? "\u{F701}" : "\u{F700}"
            let event = try XCTUnwrap(NSEvent.keyEvent(
                with: .keyDown, location: .zero, modifierFlags: arrow.union(flags), timestamp: 0, windowNumber: window.windowNumber,
                context: nil, characters: c, charactersIgnoringModifiers: c, isARepeat: false, keyCode: code))
            return keys.handle(event, in: window, state: try state())
        }
        ui.go(.page(.layouts))
        ui.go(.draft(try draft()))
        XCTAssertTrue(try press(124))
        XCTAssertEqual(sent, [.go], "no box chosen: the arrow is Go")
        sent = []
        ui.draft?.chosen = 0
        XCTAssertTrue(try press(124))
        XCTAssertTrue(try press(125, .shift))
        XCTAssertTrue(try press(123))
        XCTAssertTrue(try press(126))
        XCTAssertEqual(sent, [], "never Go or Back")
        XCTAssertEqual(ui.draft?.layout.boxes[0].rect, Rect(x: 96, y: 63, w: 1728, h: 972))
        ui.go(.page(.service))
        ui.leave()
        XCTAssertTrue(try press(124))
        XCTAssertEqual(sent, [.go])
    }

    // MARK: Save and the engine

    func test_lay_08_save_sends_the_whole_layout_and_the_draft_follows_the_engine() throws {
        var d = try draft()
        d.place(0, at: Rect(x: 100, y: 60, w: 1700, h: 900))
        let saving = d.layout
        XCTAssertEqual(d.save(), .layout(saving))
        XCTAssertTrue(d.changed, "until the engine has it")
        // The engine writes it back with what it fills in itself.
        var canonical = Self.full
        canonical["boxes"] = [["x": 100, "y": 60, "w": 1700, "h": 900, "content": "slide", "opacity": 1, "style": ["size": 80, "line_spacing": 1.2]]]
        d.follow(try layout(canonical))
        XCTAssertFalse(d.changed)
        XCTAssertEqual(d.layout, try layout(canonical))
        // An edit between Save and the engine's answer stays.
        d.place(0, at: Rect(x: 1, y: 1, w: 10, h: 10))
        _ = d.save()
        d.place(0, at: Rect(x: 2, y: 2, w: 10, h: 10))
        canonical["boxes"] = [["x": 1, "y": 1, "w": 10, "h": 10, "content": "slide", "opacity": 1]]
        d.follow(try layout(canonical))
        XCTAssertTrue(d.changed)
        XCTAssertEqual(d.base, try layout(canonical))
        XCTAssertEqual(d.layout.boxes[0].rect, Rect(x: 2, y: 2, w: 10, h: 10))
        // Another app's save reaches a draft without changes.
        var other = try draft()
        other.follow(try layout(canonical))
        XCTAssertEqual(other.layout, try layout(canonical))
        XCTAssertFalse(other.changed)
    }

    func test_lay_08_new_layout_and_new_stage_layout() throws {
        let s = try state(["layouts": [Self.full, StateTests.singers, ["id": "x", "name": Words.newLayout, "width": 16, "height": 16, "boxes": []]]])
        var plain = LayoutDraft.new(stage: false, in: s)
        XCTAssertNil(plain.base)
        XCTAssertTrue(plain.changed, "a new layout is not saved")
        XCTAssertFalse(s.layouts.map(\.id).contains(plain.layout.id))
        XCTAssertFalse(s.layouts.map(\.name).contains(plain.layout.name), "a name of its own")
        XCTAssertTrue(plain.layout.name.hasPrefix(Words.newLayout))
        XCTAssertFalse(plain.layout.stage)
        XCTAssertEqual([plain.layout.width, plain.layout.height], [1920, 1080])
        XCTAssertEqual(plain.layout.boxes.map(\.content), ["slide"])
        XCTAssertEqual(plain.save(), .layout(plain.layout))

        let stage = LayoutDraft.new(stage: true, in: s)
        XCTAssertTrue(stage.layout.stage)
        XCTAssertEqual(stage.layout.name, Words.newStageLayout)
        XCTAssertNotEqual(stage.layout.id, plain.layout.id)
        XCTAssertEqual(stage.layout.boxes.map(\.content), ["slide", "next_slide"])
        XCTAssertFalse(overlap(stage.layout.boxes[0].rect, stage.layout.boxes[1].rect), "LAY-06: no overlap on the stage")
        for box in try boxes(stage.layout) {
            // LAY-06: the slide and next slide of a stage never shrink below 4 % of the height.
            XCTAssertEqual(try XCTUnwrap((box["style"] as? [String: Any])?["smallest"] as? Double), 1080 * 0.04, accuracy: 0.001)
        }
    }

    /// FIX-31: the first thing a builder does on a new stage layout is add the part or the arrangement; there is room for them.
    func test_lay_08_a_new_stage_layout_has_room_for_the_part_and_the_arrangement() throws {
        var d = LayoutDraft.new(stage: true, in: try state())
        for kind in ["part", "arrangement"] { XCTAssertTrue(d.add(kind), "\(kind): \(d.note ?? "")") }
        XCTAssertNil(d.note)
        XCTAssertEqual(d.layout.boxes.map(\.content), ["slide", "next_slide", "part", "arrangement"])
        for (i, a) in d.layout.boxes.enumerated() {
            XCTAssertTrue(a.rect.x >= 0 && a.rect.y >= 0 && a.rect.x + a.rect.w <= 1920 && a.rect.y + a.rect.h <= 1080, "\(i) inside the canvas")
            for (j, b) in d.layout.boxes.enumerated() where j > i { XCTAssertFalse(overlap(a.rect, b.rect), "\(i) and \(j) overlap") }
        }
    }

    func test_lay_08_remove_drops_the_draft_and_is_the_engines_for_a_saved_layout() throws {
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(try draft()))
        XCTAssertEqual(ui.removing(), .removeLayout("full"))
        XCTAssertNil(ui.draft)
        ui.go(.draft(LayoutDraft.new(stage: false, in: try state())))
        XCTAssertNil(ui.removing(), "a layout never saved is only dropped")
        XCTAssertNil(ui.draft)
        XCTAssertNil(ui.removing())
    }

    /// FIX-32: *Remove* asks first, as leaving with changes does; only *Remove* in the question takes the layout away, *Cancel*
    /// keeps it open. A new layout never saved and not changed loses nothing: it goes at once.
    func test_lay_08_remove_asks_first_and_cancel_keeps_the_layout() throws {
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(try draft()))
        XCTAssertNil(ui.remove(), "asks; nothing sent yet")
        XCTAssertTrue(ui.removingShown)
        XCTAssertEqual(ui.draft?.layout.id, "full")
        ui.keep()
        XCTAssertFalse(ui.removingShown)
        XCTAssertEqual(ui.draft?.layout.id, "full", "Cancel keeps the layout open")
        XCTAssertNil(ui.confirmRemove(), "nothing was asked")
        XCTAssertEqual(ui.draft?.layout.id, "full")

        XCTAssertNil(ui.remove())
        ui.removingShown = false
        XCTAssertTrue(ui.removingShown, "the alert's own dismissal does not answer; only its buttons do")
        XCTAssertEqual(ui.confirmRemove(), .removeLayout("full"))
        XCTAssertNil(ui.draft)
        XCTAssertFalse(ui.removingShown)

        ui.go(.draft(LayoutDraft.new(stage: false, in: try state())))
        XCTAssertNil(ui.remove(), "a layout never saved is only dropped")
        XCTAssertFalse(ui.removingShown, "nothing to lose: no question")
        XCTAssertNil(ui.draft)

        ui.go(.draft(LayoutDraft.new(stage: false, in: try state())))
        ui.draft?.place(0, at: Rect(x: 1, y: 1, w: 10, h: 10))
        XCTAssertNil(ui.remove())
        XCTAssertTrue(ui.removingShown, "a new layout with changes asks")
        XCTAssertNil(ui.confirmRemove(), "never saved: the engine is not asked")
        XCTAssertNil(ui.draft)

        XCTAssertNotEqual(Words.removeQuestion("Full text"), Words.leaveQuestion)
        XCTAssertTrue(Words.removeQuestion("Full text").contains("Full text"), "the question names the layout")
        XCTAssertFalse(Words.removeLine.isEmpty)
    }

    /// OUT-09: *Save* and *Remove* say why they are off while the screens are locked.
    func test_lay_08_save_and_remove_are_off_while_locked() throws {
        XCTAssertEqual(try state(["locked": true]).layoutsOff, Words.lockedLayouts)
        XCTAssertNil(try state(["locked": false]).layoutsOff)
        XCTAssertNotEqual(Words.lockedLayouts, Words.locked, "the routes' line speaks of routes")
    }

    // MARK: Leaving

    /// Undo lasts until the page is left; leaving with changes, or opening another layout, asks first.
    func test_lay_08_leaving_the_page_with_changes_asks_first() throws {
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(try draft()))
        XCTAssertNil(ui.asking)
        ui.go(.page(.service))
        XCTAssertEqual(ui.page, .service, "nothing to lose: at once")
        XCTAssertNil(ui.draft, "undo lasts until the page is left")

        ui.go(.page(.layouts))
        ui.go(.draft(try draft()))
        ui.draft?.place(0, at: Rect(x: 1, y: 1, w: 10, h: 10))
        ui.go(.page(.layouts))
        XCTAssertNil(ui.asking, "the page that is open: nothing to ask")
        ui.go(.page(.screens))
        XCTAssertEqual(ui.page, .layouts)
        XCTAssertEqual(ui.asking, .page(.screens))
        ui.stay()
        XCTAssertNil(ui.asking)
        XCTAssertEqual(ui.draft?.changed, true)
        let other = LayoutDraft(try layout(StateTests.singers))
        ui.go(.draft(other))
        XCTAssertEqual(ui.asking, .draft(other))
        XCTAssertEqual(ui.draft?.layout.id, "full")
        ui.leave()
        XCTAssertEqual(ui.draft?.layout.id, "singers")
        XCTAssertEqual(ui.page, .layouts)
        ui.draft?.place(0, at: Rect(x: 1, y: 1, w: 10, h: 10))
        ui.go(.page(.service))
        ui.leave()
        XCTAssertEqual(ui.page, .service)
        XCTAssertNil(ui.draft)
    }

    /// Review of #44: the alert's own dismissal never takes away what *Leave* is to do; only its buttons answer.
    func test_lay_08_leave_works_also_after_the_alert_closed_itself() throws {
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(try draft()))
        ui.draft?.place(0, at: Rect(x: 1, y: 1, w: 10, h: 10))
        ui.go(.page(.service))
        XCTAssertTrue(ui.askingShown)
        ui.askingShown = false
        ui.leave()
        XCTAssertEqual(ui.page, .service)
        XCTAssertNil(ui.draft)
    }

    /// The state's layouts reach the draft: a save that came through, or another app's.
    func test_lay_08_the_window_follows_the_engines_layouts() throws {
        let ui = UIState()
        let before = try state()
        ui.go(.page(.layouts))
        ui.go(.draft(try draft()))
        ui.draft?.place(0, at: Rect(x: 100, y: 60, w: 1700, h: 900))
        _ = ui.draft?.save()
        var saved = Self.full
        saved["boxes"] = [["x": 100, "y": 60, "w": 1700, "h": 900, "content": "slide", "opacity": 1, "style": ["size": 80, "line_spacing": 1.2]]]
        ui.follow(from: before, to: try state(["layouts": [saved, StateTests.singers]]))
        XCTAssertEqual(ui.draft?.changed, false)
    }

    // MARK: The picture

    func test_lay_08_the_layout_picture_is_kept_by_layout_and_shown_only_with_an_output() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["output": ["on": true, "ready": true]]))
        XCTAssertNil(engine.layoutPicture(of: "full"))
        engine.receive(#"{"v":1,"type":"layout_picture","layout":"full","id":"s1","png":"\#(try png(0x204060))"}"#)
        XCTAssertNotNil(engine.layoutPicture(of: "full"))
        XCTAssertNil(engine.layoutPicture(of: "singers"))
        engine.receive(#"{"v":1,"type":"layout_picture","layout":"full","id":"s2","png":"not a picture"}"#)
        XCTAssertNotNil(engine.layoutPicture(of: "full"), "one that cannot be read changes nothing")
        XCTAssertTrue(engine.pictures.isEmpty, "no screen's picture")
        engine.receive(running)
        XCTAssertNil(engine.layoutPicture(of: "full"), "no output, no picture")
    }

    func test_lay_08_the_picture_is_asked_for_the_draft_with_the_fullest_or_a_chosen_slide() throws {
        var d = try draft()
        XCTAssertEqual(d.drawing, .drawLayout(d.layout, item: nil, index: 0))
        d.slide = EngineState.Place(item: "song1", index: 2, aside: nil)
        d.place(0, at: Rect(x: 1, y: 1, w: 10, h: 10))
        XCTAssertEqual(d.drawing, .drawLayout(d.layout, item: "song1", index: 2))
    }

    /// Every change of the draft asks the output for its picture, before any Save.
    func test_lay_08_every_change_asks_for_a_new_picture() async throws {
        let fake = try FakeEngine(greeting: try changed(["layouts": [Self.full], "output": ["on": true, "ready": true]]))
        defer { fake.stop() }
        let engine = EngineClient(port: fake.port)
        tasks.append(Task { await engine.run() })
        await eventually("online") { engine.link == .online }
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(try draft()))
        let desk = Desk(engine, ui)
        defer { desk.close() }
        func drawn(x: Double) -> Bool {
            fake.heard.contains { text in
                guard let o = try? JSONSerialization.jsonObject(with: Data(text.utf8)) as? [String: Any], o["cmd"] as? String == "draw_layout",
                      let l = o["layout"] as? [String: Any], let b = (l["boxes"] as? [[String: Any]])?.first else { return false }
                return b["x"] as? Double == x
            }
        }
        await eventually("the picture of the layout opened") { desk.wait(0.02); return drawn(x: 96) }
        ui.draft?.chosen = 0
        ui.draft?.nudge(1, 0)
        await eventually("the picture of the change") { desk.wait(0.02); return drawn(x: 97) }
        XCTAssertFalse(fake.heard.contains { $0.contains(#""cmd":"layout""#) }, "nothing is saved")
    }

    // MARK: The page in the window (UI-06)

    func test_ui_06_layouts_is_on_the_rail_and_changes_the_middle_only() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["layouts": [Self.full], "output": ["on": true, "ready": true]]))
        let service = try picture(of: engine)
        let ui = UIState()
        ui.go(.page(.layouts))
        let layouts = try picture(of: engine, ui)
        let zones = Zones(width: 1280), middle = zones.rail + zones.service + 2
        var differs = 0
        for y in stride(from: CGFloat(30), to: 800, by: 23) {
            for x in stride(from: CGFloat(2), to: 1280, by: 19) {
                let inMiddle = x > middle && x < 1280 - zones.screens - 1 && y < 800 - zones.bottom - 1
                if inMiddle { if !near(service[x, y], layouts[x, y]) { differs += 1 } }
                else if x > zones.rail + 1 { XCTAssertTrue(near(service[x, y], layouts[x, y]), "outside the middle at \(x), \(y)") }
            }
        }
        XCTAssertGreaterThan(differs, 20, "the middle shows the page")
        // A click on the rail's Layouts (the fourth place) opens it.
        let clicked = UIState()
        let desk = Desk(engine, clicked)
        defer { desk.close() }
        try desk.click(zones.rail / 2, zones.status + 1 + 4 + 3 * 41 + 20)
        XCTAssertEqual(clicked.page, .layouts)
    }

    /// Review of #44: a click only chooses a box; it does not snap it to a place nearby, and it is no undo step.
    func test_lay_08_a_click_on_a_box_chooses_it_and_changes_nothing() throws {
        var near = Self.full
        near["boxes"] = [["x": 93, "y": 50, "w": 1740, "h": 980, "content": "slide"] as [String: Any]]
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["layouts": [near], "output": ["on": true, "ready": true]]))
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(LayoutDraft(try layout(near))))
        let desk = Desk(engine, ui)
        defer { desk.close() }
        // The middle of the canvas, under the toolbars and above the fields: inside the box, 3 units from the safe area's edge.
        let zones = Zones(width: 1280), editor = zones.rail + zones.service + 2 + 151
        try desk.click((editor + 1280 - zones.screens - 1) / 2, 354)
        XCTAssertEqual(ui.draft?.chosen, 0, "the click chose the box")
        XCTAssertEqual(ui.draft?.changed, false)
        XCTAssertEqual(ui.draft?.canUndo, false)
    }

    /// FIX-41: a click on the canvas takes the keys from a typed field, so the arrows move the box and not the caret.
    func test_lay_08_a_click_on_the_canvas_takes_the_keys_from_a_typed_field() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["layouts": [Self.full], "output": ["on": true, "ready": true]]))
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(try draft()))
        ui.draft?.chosen = 0
        let desk = Desk(engine, ui)
        defer { desk.close() }
        var fields: [NSTextField] = [], views: [NSView] = [desk.window.contentView].compactMap { $0 }
        while let v = views.popLast() {
            if let f = v as? NSTextField, f.isEditable { fields.append(f) }
            views += v.subviews
        }
        let x = try XCTUnwrap(fields.first { $0.stringValue == "96" }, "the x field")
        XCTAssertTrue(desk.window.makeFirstResponder(x))
        XCTAssertTrue(desk.window.firstResponder is NSText, "typing in x")
        let zones = Zones(width: 1280), editor = zones.rail + zones.service + 2 + 151
        try desk.click((editor + 1280 - zones.screens - 1) / 2, 354)
        XCTAssertEqual(ui.draft?.chosen, 0, "the click chose the box")
        XCTAssertFalse(desk.window.firstResponder is NSText, "the field has the keys no more")
        let keys = LiveKeys(ui: ui) { _ in }
        let event = try XCTUnwrap(NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: [.numericPad, .function], timestamp: 0, windowNumber: desk.window.windowNumber,
            context: nil, characters: "\u{F703}", charactersIgnoringModifiers: "\u{F703}", isARepeat: false, keyCode: 124))
        XCTAssertTrue(keys.handle(event, in: desk.window, state: engine.state))
        XCTAssertEqual(ui.draft?.rect(0)?.x, 97, "the arrow moved the box")
    }

    /// FIX-43: the slide menu names each slide by its part and first words, from the text the engine sends.
    func test_lay_08_the_slide_menu_names_each_slide_by_its_first_words() {
        typealias Slide = EngineState.Slide
        XCTAssertEqual(Words.slideName(Slide(label: "V1", text: "The morning comes over the water\nand the light"), 1),
                       "V1 · The morning comes over the …")
        XCTAssertEqual(Words.slideName(Slide(label: nil, text: "Good morning"), 2), "Good morning")
        XCTAssertEqual(Words.slideName(Slide(label: "C", text: "  Hold on,\n hold on  "), 3), "C · Hold on, hold on")
        XCTAssertEqual(Words.slideName(Slide(label: nil, text: ""), 4), "Slide 4", "a slide without text keeps its number")
        XCTAssertEqual(Words.slideName(Slide(label: "B", text: ""), 5), "B")
    }

    /// FIX-30: the typed place under the canvas follows a drag, a key or a typed value at once, not one step later.
    func test_lay_08_the_typed_place_shows_the_new_place_at_once() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["layouts": [Self.full], "output": ["on": true, "ready": true]]))
        let ui = UIState()
        ui.go(.page(.layouts))
        ui.go(.draft(try draft()))
        ui.draft?.chosen = 0
        let desk = Desk(engine, ui)
        defer { desk.close() }
        func shown() -> [String] {
            var all: [String] = [], views: [NSView] = [desk.window.contentView].compactMap { $0 }
            while let v = views.popLast() {
                if let f = v as? NSTextField, f.isEditable { all.append(f.stringValue) }
                views += v.subviews
            }
            return all
        }
        XCTAssertTrue(shown().contains("96"), "\(shown())")
        for (n, (dx, dy)) in [(1.0, 0.0), (0, 10), (-11, 0)].enumerated() {
            ui.draft?.nudge(dx, dy)
            desk.wait()
            let r = try XCTUnwrap(ui.draft?.rect(0))
            for v in [r.x, r.y] { XCTAssertTrue(shown().contains(String(Int(v))), "step \(n + 1): \(v) in \(shown())") }
        }
        ui.draft?.place(0, at: Rect(x: 100, y: 60, w: 1000, h: 500))
        desk.wait()
        for v in ["100", "60", "1000", "500"] { XCTAssertTrue(shown().contains(v), "a typed place: \(v) in \(shown())") }
    }

    /// FIX-50: at a 1280 window a long font name changes the font's own row of the type panel and nothing under it: *Weight*
    /// and *Colour* stay on one line, so the rows below do not move, and the colour stays in the panel.
    func test_lay_02_a_long_font_name_keeps_the_type_panel_s_rows_where_they_are() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["layouts": [Self.full], "output": ["on": true, "ready": true]]))
        func seen(_ font: String) throws -> Picture {
            var d = try draft()
            d.chosen = 0
            d.editType { $0.font = font }
            let ui = UIState()
            ui.go(.page(.layouts))
            ui.go(.draft(d))
            let desk = Desk(engine, ui)
            defer { desk.close() }
            return try desk.picture()
        }
        // Neither is on the Mac, so both have the line of a missing font under the panel; only the length differs.
        let (short, wide) = (try seen("Abc"), try seen("Abcdefghij Klmnopqrst Uvwxyz Display Condensed Extra Bold"))
        // Under the status bar, whose clock may change between the two pictures.
        let rows = (Int(Zones(width: 1280).status) + 1..<800).filter { y in
            (0..<1280).contains { x in short[CGFloat(x), CGFloat(y)] != wide[CGFloat(x), CGFloat(y)] }
        }
        let font = try XCTUnwrap(rows.min(), "the font's name is shown")
        // The panel is 120 points high from the font's row; the line of the missing font lies under it. The next row starts
        // about 29 points lower: rows that moved would change down to the panel's foot. The font's row is 21 points here, 26
        // on the macOS runner (FIX-50).
        let panel = rows.filter { $0 < font + 110 }
        XCTAssertLessThan((panel.max() ?? font) - font, 32, "rows \(font) to \(panel.max() ?? font) change: more than the font's own row")
        let band = CGRect(x: 0, y: CGFloat(font) - 4, width: 960, height: 26)
        let well = short.count(0xFFFFFF, in: band)
        XCTAssertGreaterThan(well, 300, "the white colour well in the font's row")
        XCTAssertGreaterThanOrEqual(wide.count(0xFFFFFF, in: band), well * 9 / 10, "the colour well stays in the panel")
    }

    /// FIX-52: at a 1280 window where scroll bars are always shown, the words of the type panel are whole, *Down* too, not
    /// cut to *Do…*. At 1440 everything fits: its words must give as much light at 1280 as there.
    func test_lay_02_the_type_panel_s_labels_are_whole_at_a_1280_window() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["layouts": [Self.full], "output": ["on": true, "ready": true]]))
        func labels(_ width: CGFloat) throws -> Int {
            var d = try draft()
            d.chosen = 0
            let ui = UIState()
            ui.go(.page(.layouts))
            ui.go(.draft(d))
            let desk = Desk(engine, ui, width: width)
            defer { desk.close() }
            let zones = Zones(width: width), seen = try desk.picture()
            // The middle, from under the canvas's typed place to the bottom bar: the type panel and the list's foot.
            let left = zones.rail + zones.service + 2, foot = 800 - zones.bottom
            var ink = 0
            for y in Int(foot) - 160..<Int(foot) - 2 {
                for x in Int(left)..<Int(width - zones.screens) - 1 {
                    let c = seen[CGFloat(x), CGFloat(y)]
                    if (c >> 16 & 0xFF) + (c >> 8 & 0xFF) + (c & 0xFF) > 3 * 0x60 { ink += 1 }
                }
            }
            return ink
        }
        // A scroll bar that stays takes 15 points of the panel: as a window of 1265 without one.
        let (narrow, wide) = (try labels(1280 - 15), try labels(1440))
        XCTAssertGreaterThan(wide, 1000, "the panel's words")
        XCTAssertGreaterThanOrEqual(narrow, wide, "words are cut at 1280: \(narrow) of \(wide) light pixels")
    }

    /// The output's picture fills the canvas at the layout's proportion; the chosen box's outline is blue over it (UI-03).
    func test_lay_08_the_canvas_shows_the_picture_with_the_outlines_over_it() throws {
        let colour: UInt32 = 0x204060
        for withOutput in [true, false] {
            let engine = EngineClient(port: 0)
            engine.receive(try changed(["layouts": [Self.full], "output": ["on": true, "ready": true]]))
            engine.receive(#"{"v":1,"type":"layout_picture","layout":"full","id":"s1","png":"\#(try png(colour))"}"#)
            if !withOutput { engine.receive(try changed(["layouts": [Self.full]])) }
            let ui = UIState()
            ui.go(.page(.layouts))
            ui.go(.draft(try draft()))
            ui.draft?.chosen = 0
            let seen = try picture(of: engine, ui)
            let zones = Zones(width: 1280)
            let middle = CGRect(x: zones.rail + zones.service + 2, y: zones.status + 1, width: 1280 - zones.rail - zones.service - zones.screens - 3,
                                height: 800 - zones.status - zones.bottom - 2)
            let picture = seen.count(colour, in: middle), blue = seen.count(0x3E8EF7, in: middle)
            if withOutput { XCTAssertGreaterThan(picture, 40000, "the picture, as large as the middle lets it be") }
            else { XCTAssertEqual(picture, 0, "no output, no picture") }
            XCTAssertGreaterThan(blue, 300, "the chosen box's outline and handles, with output \(withOutput)")
        }
    }
}
