import AppKit
import XCTest
@testable import CMVERSE

/// UI-09: a click is live, and with *Prepare* on it only chooses.
@MainActor final class PrepareTests: XCTestCase {
    private var tasks: [Task<Void, Never>] = []
    private let song = "song1"

    override func tearDown() async throws { tasks.forEach { $0.cancel() }; tasks = [] }

    private func place(_ item: String, _ index: Int) -> [String: Any] { ["item": item, "index": index, "aside": NSNull()] }

    func test_ui_09_a_click_is_live_and_with_prepare_on_it_only_chooses() throws {
        let ui = UIState()
        XCTAssertFalse(ui.prepare, "off at every start: who does not know the switch gets a live click")
        XCTAssertEqual(ui.click(song, 2), .slide(item: song, index: 2))
        XCTAssertNil(ui.chosen)
        XCTAssertNil(ui.enter(), "Enter is nothing without Prepare")
        ui.prepare = true
        XCTAssertNil(ui.enter(), "nothing is chosen yet")
        XCTAssertNil(ui.click(song, 2))
        XCTAssertEqual(ui.chosen, EngineState.Place(item: song, index: 2, aside: nil))
        XCTAssertEqual(ui.enter(), .slide(item: song, index: 2))
        XCTAssertNotNil(ui.chosen, "until the engine says that it is live: the command can get lost")
        ui.prepare = false
        XCTAssertNil(ui.chosen)
    }

    /// Enter never brings a slide that the operator does not see any more.
    func test_ui_09_a_choice_goes_when_it_is_live_or_out_of_view() throws {
        let before = try decoded(running)
        func choosing(_ index: Int, then keys: [String: Any]) throws -> EngineState.Place? {
            let ui = UIState()
            ui.follow(from: nil, to: before)
            ui.prepare = true
            _ = ui.click(song, index)
            ui.follow(from: before, to: try decoded(try changed(keys)))
            return ui.chosen
        }
        XCTAssertNotNil(try choosing(2, then: ["live": place(song, 1)]), "Go within the song leaves it")
        XCTAssertNotNil(try choosing(2, then: ["messages": [["text": "Something."]]]))
        XCTAssertNil(try choosing(2, then: ["live": place(song, 2)]), "it is live")
        XCTAssertNotNil(try choosing(2, then: ["live": place(song, 2), "black": true]), "it is not on")
        XCTAssertNil(try choosing(2, then: ["live": place("welcome", 0)]), "the middle shows another item")
        let other: [String: Any] = ["id": "sunday", "name": "Sunday", "look": "", "items": [["id": song, "kind": "slides", "title": "Other", "slides": [["label": NSNull(), "text": "x"]]] as [String: Any]]]
        XCTAssertNil(try choosing(0, then: ["service": other]), "it may be another slide now")
    }

    func test_ui_09_with_prepare_on_a_click_chooses_and_enter_makes_live() async throws {
        let fake = try FakeEngine(greeting: running)
        defer { fake.stop() }
        let engine = EngineClient(port: fake.port, retry: 0.05), ui = UIState()
        tasks.append(Task { await engine.run() })
        await eventually("online") { engine.link == .online }
        let desk = Desk(engine, ui)
        defer { desk.close() }
        // The switch is in the status bar; the others there are off and do nothing.
        for x in stride(from: CGFloat(850), to: 1200, by: 9) where !ui.prepare { try desk.click(x, 13) }
        XCTAssertTrue(ui.prepare, "the switch is found and works")
        let third = desk.cell(3, under: 23)
        try desk.click(third.0, third.1)
        XCTAssertEqual(ui.chosen?.index, 2)
        XCTAssertEqual(fake.heard, [], "a click sends nothing")
        let keys = LiveKeys(ui: ui) { engine.send($0) }
        for code in [36, 76] as [UInt16] {
            let enter = try XCTUnwrap(NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: desk.window.windowNumber,
                                                       context: nil, characters: "\r", charactersIgnoringModifiers: "\r", isARepeat: false, keyCode: code))
            XCTAssertTrue(keys.handle(enter, in: desk.window, state: engine.state))
        }
        await eventually("twice Enter") { fake.heard.count == 2 }
        XCTAssertTrue(fake.heard.allSatisfy { $0.contains("\"slide\"") && $0.contains("song1") && $0.contains("2") }, "\(fake.heard)")
        fake.say(try changed(["live": place(song, 2), "next": place(song, 3)]))
        await eventually("live, so no longer chosen") { ui.chosen == nil }
        ui.prepare = false
        desk.wait()
        XCTAssertFalse(keys.handle(try XCTUnwrap(NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: desk.window.windowNumber,
                                                                 context: nil, characters: "\r", charactersIgnoringModifiers: "\r", isARepeat: false, keyCode: 36)),
                                   in: desk.window, state: engine.state), "without Prepare Enter is the Mac's")
    }

    /// UI-03: blue is chosen. On its own line above the slides, over the whole width, so nobody overlooks it.
    func test_ui_09_it_is_plain_to_see_that_prepare_is_on() throws {
        let engine = EngineClient(port: 0)
        engine.receive(running)
        for (day, blue) in [(false, 0x3E8EF7), (true, 0x0B63D6)] as [(Bool, UInt32)] {
            let zones = Zones(width: 1280), left = zones.rail + zones.service + 2
            let line = CGRect(x: left, y: zones.status + 24, width: 1280 - left - zones.screens - 1, height: 22)
            let bar = CGRect(x: 640, y: 0, width: 640, height: zones.status)
            let off = try picture(of: engine, day: day)
            XCTAssertEqual(off.count(blue, in: CGRect(x: left, y: 0, width: 1280 - left, height: 800)), 0, "day \(day)")
            let ui = UIState()
            ui.prepare = true
            let on = try picture(of: engine, ui, day: day)
            XCTAssertGreaterThan(on.count(blue, in: line), 100, "the line above the slides, day \(day)")
            XCTAssertGreaterThan(on.count(blue, in: bar), 40, "the switch, day \(day)")
            // The chosen cell has a blue edge of 2, and its word; the live one keeps its green.
            let desk = Desk(engine, ui), (x, y) = desk.cell(3, under: 23)
            desk.close()
            let cell = CGRect(x: x - Desk.cellSize.width / 2, y: y - Desk.cellSize.height / 2, width: Desk.cellSize.width, height: Desk.cellSize.height)
            XCTAssertEqual(on.count(blue, in: cell), 0, "day \(day)")
            _ = ui.click(song, 2)
            XCTAssertGreaterThan(try picture(of: engine, ui, day: day).count(blue, in: cell), 900, "day \(day)")
        }
    }
}
