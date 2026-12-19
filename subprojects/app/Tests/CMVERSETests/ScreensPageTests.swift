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

    private func output(_ name: String, _ display: String?, _ screens: [String], _ state: String, _ why: String? = nil) -> [String: Any] {
        ["name": name, "display": display ?? NSNull(), "screens": screens, "state": state, "why": why ?? NSNull()]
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
}
