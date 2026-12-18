import XCTest
@testable import CMVERSE

/// Editing the service from the app: the kinds (SVC-01), adding (SVC-13), moving and removing (SVC-14), also while live
/// (SVC-03). Where an item lands is worked out here; that the engine does it is the engine's tests.
@MainActor final class EditTests: XCTestCase {
    private func place(_ item: String, _ index: Int) -> [String: Any] { ["item": item, "index": index, "aside": NSNull()] }

    /// `running` with these items, in this order, and `live` where it is.
    private func with(_ ids: [String], live: [String: Any]? = nil) throws -> EngineState {
        let all = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(running.utf8)) as? [String: Any])
        let items = try XCTUnwrap((all["service"] as? [String: Any])?["items"] as? [[String: Any]])
        let extra: [String: [String: Any]] = ["x": ["id": "x", "kind": "blank", "title": "Blessing", "slides": [["label": NSNull(), "text": ""]]]]
        let ordered = ids.compactMap { id in items.first { $0["id"] as? String == id } ?? extra[id] }
        return try decoded(changed(["service": ["id": "sunday", "name": "Sunday", "look": "service", "items": ordered] as [String: Any],
                                    "live": live ?? place("song1", 0)]))
    }

    // MARK: SVC-01

    func test_svc_01_every_kind_has_its_tag_and_line() throws {
        let kinds: [[String: Any]] = [
            ["id": "m", "kind": "media", "title": "Testimony", "slides": []],
            ["id": "c", "kind": "countdown", "title": "Countdown", "slides": []],
            ["id": "b", "kind": "blank", "title": "Blessing", "slides": [["label": NSNull(), "text": ""]]],
            ["id": "e", "kind": "blank", "title": "", "slides": [["label": NSNull(), "text": ""]]],
        ]
        let state = try decoded(changed(["service": ["id": "s", "name": "S", "look": "", "items": kinds] as [String: Any],
                                         "live": NSNull(), "next": NSNull()]))
        let items = state.service.items
        XCTAssertEqual(items.map { Words.kindTag($0.kind) }, ["MED", "CNT", "BLK", "BLK"])
        XCTAssertEqual(items.map(Words.itemLine), [Words.notBuilt, Words.notBuilt, Words.backgroundOnly, Words.backgroundOnly])
        XCTAssertEqual(items.map(Words.itemTitle), ["Testimony", "Countdown", "Blessing", Words.blank])
    }

    func test_svc_01_the_library_songs_are_read() throws {
        let songs: [[String: Any]] = [["id": "morning", "title": "Morning Over Water", "key": "G"], ["id": "b", "title": "Be Still", "key": NSNull()]]
        let state = try decoded(changed(["songs": songs]))
        XCTAssertEqual(state.songs, [EngineState.Song(id: "morning", title: "Morning Over Water", key: "G"),
                                     EngineState.Song(id: "b", title: "Be Still", key: nil)])
        XCTAssertNil(try decoded(running).songs, "an engine from before songs is still read")
    }

    // MARK: SVC-13

    func test_svc_13_an_item_lands_below_the_one_named_else_at_the_end() throws {
        let state = try decoded(running)
        XCTAssertEqual(state.adding(.blank, below: "welcome", id: "n1"), .add(id: "n1", .blank, after: "welcome"))
        XCTAssertEqual(state.adding(.heading("Prayer"), below: nil, id: "n2"), .add(id: "n2", .heading("Prayer"), after: "song1"))
        let empty = try decoded(changed(["service": ["id": "s", "name": "S", "look": "", "items": []] as [String: Any],
                                         "live": NSNull(), "next": NSNull()]))
        XCTAssertEqual(empty.adding(.song("morning"), below: nil, id: "n3"), .add(id: "n3", .song("morning"), after: nil))
    }

    func test_svc_13_a_new_id_is_one_the_service_does_not_have() throws {
        let state = try decoded(running)
        let ids = (0..<50).map { _ in state.newID() }
        XCTAssertEqual(Set(ids).count, 50)
        XCTAssertTrue(ids.allSatisfy { id in !state.service.items.contains { $0.id == id } && !id.isEmpty })
    }

    // MARK: SVC-14

    func test_svc_14_one_place_up_or_down() throws {
        let state = try decoded(running)   // h1, welcome, song1
        XCTAssertEqual(state.moved("welcome", by: -1), .move(item: "welcome", after: nil))
        XCTAssertEqual(state.moved("song1", by: -1), .move(item: "song1", after: "h1"))
        XCTAssertEqual(state.moved("h1", by: 1), .move(item: "h1", after: "welcome"))
        XCTAssertNil(state.moved("h1", by: -1), "the first goes no higher")
        XCTAssertNil(state.moved("song1", by: 1), "the last goes no lower")
        XCTAssertNil(state.moved("gone", by: 1))
    }

    func test_svc_14_a_drop_puts_the_item_at_the_place_of_the_row_it_lands_on() throws {
        let state = try with(["h1", "welcome", "song1", "x"])
        XCTAssertEqual(state.dropped("h1", on: "song1"), .move(item: "h1", after: "song1"), "down: after it")
        XCTAssertEqual(state.dropped("x", on: "welcome"), .move(item: "x", after: "h1"), "up: before it")
        XCTAssertEqual(state.dropped("song1", on: "h1"), .move(item: "song1", after: nil), "up to the top")
        XCTAssertNil(state.dropped("song1", on: "song1"))
        XCTAssertNil(state.dropped("gone", on: "h1"))
    }

    /// SVC-03: the live item stays; the engine says so too, this only keeps the operator from trying.
    func test_svc_14_the_live_items_remove_is_off_and_says_why() throws {
        let state = try decoded(running)
        let items = state.service.items
        XCTAssertEqual(items.map(state.removeOff), [nil, nil, Words.liveItemStays])
        XCTAssertEqual(Words.liveItemStays, "This item is live, so it cannot be removed.")
        let black = try decoded(changed(["black": true]))
        XCTAssertEqual(black.removeOff(items[2]), Words.liveItemStays, "also while the screens are black after a start")
    }

    // MARK: The commands

    /// The examples of the contract's table, in the same order.
    func test_svc_13_14_the_edits_are_those_of_the_contract() throws {
        let json = { (text: String) in try? JSONSerialization.jsonObject(with: Data(text.utf8)) as? NSDictionary }
        let contract = try String(contentsOf: repo.appendingPathComponent("subprojects/engine/INTERFACE.md"), encoding: .utf8)
        let rows = contract.components(separatedBy: "\n").filter { $0.hasPrefix("| `{") }.compactMap { $0.components(separatedBy: "`")[1] }
        let edits: [Command] = [.add(id: "x1", .heading("Prayer"), after: "song1"), .move(item: "song1", after: nil), .remove(item: "welcome")]
        XCTAssertEqual(rows.filter { $0.contains("\"add\"") || $0.contains("\"move\"") || $0.contains("\"remove\"") }.map(json), edits.map { json($0.text) })
        let items: [(EngineState.New, NSDictionary)] = [
            (.song("morning"), ["id": "i", "kind": "song", "song": "morning"]),
            (.heading("Prayer"), ["id": "i", "kind": "heading", "title": "Prayer"]),
            (.blank, ["id": "i", "kind": "blank", "title": ""]),
        ]
        for (new, want) in items {
            XCTAssertEqual(json(Command.add(id: "i", new, after: nil).text)?["item"] as? NSDictionary, want)
        }
    }

    // MARK: SVC-03 in the window's own state

    /// Prepare's choice is the operator's: an edit of another item does not take it away.
    func test_svc_03_an_edit_of_another_item_keeps_the_choice_of_prepare() throws {
        let ui = UIState()
        ui.prepare = true
        let before = try decoded(running)
        _ = ui.click("song1", 2)
        let moved = try with(["song1", "h1", "welcome"])
        ui.follow(from: before, to: moved)
        XCTAssertEqual(ui.chosen, EngineState.Place(item: "song1", index: 2, aside: nil))
        let added = try with(["song1", "h1", "welcome", "x"])
        ui.follow(from: moved, to: added)
        XCTAssertNotNil(ui.chosen)
        // Its own item changed: the choice goes, as before.
        var items = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(running.utf8)) as? [String: Any])
        var service = try XCTUnwrap(items["service"] as? [String: Any])
        service["items"] = [["id": "song1", "kind": "song", "title": "Other", "slides": [["label": "V1", "text": "a"]]]]
        items["service"] = service
        let other = try decoded(String(decoding: try JSONSerialization.data(withJSONObject: items), as: UTF8.self))
        ui.follow(from: added, to: other)
        XCTAssertNil(ui.chosen)
    }
}
