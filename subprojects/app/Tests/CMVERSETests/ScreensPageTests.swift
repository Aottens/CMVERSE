import XCTest
@testable import CMVERSE

/// OUT-02, OUT-09: the Screens page (the rail's Screens, ⌘5) and the state of each output, as words, marks and colours.
@MainActor final class ScreensPageTests: XCTestCase {
    private let ownID = "0610-a044-00000000-2", projectorID = "0610-a050-00000001-1"
    private var own: [String: Any] {
        ["display": ownID, "name": "Built-in", "width": 1512, "height": 982, "rate": 120, "main": true, "mirrors": NSNull()]
    }
    private var projector: [String: Any] {
        ["display": projectorID, "name": "Projector", "width": 1920, "height": 1080, "rate": 59.94, "main": false, "mirrors": NSNull()]
    }
    private let copy: [String: Any] = ["display": "0610-a050-00000002-3", "name": "Copy", "width": 1920, "height": 1080, "rate": 60,
                                       "main": false, "mirrors": "Built-in"]

    private func output(_ name: String, _ display: String?, _ screens: [String], _ state: String, _ why: String? = nil,
                        test: Bool? = nil) -> [String: Any] {
        var o: [String: Any] = ["name": name, "display": display ?? NSNull(), "screens": screens, "state": state, "why": why ?? NSNull()]
        if let test { o["test"] = test }
        return o
    }

    func test_out_02_each_display_has_its_number_size_rate_and_what_it_carries() throws {
        let state = try decoded(changed(["displays": [own, projector, copy], "outputs": [output("", projectorID, ["room"], "on")]]))
        let rows = state.displayRows
        XCTAssertEqual(rows.map(\.number), [1, 2, 3])
        XCTAssertEqual(rows.map(\.name), ["Built-in", "Projector", "Copy"])
        XCTAssertEqual(Words.size(1920, 1080, 59.94), "1920 × 1080 · 59.94 Hz")
        XCTAssertEqual(Words.size(1512, 982, 120), "1512 × 982 · 120 Hz")
        XCTAssertEqual(rows.map(\.size), [Words.size(1512, 982, 120), Words.size(1920, 1080, 59.94), Words.size(1920, 1080, 60)])
        XCTAssertEqual(rows[0].note, Words.operatorsDisplay)
        XCTAssertFalse(rows[0].isProblem)
        XCTAssertEqual(rows.map(\.output), [nil, Words.outputName(""), nil])
        XCTAssertEqual(rows[2].note, Words.mirrors("Built-in"))
        XCTAssertTrue(rows[2].isProblem)
        XCTAssertEqual(try decoded(running).displayRows, [], "an engine that tells no displays")
    }

    func test_out_09_each_output_says_its_state_by_word_and_why() throws {
        let why = "The display “Projector” is gone. The output “Wall” waits until it is back."
        let state = try decoded(changed(["displays": [own, projector], "outputs": [
            output("Wall", projectorID, ["room", "stream"], "gone", why),
            output("Stage", "0610-a050-00000009-1", ["stage"], "waiting", "The output “Stage” waits for its display."),
            output("Side", ownID, ["room"], "on"),
            output("Later", nil, ["room"], "dimmed", "A state of a later engine.")]]))
        let rows = state.outputRows
        XCTAssertEqual(rows.map(\.name), ["Wall", "Stage", "Side", "Later"])
        XCTAssertEqual(rows.map(\.standing), [.gone, .waiting, .on, .waiting], "a state it does not know is waiting")
        XCTAssertEqual(rows.map(\.word), [Words.gone, Words.waiting, Words.on, Words.waiting])
        XCTAssertEqual(rows[0].why, why)
        XCTAssertNil(rows[2].why)
        XCTAssertEqual(rows.map(\.display), ["Projector", Words.notThere, "Built-in", Words.notThere])
        XCTAssertEqual(Words.outputName("Wall"), "Wall")
        XCTAssertNotEqual(Words.outputName(""), "", "the output of the leading screen has a name on the page")
        // UI-11: a preview says the state of its output, the worst when several carry it; nothing when none does.
        XCTAssertEqual(state.outputSays("room").standing, .gone)
        XCTAssertEqual(state.outputSays("stage").word, Words.waiting)
        XCTAssertEqual(state.outputSays("lobby").word, Words.noOutput)
        XCTAssertNil(state.outputSays("lobby").standing)
    }

    /// OUT-13: the routes as the engine has them, parts and places in full; an older engine sends none.
    func test_out_13_the_state_has_the_routes_of_this_computer() throws {
        let routes: [[String: Any]] = [["name": "Wall", "display": projectorID, "width": 3840, "height": 1080, "routes": [
            ["screen": "room", "part": NSNull(), "place": ["x": 0, "y": 0, "w": 1920, "h": 1080]],
            ["screen": "stage", "part": ["x": 0.5, "y": 0, "w": 0.5, "h": 1], "place": NSNull()]]]]
        let state = try decoded(changed(["routes": routes]))
        XCTAssertEqual(state.routes, [EngineState.RouteOutput(name: "Wall", display: projectorID, width: 3840, height: 1080, routes: [
            EngineState.Route(screen: "room", part: nil, place: EngineState.Rect(x: 0, y: 0, w: 1920, h: 1080)),
            EngineState.Route(screen: "stage", part: EngineState.Rect(x: 0.5, y: 0, w: 0.5, h: 1), place: nil)])])
        XCTAssertNil(try decoded(running).routes)
        // What the command sends is what the state had: null for a whole screen or a whole output.
        let sent = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(Command.routes(state.routes ?? []).text.utf8)) as? NSDictionary)
        XCTAssertEqual(sent["outputs"] as? NSArray, routes as NSArray)
    }

    /// OUT-09: the lock is the engine's, so every app shows the same; its switch asks for the other way. An older engine has none.
    func test_out_09_the_lock_is_the_engines() throws {
        let locked = try decoded(changed(["locked": true]))
        XCTAssertTrue(locked.isLocked)
        XCTAssertEqual(locked.lockSwitch, .lock(false))
        let open = try decoded(changed(["locked": false]))
        XCTAssertFalse(open.isLocked)
        XCTAssertEqual(open.lockSwitch, .lock(true))
        XCTAssertFalse(try decoded(running).isLocked)
    }

    // MARK: OUT-13, the editor

    private typealias RO = EngineState.RouteOutput
    private typealias R = EngineState.Route
    private typealias Rc = EngineState.Rect
    private let side: [String: Any] = ["display": "0610-a050-00000003-1", "name": "Side", "width": 1280, "height": 720, "rate": 60,
                                       "main": false, "mirrors": NSNull()]
    private var wall: [String: Any] {
        ["name": "Wall", "display": projectorID, "width": 1920, "height": 1080,
         "routes": [["screen": "room", "part": NSNull(), "place": NSNull()]]]
    }
    private func editing(_ keys: [String: Any] = [:]) throws -> EngineState {
        var all: [String: Any] = ["displays": [own, projector, copy, side], "routes": [wall], "screen_names": ["lobby", "room", "stream"],
                                  "leading": "room"]
        all.merge(keys) { $1 }
        return try decoded(changed(all))
    }
    private func sent(_ command: Command?) -> [RO]? { if case .routes(let all)? = command { return all }; return nil }

    func test_out_13_an_output_is_made_on_a_free_display_with_its_size_and_the_leading_screen() throws {
        let state = try editing()
        // Not the operator's own display (OUT-03), not a mirror (OUT-02), not one that carries an output already.
        XCTAssertEqual(state.freeDisplays.map(\.name), ["Side"])
        let side = try XCTUnwrap(state.freeDisplays.first)
        XCTAssertEqual(sent(state.making(on: side)), (state.routes ?? []) + [
            RO(name: "Side", display: "0610-a050-00000003-1", width: 1280, height: 720, routes: [R(screen: "room", part: nil, place: nil)])])
        // A name that is there already gets a number.
        let taken = try editing(["routes": [["name": "Side", "display": projectorID, "width": 1920, "height": 1080, "routes": []]]])
        XCTAssertEqual(sent(taken.making(on: side))?.last?.name, "Side 2")
        // Before any look is live the screen names still come from the library; the leading one is the first route.
        XCTAssertEqual(try editing(["leading": NSNull()]).screenNames, ["lobby", "room", "stream"])
        XCTAssertEqual(sent(try editing(["leading": NSNull()]).making(on: side))?.last?.routes.first?.screen, "lobby")
    }

    func test_out_13_a_new_route_takes_the_whole_screen_to_the_whole_output() throws {
        let state = try editing()
        let routes = sent(state.addingRoute(to: "Wall"))?.first?.routes
        XCTAssertEqual(routes, [R(screen: "room", part: nil, place: nil), R(screen: "room", part: nil, place: nil)])
        XCTAssertNil(state.addingRoute(to: "Nowhere"))
    }

    func test_out_13_an_output_has_a_name_of_its_own() throws {
        let state = try editing(["routes": [wall, ["name": "Side", "display": "0610-a050-00000003-1", "width": 1280, "height": 720,
                                                   "routes": []]]])
        XCTAssertEqual(sent(state.renaming("Wall", to: "  Room wall "))?.map(\.name), ["Room wall", "Side"])
        XCTAssertNil(state.renaming("Wall", to: "  "), "a name is needed")
        XCTAssertNil(state.renaming("Wall", to: "Side"), "one name, one output")
        XCTAssertNil(state.renaming("Wall", to: "Wall"), "nothing changes")
    }

    func test_out_13_a_route_takes_a_part_in_fractions_to_a_place_in_pixels() throws {
        let state = try editing()
        let half = R(screen: "stream", part: Rc(x: 0.5, y: 0, w: 0.5, h: 1), place: Rc(x: 960, y: 0, w: 960, h: 1080))
        XCTAssertEqual(sent(state.changing("Wall", route: 0, to: half))?.first?.routes, [half])
        for wrong in [R(screen: "room", part: Rc(x: 0.5, y: 0, w: 0.6, h: 1), place: nil),
                      R(screen: "room", part: Rc(x: -0.1, y: 0, w: 0.5, h: 1), place: nil),
                      R(screen: "room", part: nil, place: Rc(x: 0, y: 0, w: 0, h: 1080)),
                      R(screen: "room", part: nil, place: Rc(x: 0, y: 0, w: .nan, h: 1080))] {
            XCTAssertNil(state.changing("Wall", route: 0, to: wrong), "\(wrong)")
        }
        XCTAssertNil(state.changing("Wall", route: 1, to: half), "no such route")
        XCTAssertEqual(sent(state.removingRoute("Wall", at: 0))?.first?.routes, [])
        XCTAssertNil(state.removingRoute("Wall", at: 3))
    }

    func test_out_13_without_any_route_the_default_is_back() throws {
        XCTAssertEqual(sent(try editing().removing("Wall")), [])
    }

    func test_out_09_the_editor_is_off_while_locked_and_says_why() throws {
        XCTAssertEqual(try editing(["locked": true]).routesOff, Words.locked)
        XCTAssertNil(try editing(["locked": false]).routesOff)
    }

    /// The rail's Screens shows the page in the middle; ⌘1's Service the slides again. Colours measured in the picture.
    func test_out_09_the_screens_page_shows_on_in_green_and_gone_in_amber() throws {
        let text = try changed(["displays": [own, projector], "outputs": [
            output("Wall", projectorID, ["room"], "gone", "The display “Projector” is gone. The output “Wall” waits until it is back."),
            output("Side", ownID, ["stream"], "on")]])
        let engine = EngineClient(port: 0)
        engine.receive(text)
        let zones = Zones(width: 1280)
        let left = zones.rail + zones.service + 2
        let middle = CGRect(x: left, y: zones.status + 1, width: 1280 - zones.screens - 1 - left, height: 800 - zones.status - zones.bottom - 2)
        for (day, green, amber) in [(false, 0x46A758, 0xF5A524), (true, 0x1F7A35, 0xB36B00)] as [(Bool, UInt32, UInt32)] {
            let ui = UIState()
            ui.page = .screens
            let page = try picture(of: engine, ui, day: day)
            XCTAssertGreaterThan(page.count(green, in: middle), 10, "On, day \(day)")
            XCTAssertGreaterThan(page.count(amber, in: middle), 10, "Gone, day \(day)")
            ui.page = .service
            XCTAssertEqual(try picture(of: engine, ui, day: day).count(amber, in: middle), 0, "the slides again, day \(day)")
        }
    }

    // MARK: OUT-02 Identify, OUT-08 the test picture

    /// The app marks an output in amber with *Test picture* as long as it is on, on the page and under each preview it
    /// carries; a state that is worse still says itself. An older engine says nothing of it.
    func test_out_08_an_output_with_the_test_picture_is_marked_in_amber() throws {
        let state = try decoded(changed(["displays": [own, projector], "outputs": [
            output("Wall", projectorID, ["room"], "on", test: true),
            output("Side", ownID, ["stream"], "on", test: false),
            output("Back", "0610-a050-00000009-1", ["stage", "room"], "gone", "Gone.", test: true),
            output("Old", ownID, ["lobby"], "on")]]))
        let rows = state.outputRows
        XCTAssertEqual(rows.map(\.standing), [.test, .on, .gone, .on])
        XCTAssertEqual(rows.map(\.word), [Words.testPicture, Words.on, Words.gone, Words.on])
        XCTAssertEqual(EngineState.word(.test), Words.testPicture)
        XCTAssertEqual(state.outputSays("stream").standing, .on)
        XCTAssertEqual(state.outputSays("room").standing, .gone, "gone is worse")
        let one = try decoded(changed(["outputs": [output("Wall", projectorID, ["room"], "on", test: true),
                                                   output("Side", ownID, ["room"], "waiting", "Waits.")]]))
        XCTAssertEqual(one.outputSays("room").standing, .waiting, "waiting is worse")
        let only = try decoded(changed(["outputs": [output("Wall", projectorID, ["room"], "on", test: true)]]))
        XCTAssertEqual(only.outputSays("room").word, Words.testPicture)
    }

    /// OUT-08, OUT-09: the switch asks for the other way; while locked it is off with the reason, on and off alike.
    func test_out_08_the_test_picture_is_switched_per_output_and_off_while_locked() throws {
        let state = try decoded(changed(["outputs": [output("Wall", projectorID, ["room"], "on", test: false),
                                                     output("", ownID, ["room"], "on", test: true)]]))
        XCTAssertEqual(state.testSwitch("Wall"), .test(output: "Wall", on: true))
        XCTAssertEqual(state.testSwitch(""), .test(output: "", on: false))
        XCTAssertNil(state.testOff)
        let locked = try decoded(changed(["locked": true, "outputs": [output("Wall", projectorID, ["room"], "on", test: true)]]))
        XCTAssertEqual(locked.testOff, Words.lockedTest)
        XCTAssertEqual(Command.test(output: "Wall", on: true).text.contains("\"cmd\":\"test\""), true)
    }

    /// OUT-02, OUT-09: *Identify* on each display; off while locked and for a mirror, which cannot be shown alone.
    func test_out_02_identify_is_per_display_and_off_while_locked_or_for_a_mirror() throws {
        let state = try decoded(changed(["displays": [own, projector, copy]]))
        let displays = try XCTUnwrap(state.displays)
        XCTAssertEqual(displays.map { state.identifyOff($0) }, [nil, nil, Words.identifyMirror])
        XCTAssertEqual(Command.identify(projectorID), .identify(projectorID))
        let locked = try decoded(changed(["displays": [own, projector, copy], "locked": true]))
        XCTAssertEqual(try XCTUnwrap(locked.displays).map { locked.identifyOff($0) },
                       [Words.lockedIdentify, Words.lockedIdentify, Words.lockedIdentify])
    }

    /// The page measured: an output that is on but shows the test picture is amber, not green.
    func test_out_08_the_screens_page_shows_the_test_picture_in_amber() throws {
        let text = try changed(["displays": [own, projector], "outputs": [output("Side", projectorID, ["room"], "on", test: true)]])
        let engine = EngineClient(port: 0)
        engine.receive(text)
        let zones = Zones(width: 1280)
        let left = zones.rail + zones.service + 2
        let middle = CGRect(x: left, y: zones.status + 1, width: 1280 - zones.screens - 1 - left, height: 800 - zones.status - zones.bottom - 2)
        for (day, green, amber) in [(false, 0x46A758, 0xF5A524), (true, 0x1F7A35, 0xB36B00)] as [(Bool, UInt32, UInt32)] {
            let ui = UIState()
            ui.page = .screens
            let page = try picture(of: engine, ui, day: day)
            XCTAssertGreaterThan(page.count(amber, in: middle), 10, "Test picture, day \(day)")
            XCTAssertEqual(page.count(green, in: middle), 0, "not On, day \(day)")
        }
    }

    /// FIX-16, measured: the words of a mirror are there whole, over as many lines as they need, and not cut off after one.
    func test_out_02_the_note_of_a_mirror_is_not_cut_off() throws {
        let mirror = copy.merging(["name": "Wide Hall 27", "width": 2560, "height": 1440]) { $1 }
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["displays": [own, mirror], "outputs": [Any]()]))
        let ui = UIState()
        ui.page = .screens
        let zones = Zones(width: 1280), left = Int(zones.rail + zones.service + 2), right = Int(1280 - zones.screens - 1)
        let page = try picture(of: engine, ui)
        // Letters this thin never reach the full amber, so any pixel with far more red than blue is one of theirs.
        let lines = (Int(zones.status) + 1..<400).filter { y in
            (left..<right).contains { x in
                let c = page[CGFloat(x), CGFloat(y)]
                return Int(c >> 16 & 0xFF) - Int(c & 0xFF) > 80
            }
        }
        // One line of this type is at most 14 high.
        XCTAssertGreaterThan(try XCTUnwrap(lines.last) - XCTUnwrap(lines.first), 20)
    }

    /// FIX-82: a help tag on the whole row took the place of the switch's in it, also when it was empty (UI-13).
    func test_out_09_the_test_pictures_switch_says_the_lock_in_its_help_tag_whatever_the_output_says() throws {
        let zones = Zones(width: 1280), left = zones.rail + zones.service + 2
        let middle = CGRect(x: left, y: zones.status + 1, width: 1280 - zones.screens - 1 - left, height: 200)
        let waits = "The output “Side” waits for its display."
        for (state, why) in [("on", nil), ("waiting", waits)] as [(String, String?)] {
            let engine = EngineClient(port: 0)
            engine.receive(try changed(["displays": [own, projector], "locked": true,
                                        "outputs": [output("Side", projectorID, ["room"], state, why, test: false)]]))
            let ui = UIState()
            ui.page = .screens
            let desk = Desk(engine, ui)
            defer { desk.close() }
            let tags = try desk.helpTags(in: middle)
            XCTAssertTrue(tags.contains(Words.lockedTest), "\(state): \(tags)")
            XCTAssertTrue(tags.contains(Words.lockedIdentify), "\(state): \(tags)")
            XCTAssertEqual(tags.contains(waits), why != nil, "the output's own reason, \(state): \(tags)")
        }
    }
}
