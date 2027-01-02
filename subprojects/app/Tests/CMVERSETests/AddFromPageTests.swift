import AppKit
import UniformTypeIdentifiers
import XCTest
@testable import CMVERSE

/// Adding from the *Songs* page (SVC-17), dragging a song into the service (SVC-15), and the page with a large library (SNG-04, FIX-152).
@MainActor final class AddFromPageTests: XCTestCase {
    private let three: [[String: Any]] = [
        ["id": "morning", "title": "Morning Over Water", "key": "G"],
        ["id": "dawn", "title": "Dawn Chorus", "key": NSNull()],
        ["id": "harbour", "title": "Harbour Light", "key": "D"]]
    private let zones = Zones(width: 1280)

    private func key(_ flags: NSEvent.ModifierFlags, held: Bool = false, _ window: NSWindow) throws -> NSEvent {
        try XCTUnwrap(NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: flags, timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
            context: nil, characters: "\r", charactersIgnoringModifiers: "\r", isARepeat: held, keyCode: 36))
    }

    // MARK: SVC-17

    func test_svc_17_adding_needs_a_song_that_is_chosen_and_found() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["songs": three, "search": "harb", "found": ["harbour"]]))
        XCTAssertNil(engine.chosenOff("harbour"))
        XCTAssertEqual(engine.chosenOff(nil), Words.noSongChosen)
        XCTAssertEqual(engine.chosenOff("new"), Words.noSongChosen, "a new song that was never saved")
        XCTAssertEqual(engine.chosenOff("dawn"), Words.notAmongFound, "open in the editor, and not in the list any more")
        XCTAssertEqual(EngineClient(port: 0).chosenOff("harbour"), Words.commandsOff)
    }

    /// ⌘Return adds and ⇧⌘Return shows (LIV-03), also while the search is typed in; nothing is opened or shown for it.
    func test_svc_17_command_return_adds_and_with_shift_it_shows() async throws {
        let fake = try FakeEngine(greeting: try changed(["songs": three]))
        defer { fake.stop() }
        let engine = EngineClient(port: fake.port, retry: 0.05), task = Task { await engine.run() }
        defer { task.cancel() }
        await eventually("online") { engine.link == .online && engine.state != nil }
        let ui = UIState()
        ui.go(.page(.songs))
        ui.song = "harbour"
        ui.look(at: "welcome", in: try XCTUnwrap(engine.state))
        let desk = Desk(engine, ui)
        defer { desk.close() }
        XCTAssertTrue(desk.window.performKeyEquivalent(with: try key(.command, desk.window)))
        await eventually("added") { fake.heard.contains { $0.contains(#""cmd":"add""#) } }
        let add = try XCTUnwrap(fake.heard.first { $0.contains(#""cmd":"add""#) })
        XCTAssertTrue(add.contains(#""song":"harbour""#) && add.contains(#""after":"welcome""#), add)
        XCTAssertFalse(fake.heard.contains(Command.showSong("harbour").text), "a slip shows nothing")
        XCTAssertEqual(ui.page, .songs)
        XCTAssertTrue(desk.window.performKeyEquivalent(with: try key([.command, .shift], desk.window)))
        await eventually("shown") { fake.heard.contains(Command.showSong("harbour").text) }
        XCTAssertEqual(fake.heard.filter { $0.contains(#""cmd":"add""#) }.count, 1)
    }

    /// The page's keys are off while the adding list is open over it (SVC-16).
    func test_svc_16_the_pages_keys_are_off_while_the_list_is_open() async throws {
        let fake = try FakeEngine(greeting: try changed(["songs": three]))
        defer { fake.stop() }
        let engine = EngineClient(port: fake.port, retry: 0.05), task = Task { await engine.run() }
        defer { task.cancel() }
        await eventually("online") { engine.link == .online && engine.state != nil }
        let ui = UIState()
        ui.go(.page(.songs))
        ui.song = "harbour"
        _ = ui.openAdding(.field)
        let desk = Desk(engine, ui)
        defer { desk.close() }
        _ = desk.window.performKeyEquivalent(with: try key(.command, desk.window))
        _ = desk.window.performKeyEquivalent(with: try key([.command, .shift], desk.window))
        desk.wait()
        XCTAssertFalse(fake.heard.contains { $0.contains(#""cmd":"add""#) || $0.contains(#""cmd":"show_song""#) })
    }

    /// A part key that waits goes before a song that is shown, never with one that is added: that would change a screen.
    func test_svc_17_adding_sends_no_part_that_waits_and_a_held_key_counts_once() throws {
        let two: [String: Any] = ["id": "song1", "kind": "song", "title": "A song", "key": "G", "aside": [[String: Any]](),
                                  "slides": ["C", "C2"].map { ["label": $0, "text": "some words"] }]
        let state = try decoded(try changed(["service": ["id": "s", "name": "S", "look": "", "items": [two]] as [String: Any]]))
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 300, height: 100), styleMask: .borderless, backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        defer { window.close() }
        for (flags, want) in [([.command], []), ([.command, .shift], [.part("C")])] as [(NSEvent.ModifierFlags, [Command])] {
            var sent: [Command] = []
            let keys = LiveKeys { sent.append($0) }
            let c = try XCTUnwrap(NSEvent.keyEvent(
                with: .keyDown, location: .zero, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
                context: nil, characters: "c", charactersIgnoringModifiers: "c", isARepeat: false, keyCode: 8))
            XCTAssertTrue(keys.handle(c, in: window, state: state))
            XCTAssertFalse(keys.handle(try key(flags, window), in: window, state: state), "the key itself is the button's")
            XCTAssertEqual(sent, want)
            XCTAssertTrue(keys.handle(try key(flags, held: true, window), in: window, state: state), "held: the button does not get it")
        }
    }

    // MARK: SVC-15

    func test_svc_15_a_song_lands_at_the_line() throws {
        let state = try decoded(running)   // h1, welcome, song1
        XCTAssertEqual(state.adding(.song("dawn"), at: 0, id: "n"), .add(id: "n", .song("dawn"), after: nil))
        XCTAssertEqual(state.adding(.song("dawn"), at: 1, id: "n"), .add(id: "n", .song("dawn"), after: "h1"))
        XCTAssertEqual(state.adding(.song("dawn"), at: 3, id: "n"), .add(id: "n", .song("dawn"), after: "song1"))
        XCTAssertNil(state.adding(.song("dawn"), at: 4, id: "n"))
        // The upper half of a row is above it, the lower half below it.
        XCTAssertEqual(state.gap(over: "welcome", y: 10, height: 48), 1)
        XCTAssertEqual(state.gap(over: "welcome", y: 40, height: 48), 2)
        XCTAssertNil(state.gap(over: "gone", y: 40, height: 48))
    }

    func test_svc_15_a_dragged_song_is_no_text() {
        XCTAssertFalse(SongDrag.type.conforms(to: .text))
        XCTAssertFalse(SongDrag.type.conforms(to: .url))
        XCTAssertNotEqual(SongDrag.type, .data)
    }

    func test_svc_15_a_line_shows_the_place() throws {
        let blue: UInt32 = 0x3E8EF7, top = zones.status + 1 + 23, left = zones.rail + 1
        let engine = EngineClient(port: 0), ui = UIState()
        engine.receive(running)
        let desk = Desk(engine, ui)
        defer { desk.close() }
        func line(_ y: CGFloat) throws -> Int { try desk.picture().count(blue, in: CGRect(x: left, y: y - 3, width: zones.service, height: 6)) }
        // h1 is 22 high, an item 49.
        let places: [CGFloat] = [top, top + 22, top + 22 + 49, top + 22 + 98]
        for y in places { XCTAssertEqual(try line(y), 0, "no line when nothing is dragged") }
        for (gap, y) in places.enumerated() {
            ui.dropGap = gap
            desk.wait()
            XCTAssertGreaterThan(try line(y), Int(zones.service) - 30, "gap \(gap)")
            for (other, elsewhere) in places.enumerated() where other != gap { XCTAssertEqual(try line(elsewhere), 0, "one line: \(gap), not \(other)") }
        }
        engine.receive(try changed(["service": ["id": "s", "name": "S", "look": "", "items": []] as [String: Any], "live": NSNull(), "next": NSNull()]))
        ui.dropGap = 0
        desk.wait()
        XCTAssertGreaterThan(try line(top), Int(zones.service) - 30, "an empty service")
    }

    // MARK: SVC-14, the same line

    func test_svc_14_a_dragged_item_lands_at_the_line() throws {
        let state = try decoded(running)   // h1, welcome, song1
        XCTAssertEqual(state.moving("song1", to: 0), .move(item: "song1", after: nil))
        XCTAssertEqual(state.moving("song1", to: 1), .move(item: "song1", after: "h1"))
        XCTAssertEqual(state.moving("h1", to: 2), .move(item: "h1", after: "welcome"))
        XCTAssertEqual(state.moving("h1", to: 3), .move(item: "h1", after: "song1"), "the end")
        // The lines right above and right below it are its own place.
        XCTAssertNil(state.moving("welcome", to: 1))
        XCTAssertNil(state.moving("welcome", to: 2))
        XCTAssertNil(state.moving("gone", to: 0))
        XCTAssertNil(state.moving("h1", to: 4))
    }

    /// Words dragged from a text draw no line, and a text field takes nothing of an item.
    func test_svc_14_a_dragged_item_is_no_text() {
        XCTAssertFalse(ItemDrag.type.conforms(to: .text))
        XCTAssertNotEqual(ItemDrag.type, .data)
        XCTAssertNotEqual(ItemDrag.type, SongDrag.type)
    }

    // MARK: FIX-152

    /// Only the rows in sight are made. Made all at once, 10 000 took seconds at every key (FIX-152); the 50 ms itself is measured in
    /// the hand check of a release build.
    func test_sng_04_the_page_draws_only_the_songs_in_sight() throws {
        let songs: [[String: Any]] = (0..<10_000).map { ["id": "s\($0)", "title": "Song \($0)", "key": NSNull()] }
        let ids = songs.compactMap { $0["id"] as? String }
        let engine = EngineClient(port: 0), ui = UIState()
        ui.go(.page(.songs))
        engine.receive(try changed(["songs": three, "search": "x"]))
        let desk = Desk(engine, ui)
        defer { desk.close() }
        let texts = try [changed(["songs": songs, "found": ids, "search": ""]), changed(["songs": songs, "found": Array(ids.reversed()), "search": "s"])]
        var best = TimeInterval.infinity
        for text in texts + texts {
            engine.receive(text)
            let start = Date()
            desk.wait(0.01)
            _ = try desk.picture()
            best = min(best, Date().timeIntervalSince(start))
        }
        XCTAssertLessThan(best, 1)
        // One far down comes into view when it is chosen.
        let blue: UInt32 = 0x3E8EF7
        ui.song = "s5000"
        desk.wait()
        let list = CGRect(x: zones.rail + zones.service + 2, y: zones.status + 46, width: 6, height: 500)
        XCTAssertGreaterThan(try desk.picture().count(blue, in: list), 20)
    }

    // MARK: SVC-17, with words typed and no song chosen

    private func searched(_ search: String, _ found: [String]) throws -> EngineState {
        try decoded(try changed(["songs": three, "search": search, "found": found]))
    }

    func test_svc_17_with_words_and_no_song_chosen_it_adds_the_first_one_found() throws {
        let ui = UIState(), state = try searched("light", ["harbour", "dawn"])
        let commands = ui.addFromPage(typed: "light", state, off: nil)
        guard case .add(_, .song("harbour"), _)? = commands.first, commands.count == 1 else { return XCTFail("\(commands)") }
        XCTAssertNil(ui.pageWaits)
        // A chosen song goes before the first one found.
        ui.song = "dawn"
        guard case .add(_, .song("dawn"), _)? = ui.addFromPage(typed: "light", state, off: nil).first else { return XCTFail("the chosen one") }
        // Nothing typed, or nothing found: nothing.
        ui.song = nil
        XCTAssertEqual(ui.addFromPage(typed: " ", try searched(" ", ["harbour"]), off: nil), [])
        XCTAssertEqual(ui.addFromPage(typed: "zz", try searched("zz", []), off: nil), [])
        XCTAssertEqual(ui.addFromPage(typed: "light", state, off: "off"), [])
        XCTAssertNil(ui.pageWaits)
    }

    /// Never the first one of earlier words.
    func test_svc_17_it_waits_for_the_results_of_the_words_that_are_typed() throws {
        let ui = UIState()
        XCTAssertEqual(ui.addFromPage(typed: "harb", try searched("h", ["dawn"]), off: nil), [])
        XCTAssertEqual(ui.pageWaits, "harb")
        XCTAssertEqual(ui.pageFollows(try searched("har", ["dawn"]), off: nil), [], "still earlier words")
        guard case .add(_, .song("harbour"), _)? = ui.pageFollows(try searched("harb", ["harbour"]), off: nil).first else { return XCTFail("nothing added") }
        XCTAssertNil(ui.pageWaits)
        XCTAssertEqual(ui.pageFollows(try searched("harb", ["harbour"]), off: nil), [], "once")
        // Nothing found, or another song chosen meanwhile: nothing.
        _ = ui.addFromPage(typed: "zz", try searched("z", ["dawn"]), off: nil)
        XCTAssertEqual(ui.pageFollows(try searched("zz", []), off: nil), [])
        XCTAssertNil(ui.pageWaits)
        _ = ui.addFromPage(typed: "harb", try searched("h", ["dawn"]), off: nil)
        ui.song = "dawn"
        XCTAssertEqual(ui.pageFollows(try searched("harb", ["harbour"]), off: nil), [])
        XCTAssertNil(ui.pageWaits)
    }

    func test_svc_17_adding_says_why_it_is_off_and_showing_needs_a_chosen_song() throws {
        let engine = EngineClient(port: 0)
        XCTAssertEqual(engine.addOff(nil, typed: "harb"), Words.commandsOff)
        engine.receive(try changed(["songs": three, "search": "harb", "found": ["harbour"]]))
        XCTAssertNil(engine.addOff(nil, typed: "harb"))
        XCTAssertNil(engine.addOff(nil, typed: "harbo"), "its results are on their way")
        XCTAssertEqual(engine.addOff(nil, typed: ""), Words.noSongChosen)
        XCTAssertEqual(engine.addOff("dawn", typed: "harb"), Words.notAmongFound)
        XCTAssertEqual(engine.addOff("new", typed: "harb"), Words.noSongChosen, "a new song that was never saved")
        XCTAssertEqual(engine.chosenOff(nil), Words.noSongChosen)
        engine.receive(try changed(["songs": three, "search": "zz", "found": [String]()]))
        XCTAssertEqual(engine.addOff(nil, typed: "zz"), Words.noSong("zz"))
    }

    /// With the real page: typed, ⌘Return, and ⇧⌘Return shows nothing.
    func test_svc_17_command_return_with_words_and_no_song_chosen() async throws {
        let fake = try FakeEngine(greeting: try changed(["songs": three, "search": "harb", "found": ["harbour"]]))
        defer { fake.stop() }
        let engine = EngineClient(port: fake.port, retry: 0.05), task = Task { await engine.run() }
        defer { task.cancel() }
        await eventually("online") { engine.link == .online && engine.state != nil }
        let ui = UIState()
        ui.go(.page(.songs))
        let desk = Desk(engine, ui)
        defer { desk.close() }
        _ = desk.window.performKeyEquivalent(with: try key([.command, .shift], desk.window))
        XCTAssertTrue(desk.window.performKeyEquivalent(with: try key(.command, desk.window)))
        await eventually("added") { fake.heard.contains { $0.contains(#""cmd":"add""#) && $0.contains(#""song":"harbour""#) } }
        XCTAssertFalse(fake.heard.contains { $0.contains(#""cmd":"show_song""#) })
        XCTAssertNil(ui.songDraft, "nothing is opened")
    }
}
