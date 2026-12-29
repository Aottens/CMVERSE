import XCTest
@testable import CMVERSE

/// What the window shows of the daemon's state (UI-05), as words and marks.
final class StateTests: XCTestCase {
    /// The example in the contract itself, so that a change there is seen here.
    func test_ui_05_the_contracts_example_is_read() throws {
        let contract = try String(contentsOf: repo.appendingPathComponent("subprojects/engine/INTERFACE.md"), encoding: .utf8)
        let blocks = contract.components(separatedBy: "```json\n").dropFirst().compactMap { $0.components(separatedBy: "```").first }
        // `, …}` says that a box has more keys; the whole layer is an example of its own.
        let state = try decoded(try XCTUnwrap(blocks.first).replacingOccurrences(of: ", …}", with: "}"))
        XCTAssertEqual(state.service.name, "Sunday")
        XCTAssertEqual(state.live, EngineState.Place(item: "song1", index: 0, aside: nil))
        XCTAssertEqual(state.messages.count, 1)
        XCTAssertEqual(state.saved, true)
        XCTAssertEqual(state.service.items.map(\.key), [nil, "G"])
        XCTAssertEqual(state.orderedScreens.map(\.name), ["room"])
        let layer = try JSONDecoder().decode(EngineState.Picture.self, from: Data(try XCTUnwrap(blocks.first { $0.hasPrefix("{\"width\"") }).utf8))
        XCTAssertEqual(layer.boxes.map(\.text), ["The morning …"])
    }

    func test_ui_05_an_engine_without_a_service_is_read() throws {
        let state = try decoded(#"{"live":null,"messages":[],"next":null,"screens":{},"service":{"id":"","items":[],"look":"","name":""},"type":"state","v":1,"why":"The service has no slides."}"#)
        XCTAssertNil(state.shown)
        XCTAssertNil(state.now)
        XCTAssertNil(state.coming)
        XCTAssertEqual(state.why, "The service has no slides.")
    }

    /// INTERFACE.md: "skip what you do not know". A kind from a later daemon is a row like the others.
    func test_ui_05_what_a_later_engine_adds_is_skipped() throws {
        var service = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(running.utf8)) as? [String: Any])["service"] as? [String: Any] ?? [:]
        service["saved"] = true
        service["items"] = [["id": "v", "kind": "video", "title": "Testimony", "length": 222, "slides": []] as [String: Any]]
        let state = try decoded(changed(["service": service, "live": NSNull(), "next": NSNull(), "lights": ["room": "on"]]))
        XCTAssertEqual(state.service.items.map(\.kind), ["video"])
    }

    func test_ui_05_the_middle_shows_the_live_item_and_marks_live_and_next() throws {
        let state = try decoded(running)
        let item = try XCTUnwrap(state.shown)
        XCTAssertEqual(item.id, "song1")
        XCTAssertEqual(item.slides.indices.map { state.mark(item, $0) }, [.live, .next, nil, nil])
        XCTAssertEqual(state.progress(item), "1/4")
        XCTAssertNil(state.progress(state.service.items[1]))
        XCTAssertEqual(state.itemCount, 2, "a heading is not an item")
    }

    /// After a start the engine knows where the service was, and every screen is black: nothing is live then.
    func test_eng_08_with_the_screens_black_nothing_is_marked_live_and_the_place_stays() throws {
        let state = try decoded(try changed(["black": true])), song = try XCTUnwrap(state.shown)
        XCTAssertEqual(song.id, "song1", "the middle still shows where the service was")
        XCTAssertTrue(state.isBlack)
        XCTAssertNil(state.mark(song, 0))
        XCTAssertEqual(state.mark(song, 1), .next)
        XCTAssertNotEqual(state.stand(song), .live)
        XCTAssertNotNil(state.now)
        XCTAssertFalse(try decoded(running).isBlack, "an engine that does not say it")
        XCTAssertEqual(try decoded(try changed(["black": false])).mark(song, 0), .live)
    }

    func test_ui_05_before_the_first_go_the_middle_shows_what_go_brings() throws {
        let state = try decoded(changed(["live": NSNull(), "next": ["item": "welcome", "index": 0, "aside": NSNull()] as [String: Any], "screens": [:] as [String: Any]]))
        XCTAssertEqual(state.shown?.id, "welcome")
        XCTAssertNil(state.now)
        XCTAssertEqual(state.coming, EngineState.Words(place: "Welcome · 1 of 2", label: nil, first: "Good morning"))
    }

    func test_ui_05_the_go_block_says_what_is_on_and_what_comes() throws {
        let state = try decoded(running)
        XCTAssertEqual(state.now, EngineState.Words(place: "Morning Over Water · 1 of 4", label: "V1", first: "The morning comes over the water"))
        XCTAssertEqual(state.coming, EngineState.Words(place: "Morning Over Water · 2 of 4", label: "C", first: "Sing, for the night is behind us"))
    }

    /// Every part a key can reach: also what the arrangement leaves out (LIV-02).
    func test_liv_02_the_parts_of_the_live_song_are_known() throws {
        XCTAssertEqual(try decoded(running).liveParts, ["V1", "C", "V2", "C", "B"])
        XCTAssertEqual(try decoded(changed(["live": NSNull()])).liveParts, [])
        XCTAssertEqual(try decoded(changed(["live": ["item": "welcome", "index": 0, "aside": NSNull()] as [String: Any]])).liveParts, [])
    }

    /// A part the arrangement leaves out: `index` is where Go goes on from, not what is on (INTERFACE.md).
    func test_ui_05_a_part_beside_the_arrangement_marks_no_slide_as_live() throws {
        let state = try decoded(changed(["live": ["item": "song1", "index": 0, "aside": "B"] as [String: Any]]))
        let item = try XCTUnwrap(state.shown)
        XCTAssertEqual(item.slides.indices.map { state.mark(item, $0) }, [nil, .next, nil, nil])
        XCTAssertEqual(state.now, EngineState.Words(place: "Morning Over Water", label: "B", first: "Hold on, hold on"))
        XCTAssertEqual(state.progress(item), "B")
        XCTAssertEqual(state.stand(item), .live, "the item is live all the same")
    }

    /// The daemon's places are never trusted to be inside what it sent.
    func test_ui_05_a_place_that_is_not_in_the_service_shows_nothing_and_does_not_stop_the_app() throws {
        for place in [["item": "song1", "index": 9, "aside": NSNull()], ["item": "gone", "index": 0, "aside": NSNull()]] as [[String: Any]] {
            let state = try decoded(changed(["live": place, "next": place]))
            XCTAssertNil(state.now)
            XCTAssertNil(state.coming)
        }
    }

    func test_ui_05_the_room_is_the_first_screen_and_a_screen_that_cannot_be_drawn_stays_in_the_list() throws {
        let state = try decoded(changed(["screens": ["stream": ["slide": NSNull()], "altar": NSNull(), "room": ["slide": NSNull()]] as [String: Any]]))
        XCTAssertEqual(state.orderedScreens.map(\.name), ["room", "altar", "stream"])
        XCTAssertEqual(state.orderedScreens.map { $0.scene == nil }, [false, true, false])
    }

    /// LAY-08: a stage layout with a box of every content kind, a zone, and type this app does not model.
    static let singers: [String: Any] = [
        "id": "singers", "name": "Singers", "width": 5760, "height": 1080, "safe": 0.05, "stage": true,
        "zones": [["name": "Centre", "x": 1920, "y": 0, "w": 1920, "h": 1080]],
        "boxes": [
            ["x": 100, "y": 50, "w": 1720, "h": 600, "content": "slide", "zone": "Centre", "languages": "line_by_line",
             "style": ["size": 90, "smallest": 43.2, "color": [255, 255, 255, 255]],
             "chords": ["weight": 700, "size": 54, "color": [255, 214, 0, 255]]] as [String: Any],
            ["x": 0, "y": 700, "w": 900, "h": 300, "content": "next_slide"] as [String: Any],
            ["x": 1000, "y": 700, "w": 400, "h": 100, "content": ["text": "Welcome"]] as [String: Any],
            ["x": 1500, "y": 700, "w": 100, "h": 100, "content": ["shape": [10, 20, 30, 255]], "radius": 8] as [String: Any],
        ],
    ]

    func test_lay_08_the_state_brings_every_layout_whole() throws {
        let plain: [String: Any] = ["id": "full", "name": "Full text", "width": 1920, "height": 1080,
                                    "boxes": [["x": 160, "y": 140, "w": 1600, "h": 800, "content": "slide"] as [String: Any]]]
        let state = try decoded(changed(["layouts": [plain, Self.singers]]))
        XCTAssertEqual(state.layouts.map(\.id), ["full", "singers"])
        XCTAssertEqual(state.layouts.map(\.stage), [false, true], "left out is not a stage layout")
        let singers = state.layouts[1]
        XCTAssertEqual(singers.name, "Singers")
        XCTAssertEqual([singers.width, singers.height], [5760, 1080])
        XCTAssertEqual(singers.zones, [EngineState.Zone(name: "Centre", x: 1920, y: 0, w: 1920, h: 1080)])
        XCTAssertEqual(singers.boxes.map(\.content), ["slide", "next_slide", "text", "shape"])
        XCTAssertEqual(singers.boxes.map(\.zone), ["Centre", nil, nil, nil])
        XCTAssertEqual(singers.boxes[0].rect, EngineState.Rect(x: 100, y: 50, w: 1720, h: 600))
    }

    func test_lay_08_an_engine_without_layouts_is_read() throws {
        XCTAssertEqual(try decoded(running).layouts, [])
    }

    /// The editor sends a layout back whole: what this app does not model yet (type, chords, languages) is kept.
    func test_lay_08_a_layout_is_sent_back_whole_and_removed_by_its_id() throws {
        let state = try decoded(changed(["layouts": [Self.singers]]))
        let layout = try XCTUnwrap(state.layouts.first)
        let sent = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(Command.layout(layout).text.utf8)) as? NSDictionary)
        XCTAssertEqual(sent["cmd"] as? String, "layout")
        XCTAssertEqual(sent["v"] as? Int, 1)
        XCTAssertEqual(sent["layout"] as? NSDictionary, Self.singers as NSDictionary)
        let removed = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(Command.removeLayout("singers").text.utf8)) as? NSDictionary)
        XCTAssertEqual(removed, ["v": 1, "cmd": "remove_layout", "layout": "singers"] as NSDictionary)
    }

    /// OUT-09: what the lock refuses is off, as the routes editor is.
    func test_out_09_saving_a_layout_is_off_while_locked() throws {
        XCTAssertNil(try decoded(changed(["locked": false])).layoutsOff)
        XCTAssertEqual(try decoded(changed(["locked": true])).layoutsOff, Words.lockedLayouts)
        XCTAssertNotNil(try decoded(changed(["locked": true])).layoutsOff)
    }

    /// LIV-09: the live slide was edited away: `index` is where Go goes on from, not what is on (INTERFACE.md).
    func test_liv_09_a_live_slide_that_is_gone_marks_no_slide_as_live() throws {
        let state = try decoded(changed(["live": ["item": "song1", "index": 1, "aside": NSNull(), "gone": true] as [String: Any]]))
        let item = try XCTUnwrap(state.shown)
        XCTAssertEqual(item.slides.indices.map { state.mark(item, $0) }, [nil, .next, nil, nil])
        XCTAssertEqual(state.stand(item), .live, "the item is live all the same")
        XCTAssertEqual(state.now, EngineState.Words(place: "Morning Over Water", label: nil, first: ""))
        XCTAssertNil(state.progress(item))
    }

    /// LIV-02: a part beside the arrangement in two slides: `piece` says which one is on and which comes, and neither is in the line.
    func test_liv_02_the_second_slide_of_a_part_beside_the_arrangement_has_its_own_words() throws {
        var service = try XCTUnwrap(try JSONSerialization.jsonObject(with: Data(running.utf8)) as? [String: Any])["service"] as? [String: Any]
        var items = try XCTUnwrap(service?["items"] as? [[String: Any]])
        let at = try XCTUnwrap(items.firstIndex { $0["id"] as? String == "song1" })
        items[at]["aside"] = [["label": "B", "text": "Hold on"], ["label": "B", "text": "stay on"]]
        service?["items"] = items
        let state = try decoded(changed(["service": try XCTUnwrap(service),
                                         "live": ["item": "song1", "index": 0, "aside": "B"] as [String: Any],
                                         "next": ["item": "song1", "index": 0, "aside": "B", "piece": 1] as [String: Any]]))
        let item = try XCTUnwrap(state.shown)
        XCTAssertEqual(state.now?.first, "Hold on")
        XCTAssertEqual(state.coming?.first, "stay on")
        XCTAssertEqual(item.slides.indices.map { state.mark(item, $0) }, [nil, nil, nil, nil])
        XCTAssertEqual(state.goLine, "Next: B stay on")
    }
}
