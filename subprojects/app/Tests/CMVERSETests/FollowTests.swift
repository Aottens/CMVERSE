import AppKit
import XCTest
@testable import CMVERSE

/// The window follows the service: UI-06, UI-07, UI-08, UI-10.
@MainActor final class FollowTests: XCTestCase {
    private let zones = Zones(width: 1280)
    private var middle: CGRect { CGRect(x: zones.rail + zones.service + 2, y: zones.status + 25, width: 1280 - zones.rail - zones.service - zones.screens - 3, height: 570) }
    private var list: CGRect { CGRect(x: zones.rail + 1, y: zones.status + 25, width: zones.service, height: 570) }
    private let green: UInt32 = 0x46A758, blue: UInt32 = 0x3E8EF7, bg: UInt32 = 0x121314, surf: UInt32 = 0x1A1C1E

    private func engine(_ text: String = running) -> EngineClient {
        let engine = EngineClient(port: 0)
        engine.receive(text)
        return engine
    }
    private func place(_ item: String, _ index: Int, aside: String? = nil) -> [String: Any] { ["item": item, "index": index, "aside": aside ?? NSNull()] }

    /// Forty songs of sixty slides, at slide `index` of song `item`.
    private func long(_ item: Int, _ index: Int) throws -> String {
        let items = (0..<40).map { ["id": "s\($0)", "kind": "song", "title": "Song \($0)", "slides": (0..<60).map { ["label": "V\($0 + 1)", "text": "Line \($0)"] }] as [String: Any] }
        return try changed(["service": ["id": "long", "name": "Long", "look": "", "items": items] as [String: Any],
                            "live": place("s\(item)", index), "next": place("s\(item)", index + 1)])
    }

    // MARK: UI-06

    func test_ui_06_the_rail_has_six_places_and_the_later_ones_say_why_they_are_off() throws {
        XCTAssertEqual(Words.railItems, ["Service", "Songs", "Media", "Layouts", "Screens", "Control"])
        XCTAssertEqual((1...6).map(Words.railKey), ["⌘1", "⌘2", "⌘3", "⌘4", "⌘5", "⌘6"])
        let desk = Desk(engine())
        defer { desk.close() }
        let before = try desk.picture()
        XCTAssertGreaterThan(before.count(0x222427, in: CGRect(x: 4, y: zones.status + 5, width: 70, height: 40)), 1_500, "Service is the one that is open")  // Songs (⌘2), Layouts (⌘4) and Screens (⌘5) open their pages: SongsPageTests, LayoutsPageTests, ScreensPageTests
        for n in [2, 5] { try desk.click(40, zones.status + 5 + 20 + CGFloat(n) * 41) }
        let after = try desk.picture()
        for x in stride(from: CGFloat(2), to: 1280, by: 13) {
            for y in stride(from: zones.status + 2, to: 800, by: 7) { XCTAssertTrue(near(before[x, y], after[x, y]), "\(x), \(y)") }
        }
    }

    // MARK: UI-07

    func test_ui_07_what_is_past_is_known() throws {
        let state = try decoded(running), items = state.service.items
        XCTAssertEqual(items.map(state.isPast), [true, true, false])
        XCTAssertFalse(state.isPast(items[2], 0))
        XCTAssertTrue(state.isPast(items[1], 1), "every slide of an item that is past")
        let third = try decoded(changed(["live": place("song1", 2)]))
        XCTAssertEqual((0..<4).map { third.isPast(items[2], $0) }, [true, true, false, false])
        XCTAssertEqual(try decoded(changed(["live": NSNull()])).service.items.map(try decoded(changed(["live": NSNull()])).isPast), [false, false, false])
        XCTAssertTrue(try decoded(changed(["black": true])).isPast(items[1]), "the place stays after a power cut")
    }

    func test_ui_07_an_item_says_its_key_and_its_slides() throws {
        let items = try decoded(running).service.items
        XCTAssertEqual(items.map(Words.itemLine), ["0 slides", "2 slides", "G · 4 slides"])
    }

    /// Past is darker, not gone: its words stay readable (UI-15), only what lies behind them steps back.
    func test_ui_07_what_is_past_is_dim_and_the_live_item_shows_how_far_it_is() throws {
        let seen = try picture(of: engine(try changed(["live": place("song1", 1), "next": place("song1", 2)])))
        let welcome = zones.status + 24 + 22, song = welcome + 49, right = zones.rail + zones.service - 3
        XCTAssertTrue(near(seen[right, welcome + 24], bg), "past")
        XCTAssertTrue(near(seen[right, song + 8], surf), "live")
        let words = CGRect(x: zones.rail + 40, y: welcome, width: 120, height: 48)
        XCTAssertEqual(seen.count(0xD8DADC, in: words), 0, "no bright words in what is past")
        XCTAssertGreaterThan(seen.count(0x8A8E93, in: words), 5, "and yet words")
        // 2 of 4: half of the strip under it.
        let strip = CGRect(x: zones.rail + 5, y: song + 46, width: zones.service - 6, height: 1)
        XCTAssertEqual(CGFloat(seen.count(green, in: strip)), zones.service / 2, accuracy: 8)
    }

    func test_ui_08_the_slides_that_are_past_are_dim() throws {
        let engine = engine(try changed(["live": place("song1", 2), "next": place("song1", 3)]))
        let desk = Desk(engine)
        defer { desk.close() }
        let seen = try desk.picture()
        let under = { (n: Int) in let (x, y) = desk.cell(n); return seen[x + 90, y - 20] }
        XCTAssertTrue(near(under(1), bg))
        XCTAssertTrue(near(under(2), bg))
        XCTAssertTrue(near(under(3), surf), "live")
        XCTAssertTrue(near(under(4), surf), "to come")
    }

    /// A long service: the live item is in view without scrolling by hand, and again after every Go.
    func test_ui_07_the_live_item_stays_in_view() throws {
        let engine = engine(try long(2, 0)), desk = Desk(engine)
        defer { desk.close() }
        let edge = CGRect(x: zones.rail + 1, y: list.minY, width: 3, height: list.height)
        XCTAssertGreaterThan(try desk.picture().count(green, in: edge), 100)
        engine.receive(try long(36, 0))
        desk.wait()
        XCTAssertGreaterThan(try desk.picture().count(green, in: edge), 100)
    }

    func test_ui_07_go_to_live_brings_the_live_item_back_in_the_list() throws {
        let ui = UIState(), engine = engine(try long(2, 0)), desk = Desk(engine, ui)
        defer { desk.close() }
        ui.look(at: "s3", in: try XCTUnwrap(engine.state))
        engine.receive(try long(36, 0))
        desk.wait()
        let edge = CGRect(x: zones.rail + 1, y: list.minY, width: 3, height: list.height)
        XCTAssertEqual(try desk.picture().count(green, in: edge), 0, "the list stays where the user looks")
        ui.goToLive()
        desk.wait()
        XCTAssertGreaterThan(try desk.picture().count(green, in: edge), 100)
    }

    // MARK: UI-08

    func test_ui_08_the_live_slide_stays_in_view() throws {
        let engine = engine(try long(0, 40)), desk = Desk(engine)
        defer { desk.close() }
        XCTAssertGreaterThan(try desk.picture().count(green, in: middle), 300, "at the start")
        for (item, index) in [(0, 58), (0, 3), (7, 55)] {
            engine.receive(try long(item, index))
            desk.wait()
            XCTAssertGreaterThan(try desk.picture().count(green, in: middle), 300, "\(item), \(index)")
        }
    }

    /// Choosing an item only looks at it: nothing goes to the screens.
    func test_ui_08_another_item_can_be_looked_at_while_the_service_runs() throws {
        let ui = UIState(), state = try decoded(running)
        XCTAssertEqual(ui.shown(state)?.id, "song1")
        XCTAssertFalse(ui.isAway(state))
        ui.look(at: "welcome", in: state)
        XCTAssertEqual(ui.shown(state)?.id, "welcome")
        XCTAssertTrue(ui.isAway(state), "so *Go to live* shows")
        let go = try decoded(changed(["live": place("song1", 1)]))
        ui.follow(from: state, to: go)
        XCTAssertEqual(ui.shown(go)?.id, "welcome", "a Go does not take it away from the user")
        ui.goToLive()
        XCTAssertEqual(ui.shown(go)?.id, "song1")

        // What is looked at goes live: from there the middle follows again.
        ui.look(at: "welcome", in: go)
        let welcome = try decoded(changed(["live": place("welcome", 1), "next": place("song1", 0)]))
        ui.follow(from: go, to: welcome)
        ui.follow(from: welcome, to: state)
        XCTAssertEqual(ui.shown(state)?.id, "song1")

        // A click on the live item itself, an item that is gone, another service.
        ui.look(at: "welcome", in: state)
        ui.look(at: "song1", in: state)
        XCTAssertFalse(ui.isAway(state))
        ui.follow(from: state, to: welcome)
        XCTAssertEqual(ui.shown(welcome)?.id, "welcome", "it follows")
        ui.look(at: "song1", in: welcome)
        let other = try decoded(changed(["service": ["id": "evening", "name": "Evening", "look": "", "items": [
            ["id": "a", "kind": "slides", "title": "A", "slides": [["label": NSNull(), "text": "x"]]], ["id": "song1", "kind": "slides", "title": "B", "slides": []]]] as [String: Any],
            "live": NSNull(), "next": place("a", 0)]))
        ui.follow(from: welcome, to: other)
        XCTAssertEqual(ui.shown(other)?.id, "a")
    }

    func test_ui_08_before_the_first_go_and_after_a_power_cut_there_is_no_live_to_go_to() throws {
        for keys in [["live": NSNull(), "next": place("welcome", 0)], ["black": true]] as [[String: Any]] {
            let ui = UIState(), state = try decoded(try changed(keys))
            let away = try XCTUnwrap(state.service.items.last { $0.id != ui.shown(state)?.id })
            ui.look(at: away.id, in: state)
            XCTAssertEqual(ui.shown(state)?.id, away.id)
            XCTAssertFalse(ui.isAway(state), "\(keys)")
        }
    }

    /// What is chosen with *Prepare* goes when another item is looked at: Enter only brings what is in view (UI-09).
    func test_ui_09_looking_at_another_item_forgets_the_choice() throws {
        let ui = UIState(), state = try decoded(running)
        ui.prepare = true
        ui.look(at: "welcome", in: state)
        _ = ui.click("welcome", 1)
        ui.follow(from: state, to: try decoded(changed(["live": place("song1", 1)])))
        XCTAssertNotNil(ui.chosen, "a Go elsewhere leaves it")
        ui.goToLive()
        XCTAssertNil(ui.chosen)
        _ = ui.click("song1", 1)
        ui.look(at: "welcome", in: state)
        XCTAssertNil(ui.chosen)
    }

    func test_ui_07_08_by_click_an_item_is_chosen_and_go_to_live_comes_back() throws {
        let ui = UIState(), desk = Desk(engine(), ui)
        defer { desk.close() }
        XCTAssertEqual(try desk.picture().count(blue, in: list), 0, "the live item is green, not blue too")
        try desk.click(zones.rail + 100, zones.status + 24 + 22 + 24)
        let away = try desk.picture()
        XCTAssertEqual(ui.looking, "welcome")
        XCTAssertGreaterThan(away.count(blue, in: list), 300, "a blue edge around the chosen one")
        XCTAssertGreaterThan(away.count(green, in: list), 50, "the live one keeps its green")
        XCTAssertEqual(away.count(green, in: middle), 0, "nothing in the middle is live")
        try desk.click(1280 - zones.screens - 1 - 34, zones.status + 1 + 11)
        XCTAssertNil(ui.looking, "Go to live, at the right above the slides")
        XCTAssertGreaterThan(try desk.picture().count(green, in: middle), 300)
    }

    /// LIV-02's keys, on the cell they bring (UI-12). Intro, Ending and Other have none.
    func test_ui_08_a_cell_shows_its_key() {
        XCTAssertEqual(["V1", "V12", "C", "C2", "B", "P", "T"].map(Words.partKey), ["V 1", "V 12", "C", "C 2", "B", "P", "T"])
        XCTAssertEqual([nil, "I", "E", "O2"].map(Words.partKey), [nil, nil, nil, nil])
    }

    // MARK: UI-10

    func test_ui_10_go_says_where_it_goes_when_that_is_another_item() throws {
        func line(_ keys: [String: Any]) throws -> String? { try decoded(try changed(keys)).goLine }
        XCTAssertEqual(try line([:]), "Next: C Sing, for the night is behind us")
        XCTAssertEqual(try line(["live": place("welcome", 1), "next": place("song1", 0)]), "Next: Morning Over Water · V1 The morning comes over the water")
        XCTAssertEqual(try line(["live": NSNull(), "next": place("welcome", 0)]), "Next: Welcome · Good morning")
        XCTAssertEqual(try line(["next": NSNull(), "why": "This is the last slide of the service."]), "This is the last slide of the service.")
        XCTAssertNil(try line(["next": place("gone", 0)]))
    }

    func test_ui_10_a_part_beside_the_arrangement_is_named_with_its_first_words() throws {
        let state = try decoded(changed(["live": place("song1", 0, aside: "B")]))
        XCTAssertEqual(state.now, EngineState.Words(place: "Morning Over Water", label: "B", first: "Hold on, hold on"))
    }

    // MARK: UI-05

    func test_ui_05_the_leading_screen_is_first_whatever_its_name() throws {
        let empty = ["slide": NSNull()]
        let state = try decoded(changed(["leading": "main", "screens": ["altar": empty, "main": empty, "room": empty] as [String: Any]]))
        XCTAssertEqual(state.orderedScreens.map(\.name), ["main", "altar", "room"])
    }

    func test_ui_05_the_status_bar_says_whether_the_service_is_saved() throws {
        let amber: UInt32 = 0xF5A524, bar = CGRect(x: 0, y: 0, width: 500, height: zones.status)
        XCTAssertEqual(try picture(of: engine()).count(amber, in: bar), 0)
        XCTAssertGreaterThan(try picture(of: engine(try changed(["saved": false]))).count(amber, in: bar), 15)
        XCTAssertEqual([true, false, nil].map(Words.saved), ["Saved", "Not saved", nil])
    }
}
