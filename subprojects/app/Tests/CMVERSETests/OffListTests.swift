import AppKit
import XCTest
@testable import CMVERSE

/// A song off the list in the app (LIV-03): *Show now* on the *Songs* page, and a window that shows it while it is on.
@MainActor final class OffListTests: XCTestCase {
    private let song: [String: Any] = ["id": "off-list:harbour", "kind": "song", "title": "Harbour Light", "key": "D", "aside": [[String: Any]](),
                                       "slides": [["label": "V1", "text": "The harbour is waking"], ["label": "C", "text": "Light on the water"]]]

    /// The song is on its last slide, and Go returns to the second slide of song1.
    private func off(_ more: [String: Any] = [:]) throws -> EngineState {
        try decoded(text(more))
    }
    private func text(_ more: [String: Any] = [:]) throws -> String {
        let place = { (item: String, index: Int) -> [String: Any] in ["item": item, "index": index, "aside": NSNull()] }
        return try changed(["off_list": song, "live": place("off-list:harbour", 1), "next": place("song1", 1), "service_place": place("song1", 0)]
            .merging(more) { $1 })
    }

    func test_liv_03_the_middle_the_go_block_and_the_part_keys_are_the_songs() throws {
        let state = try off(), item = try XCTUnwrap(state.shown)
        XCTAssertEqual(item.title, "Harbour Light")
        XCTAssertEqual(state.mark(item, 1), .live)
        XCTAssertTrue(state.isPast(item, 0))
        XCTAssertFalse(state.isPast(item, 1))
        XCTAssertEqual(state.liveParts, ["V1", "C"])
        XCTAssertEqual(state.now, EngineState.Words(place: "Harbour Light · 2 of 2 · " + Words.notInService, label: "C", first: "Light on the water"))
        XCTAssertEqual(state.goLine, "Next: Morning Over Water · C Sing, for the night is behind us")
        XCTAssertTrue(state.isOffList(item))
        XCTAssertFalse(try decoded(running).isOffList(try XCTUnwrap(try decoded(running).shown)))
    }

    /// The place in the service stays: what is past is past, its item stays, and what Go brings has its thin edge.
    func test_liv_03_the_service_keeps_its_place() throws {
        let state = try off(), items = state.service.items
        XCTAssertEqual(items.map(state.isPast), [true, true, false])
        XCTAssertEqual(items.map(state.stand), [nil, nil, .left], "where Go returns to")
        XCTAssertEqual(state.progress(items[2]), "1/4")
        XCTAssertNotNil(state.removeOff(items[2]))
        XCTAssertNil(state.removeOff(items[1]))
        XCTAssertEqual(state.mark(items[2], 1), .next)
        XCTAssertNil(state.mark(items[2], 0))
        let nothing = try off(["service_place": NSNull()])
        XCTAssertEqual(nothing.service.items.map(nothing.isPast), [false, false, false])
    }

    /// Another item is looked at and left again, as beside any live item (UI-08); the choice of *Prepare* works in it too (UI-09).
    func test_liv_03_the_window_follows_it() throws {
        let ui = UIState(), on = try off(), before = try decoded(running)
        ui.look(at: "welcome", in: before)
        ui.follow(from: before, to: on)
        XCTAssertEqual(ui.shown(on)?.id, "welcome", "a hand that looks elsewhere is left alone")
        XCTAssertTrue(ui.isAway(on))
        ui.goToLive()
        XCTAssertEqual(ui.shown(on)?.id, "off-list:harbour")
        ui.look(at: "song1", in: on)
        XCTAssertEqual(ui.shown(on)?.id, "song1")
        ui.goToLive()
        ui.prepare = true
        XCTAssertNil(ui.click("off-list:harbour", 0))
        ui.follow(from: on, to: try off(["messages": [["text": "something"]]]))
        XCTAssertEqual(ui.enter(), .slide(item: "off-list:harbour", index: 0))
        ui.follow(from: on, to: before)
        XCTAssertNil(ui.chosen)
        XCTAssertEqual(ui.shown(before)?.id, "song1")
    }

    func test_liv_03_show_now_needs_a_song_of_the_library() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["songs": [["id": "harbour", "title": "Harbour Light", "key": "D"]]]))
        XCTAssertNil(engine.chosenOff("harbour"))
        XCTAssertEqual(engine.chosenOff(nil), Words.noSongChosen)
        XCTAssertEqual(engine.chosenOff("new"), Words.noSongChosen, "a new song that is not saved")
        XCTAssertEqual(EngineClient(port: 0).chosenOff("harbour"), Words.commandsOff)
    }

    /// ⇧⌘Return on a window with the *Songs* page, also while the search is typed in.
    func test_liv_03_shift_command_return_shows_the_chosen_song() async throws {
        let fake = try FakeEngine(greeting: try changed(["songs": [["id": "harbour", "title": "Harbour Light", "key": "D"]]]))
        defer { fake.stop() }
        let engine = EngineClient(port: fake.port, retry: 0.05), task = Task { await engine.run() }
        defer { task.cancel() }
        await eventually("online") { engine.link == .online && engine.state != nil }
        let ui = UIState()
        ui.go(.page(.songs))
        ui.song = "harbour"
        let desk = Desk(engine, ui)
        defer { desk.close() }
        // Every window of the Mac gets it this way: what the keys of the service leave alone goes to the buttons.
        let event = try XCTUnwrap(NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: [.command, .shift], timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: desk.window.windowNumber,
            context: nil, characters: "\r", charactersIgnoringModifiers: "\r", isARepeat: false, keyCode: 36))
        XCTAssertTrue(desk.window.performKeyEquivalent(with: event))
        await eventually("the command") { fake.heard.contains(Command.showSong("harbour").text) }
    }

    /// Else the part that waits half a second would be looked for in the new song.
    func test_liv_03_a_part_that_waits_goes_before_it() throws {
        var sent: [Command] = []
        let keys = LiveKeys { sent.append($0) }
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 300, height: 100), styleMask: .borderless, backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        defer { window.close() }
        let two: [String: Any] = ["id": "song1", "kind": "song", "title": "A song", "key": "G", "aside": [[String: Any]](),
                                  "slides": ["C", "C2"].map { ["label": $0, "text": "some words"] }]
        let state = try decoded(try changed(["service": ["id": "s", "name": "S", "look": "", "items": [two]] as [String: Any]]))
        for (character, code, flags) in [("c", 8, []), ("\r", 36, [.command, .shift])] as [(String, UInt16, NSEvent.ModifierFlags)] {
            let event = try XCTUnwrap(NSEvent.keyEvent(
                with: .keyDown, location: .zero, modifierFlags: flags, timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
                context: nil, characters: character, charactersIgnoringModifiers: character, isARepeat: false, keyCode: code))
            XCTAssertEqual(keys.handle(event, in: window, state: state), code == 8, "⇧⌘Return itself is the button's")
        }
        XCTAssertEqual(sent, [.part("C")])
    }

    func test_liv_03_the_title_says_that_it_is_not_in_the_service() throws {
        let zones = Zones(width: 1280)
        let title = CGRect(x: zones.rail + zones.service + 2, y: zones.status + 1, width: 1280 - zones.screens - 1 - zones.rail - zones.service - 2, height: 22)
        for (day, amber) in [(false, 0xF5A524), (true, 0xB36B00)] as [(Bool, UInt32)] {
            let on = EngineClient(port: 0), before = EngineClient(port: 0)
            on.receive(try text())
            before.receive(running)
            XCTAssertGreaterThan(try picture(of: on, day: day).count(amber, in: title), 30, "day \(day)")
            XCTAssertEqual(try picture(of: before, day: day).count(amber, in: title), 0, "day \(day)")
        }
    }

    /// The title gives way when the line is full, not which slide is on.
    func test_liv_03_the_go_block_keeps_the_slide_beside_a_long_title() throws {
        var long = song
        long["title"] = "The harbour in the light of a long morning"
        let pictures = try [0, 1].map { index -> Picture in
            let engine = EngineClient(port: 0)
            engine.receive(try text(["off_list": long, "live": ["item": "off-list:harbour", "index": index, "aside": NSNull()] as [String: Any]]))
            return try picture(of: engine)
        }
        let line = (x: 1280 - Zones(width: 1280).screens + 4 ..< 1276, y: CGFloat(638) ..< 656)
        let differs = stride(from: line.y.lowerBound, to: line.y.upperBound, by: 1).contains { y in
            stride(from: line.x.lowerBound, to: line.x.upperBound, by: 1).contains { x in !near(pictures[0][x, y], pictures[1][x, y]) }
        }
        XCTAssertTrue(differs, "1 of 2 and 2 of 2 look different")
    }
}
