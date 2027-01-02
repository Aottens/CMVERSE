import AppKit
import XCTest
@testable import CMVERSE

/// Running a service from the app: LIV-01, 02, 04 and 05, by button, by click and by key.
@MainActor final class CommandTests: XCTestCase {
    private var tasks: [Task<Void, Never>] = []

    override func tearDown() async throws { tasks.forEach { $0.cancel() }; tasks = [] }

    /// A fake engine and an app that is connected to it.
    private func connected(_ state: String = running) async throws -> (FakeEngine, EngineClient) {
        let fake = try FakeEngine(greeting: state)
        let engine = EngineClient(port: fake.port, retry: 0.05)
        tasks.append(Task { await engine.run() })
        await eventually("online") { engine.link == .online }
        return (fake, engine)
    }

    private func json(_ text: String) -> NSDictionary? { try? JSONSerialization.jsonObject(with: Data(text.utf8)) as? NSDictionary }

    /// The table of the contract, so that a change there is seen here.
    func test_liv_01_the_commands_are_those_of_the_contract() throws {
        let contract = try String(contentsOf: repo.appendingPathComponent("subprojects/engine/INTERFACE.md"), encoding: .utf8)
        let rows = contract.components(separatedBy: "\n").filter { $0.hasPrefix("| `{") }.compactMap { $0.components(separatedBy: "`")[1] }
        let full = try JSONDecoder().decode(EngineState.Layout.self, from: Data(#"{"id": "full", "name": "Full text", "width": 1920, "height": 1080, "boxes": []}"#.utf8))
        let typed = EngineState.JSON.object(["id": .string("morning"), "title": .string("Morning Over Water"), "text": .string("V1:\nThe morning …")])
        let ours = [Command.go, .back, .slide(item: "song1", index: 2), .part("V2"), .clearSlide, .clearAll, .restore, .black(true), .updateLive, .showSong("morning"), .look("sermon"), .add(id: "x1", .heading("Prayer"), after: "song1"),
                    .move(item: "song1", after: nil), .remove(item: "welcome"),
                    .routes([EngineState.RouteOutput(name: "Wall", display: "0610-a050-00000001-1", width: 3840, height: 1080,
                                                      routes: [EngineState.Route(screen: "room", part: nil, place: nil)])]),
                    .layout(full), .removeLayout("full"), .drawLayout(full, item: "song1", index: 2),
                    .watchSlides(.item("song1"), [0, 1, 2]), .drawSlides(["5d1e…"]),
                    .lock(true), .test(output: "Wall", on: true), .identify("0610-a050-00000001-1"), .search("morn"), .findSongs("morn", from: 0),
                    .openSong("morning"), .breakSong(typed), .song(typed), .quit,
                    .importing("import", "i1", ["paths": .array([.string("/…/Songs")]), "text": .null]),
                    .importing("import_row", "i1", ["row": .number(0)]),
                    .importing("import_save", "i1", ["leave": .array([.number(3)]), "both": .array([.number(0)])]),
                    .importing("import_cancel", "i1", [:])]
        XCTAssertEqual(rows.map(json), ours.map { json($0.text) })
        XCTAssertEqual(rows.count, 33)
        XCTAssertEqual(json(Command.watchSlides(.song("morning"), []).text), ["v": 1, "cmd": "watch_slides", "song": "morning", "slides": []])
    }

    /// What is typed while nobody listens is not kept: a Go that comes a minute late is a wrong slide.
    func test_liv_01_a_command_without_an_engine_is_not_kept_for_later() async throws {
        let free = try FakeEngine(greeting: nil), port = free.port
        free.stop()
        let engine = EngineClient(port: port, retry: 0.05)
        engine.send(.go)
        tasks.append(Task { await engine.run() })
        await eventually("nobody listens") { engine.link == .lost }
        engine.send(.go)
        let fake = try FakeEngine(port: port, greeting: running)
        defer { fake.stop() }
        await eventually("online") { engine.link == .online }
        engine.send(.back)
        await eventually("the first one that was heard") { !fake.heard.isEmpty }
        XCTAssertEqual(fake.heard.map(json), [json(Command.back.text)])
    }

    /// This app would misread what such an engine shows, so it may not command it either.
    func test_liv_01_an_engine_of_another_version_gets_no_commands() async throws {
        let fake = try FakeEngine(greeting: try changed(["v": 2]))
        defer { fake.stop() }
        let engine = EngineClient(port: fake.port, retry: 0.05)
        tasks.append(Task { await engine.run() })
        await eventually("named") { engine.link == .otherVersion(2) }
        engine.send(.go)
        try await Task.sleep(nanoseconds: 200_000_000)
        XCTAssertEqual(fake.heard, [])
    }

    func test_liv_01_02_04_the_go_button_back_and_a_slide_send_their_command() async throws {
        let (fake, engine) = try await connected()
        defer { fake.stop() }
        let desk = Desk(engine)
        defer { desk.close() }
        let zones = Zones(width: 1280), bar = 1280 - zones.screens - 1
        try desk.click(1280 - zones.screens / 2, 740)
        await eventually("GO") { fake.heard.map(self.json) == [self.json(Command.go.text)] }
        try desk.click(bar - 30, 750)
        await eventually("Back") { fake.heard.map(self.json).last == self.json(Command.back.text) }
        let third = desk.cell(3)
        try desk.click(third.0, third.1)
        await eventually("a slide") { fake.heard.map(self.json).last == self.json(Command.slide(item: "song1", index: 2).text) }
        XCTAssertEqual(fake.heard.count, 3)
    }

    /// GO is off when nobody hears it or nothing comes, and says why; the words come from the engine (UI-13).
    func test_ui_13_go_says_why_it_is_off() throws {
        let engine = EngineClient(port: 0)
        XCTAssertNotNil(engine.goOff, "no engine")
        engine.receive(running)
        XCTAssertNil(engine.goOff)
        let last = "This is the last slide of the service."
        engine.receive(try changed(["next": NSNull(), "why": last]))
        XCTAssertEqual(engine.goOff, last)
        XCTAssertNil(engine.commandsOff, "every other command still works")
        engine.receive(try changed(["v": 2]))
        XCTAssertNotNil(engine.commandsOff)
    }
}

/// The keys of a service, as events of a real keyboard on a window.
@MainActor final class KeyTests: XCTestCase {
    private var sent: [Command] = []
    private var window = NSWindow()
    private var keys = LiveKeys { _ in }
    private var state: EngineState?

    override func setUp() async throws {
        sent = []
        window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 300, height: 100), styleMask: .borderless, backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        keys = LiveKeys { [weak self] in self?.sent.append($0) }
        state = try decoded(running)
    }
    override func tearDown() async throws { window.close() }

    /// The song of the tests with other parts in its arrangement, and `aside` beside it.
    private func sing(_ labels: String, aside: String = "") throws {
        let slides = { (line: String) in line.split(separator: " ").map { ["label": String($0), "text": "some words"] } }
        let song: [String: Any] = ["id": "song1", "kind": "song", "title": "A song", "key": "G", "slides": slides(labels), "aside": slides(aside)]
        state = try decoded(try changed(["service": ["id": "s", "name": "S", "look": "", "items": [song]] as [String: Any]]))
    }

    /// Presses a key; `true` when it was ours, so that the Mac does nothing else with it.
    @discardableResult
    private func press(_ characters: String, code: UInt16 = 0, _ flags: NSEvent.ModifierFlags = [], held: Bool = false) throws -> Bool {
        let event = try XCTUnwrap(NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: flags, timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
            context: nil, characters: characters, charactersIgnoringModifiers: characters, isARepeat: held, keyCode: code))
        return keys.handle(event, in: window, state: state)
    }
    private func type(_ text: String) throws { try text.forEach { try press(String($0)) } }

    /// The Mac marks arrows and Page Up and Down as keys of the numeric pad or of the top row.
    private let arrow: NSEvent.ModifierFlags = [.numericPad, .function]

    func test_liv_01_space_right_and_page_down_are_go() throws {
        XCTAssertTrue(try press(" ", code: 49))
        XCTAssertTrue(try press("\u{F703}", code: 124, arrow))
        XCTAssertTrue(try press("\u{F72D}", code: 121, .function))
        XCTAssertEqual(sent, [.go, .go, .go])
    }

    func test_liv_04_left_and_page_up_are_back() throws {
        XCTAssertTrue(try press("\u{F702}", code: 123, arrow))
        XCTAssertTrue(try press("\u{F72C}", code: 116, .function))
        XCTAssertEqual(sent, [.back, .back])
    }

    /// LIV-05 counts from one Go to the next, so a Space that is held down would run through the service.
    func test_liv_05_a_key_that_is_held_down_counts_once() throws {
        try press(" ", code: 49)
        for _ in 0..<5 { XCTAssertTrue(try press(" ", code: 49, held: true)) }
        XCTAssertEqual(sent, [.go])
        sent = []
        try press("c")
        for _ in 0..<5 { try press("c", held: true) }
        XCTAssertEqual(sent, [.part("C")])
    }

    func test_liv_01_with_a_modifier_a_key_is_the_macs() throws {
        for flags in [.command, .control, .option] as [NSEvent.ModifierFlags] {
            XCTAssertFalse(try press(" ", code: 49, flags))
            XCTAssertFalse(try press("\u{F703}", code: 124, flags.union(arrow)))
            XCTAssertFalse(try press("v", code: 9, flags))
        }
        XCTAssertFalse(try press("²"), "a key of a French keyboard, and no number")
        XCTAssertFalse(try press("x"), "a letter that means nothing")
        XCTAssertFalse(try press("\u{1B}", code: 53), "Esc")
        XCTAssertEqual(sent, [])
    }

    func test_liv_02_a_letter_and_a_number_go_to_that_part_at_once() throws {
        try sing("V1 C V2 P T C V3", aside: "B C2")
        for (typed, part) in [("v2", "V2"), ("V3", "V3"), ("c2", "C2"), ("p", "P"), ("b", "B"), ("t", "T"), ("v1", "V1")] {
            sent = []
            try type(typed)
            XCTAssertEqual(sent, [.part(part)], typed)
        }
        // A capital, with Shift or Caps Lock, and the digits above the letters of a French keyboard, which need Shift.
        sent = []
        XCTAssertTrue(try press("V", .shift))
        XCTAssertTrue(try press("2", .shift))
        XCTAssertEqual(sent, [.part("V2")])
    }

    /// Nothing can follow, so the room does not wait for the operator's next key.
    func test_liv_02_c_alone_is_the_chorus_at_once_when_there_is_one() throws {
        try type("c")
        XCTAssertEqual(sent, [.part("C")])
        XCTAssertTrue(try press("1"), "the number after it is no beep and nothing else")
        XCTAssertEqual(sent, [.part("C")])
    }

    /// With a second chorus `C` waits for its number, or the room would see the first one for a moment.
    func test_liv_02_c_alone_waits_a_moment_when_there_is_a_second_chorus() async throws {
        try sing("V1 C V2 C2")
        try type("c")
        XCTAssertEqual(sent, [])
        await eventually("the chorus") { self.sent == [.part("C")] }
        sent = []
        try type("c1")
        XCTAssertEqual(sent, [.part("C1")])
        sent = []
        try type("c2")
        try await Task.sleep(nanoseconds: 800_000_000)
        XCTAssertEqual(sent, [.part("C2")], "and not the first one after it")
    }

    func test_liv_02_a_song_with_ten_verses() async throws {
        try sing("V1 V2 V10 V12")
        try type("v12")
        XCTAssertEqual(sent, [.part("V12")])
        sent = []
        try type("v1")
        XCTAssertEqual(sent, [], "it may become V10")
        await eventually("V1") { self.sent == [.part("V1")] }
    }

    /// `V` is no part by itself: without its number it does nothing, so a slip of the hand does not either.
    func test_liv_02_a_letter_without_its_number_is_forgotten() async throws {
        try type("v")
        try await Task.sleep(nanoseconds: 700_000_000)
        XCTAssertEqual(sent, [])
        try press(" ", code: 49)
        try type("2")
        XCTAssertEqual(sent, [.go], "Go came between")
        sent = []
        try type("vb")
        XCTAssertEqual(sent, [.part("B")], "the last letter counts")
    }

    func test_liv_02_a_number_belongs_to_the_letter_of_the_last_3_seconds() {
        for (pause, answer) in [(2.9, PartKeys.Result.send("V2")), (3.1, .nothing)] {
            var keys = PartKeys()
            XCTAssertEqual(keys.key("V", labels: ["V1", "V2"], now: 100), .wait)
            XCTAssertEqual(keys.key("2", labels: ["V1", "V2"], now: 100 + pause), answer)
        }
    }

    func test_liv_02_a_chorus_that_waits_goes_before_the_go_after_it() throws {
        try sing("V1 C V2 C2")
        try type("c")
        try press(" ", code: 49)
        XCTAssertEqual(sent, [.part("C"), .go])
    }

    /// With *Prepare* on Enter is ours, also when nothing is chosen: it may not take the chorus with it.
    func test_liv_02_a_chorus_that_waits_goes_before_the_click_after_it() async throws {
        try sing("C C2 V1")
        try type("c")
        keys.settle()
        XCTAssertEqual(sent, [.part("C")], "before what the click brings, not half a second after it")
        try await Task.sleep(nanoseconds: 700_000_000)
        XCTAssertEqual(sent, [.part("C")], "once")
        try type("v")
        keys.settle()
        XCTAssertEqual(sent, [.part("C")], "V alone is no part")
    }

    func test_liv_02_an_enter_that_does_nothing_leaves_a_chorus_that_waits() async throws {
        let ui = UIState()
        ui.prepare = true
        keys = LiveKeys(ui: ui) { [weak self] in self?.sent.append($0) }
        try sing("V1 C V2 C2")
        try type("c")
        XCTAssertTrue(try press("\r", code: 36))
        await eventually("the chorus") { self.sent == [.part("C")] }
    }

    /// Whether there is such a part, and what is said when there is none, is the engine's.
    func test_liv_02_a_part_that_is_not_there_is_left_to_the_engine() throws {
        try type("v7")
        XCTAssertEqual(sent, [.part("V7")])
        state = try decoded(try changed(["live": NSNull()]))
        sent = []
        try type("c")
        XCTAssertEqual(sent, [.part("C")])
    }

    func test_liv_02_in_a_text_field_keys_are_just_keys() throws {
        let field = NSTextField(string: "")
        field.frame = CGRect(x: 10, y: 10, width: 200, height: 24)
        window.contentView?.addSubview(field)
        XCTAssertTrue(window.makeFirstResponder(field))
        XCTAssertTrue(window.firstResponder is NSText, "the field is being typed in")
        for (character, code) in [("v", 9), ("2", 19), (" ", 49), ("\u{F703}", 124), ("\u{F72C}", 116)] as [(String, UInt16)] {
            XCTAssertFalse(try press(character, code: code), "\(code)")
        }
        XCTAssertEqual(sent, [])
        window.makeFirstResponder(nil)
        try press(" ", code: 49)
        XCTAssertEqual(sent, [.go], "out of the field the keys are the service's again")
    }

    /// A line of *Messages* that is marked to copy it is text too, but nobody types in it.
    func test_liv_01_text_that_cannot_be_typed_in_does_not_take_the_keys() throws {
        let text = NSTextView(frame: CGRect(x: 0, y: 0, width: 200, height: 50))
        text.isEditable = false
        window.contentView?.addSubview(text)
        XCTAssertTrue(window.makeFirstResponder(text))
        try press(" ", code: 49)
        XCTAssertEqual(sent, [.go])
    }
}
