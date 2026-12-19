import XCTest
@testable import CMVERSE

/// LAY-05: the status bar names the live look; one click on another chooses it. (`LookTests` is the app's own look.)
final class LookChoiceTests: XCTestCase {
    private let two: [[String: Any]] = [["id": "sermon", "name": "Sermon"], ["id": "service", "name": "Service"]]

    func test_lay_05_the_status_bar_has_every_look_and_the_live_one_is_on() throws {
        let state = try decoded(changed(["look": "sermon", "looks": two]))
        let looks = try XCTUnwrap(state.looks)
        XCTAssertEqual(looks.map(\.name), ["Sermon", "Service"])
        XCTAssertEqual(looks.map(state.lookOn), [true, false])
    }

    func test_lay_05_a_click_on_another_look_asks_for_it_and_on_the_live_one_nothing() throws {
        let state = try decoded(changed(["look": "service", "looks": two]))
        let looks = try XCTUnwrap(state.looks)
        XCTAssertEqual(state.choosing(looks[0]), .look("sermon"))
        XCTAssertNil(state.choosing(looks[1]))
    }

    func test_lay_05_an_older_engine_has_no_looks() throws {
        let state = try decoded(running)
        XCTAssertNil(state.looks)
        XCTAssertNil(state.look)
    }

    func test_lay_05_the_command_is_the_contracts() throws {
        let sent = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(Command.look("sermon").text.utf8)) as? NSDictionary)
        XCTAssertEqual(sent, ["v": 1, "cmd": "look", "look": "sermon"] as NSDictionary)
    }
}
