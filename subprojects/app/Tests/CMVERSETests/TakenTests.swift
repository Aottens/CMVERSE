import AppKit
import XCTest
@testable import CMVERSE

/// The clears, *Restore* and *Black* in the app (LIV-06, LIV-07, LIV-08): the buttons, the keys and what the window says.
@MainActor final class TakenTests: XCTestCase {
    private var tasks: [Task<Void, Never>] = []
    override func tearDown() async throws { tasks.forEach { $0.cancel() }; tasks = [] }

    private let red: [(Bool, UInt32)] = [(false, 0xE5484D), (true, 0xD1242F)]
    private let green: [(Bool, UInt32)] = [(false, 0x46A758), (true, 0x1F7A35)]

    private func json(_ text: String) -> NSDictionary? { try? JSONSerialization.jsonObject(with: Data(text.utf8)) as? NSDictionary }
    private func engine(_ state: String) -> EngineClient { let e = EngineClient(port: 0); e.receive(state); return e }

    /// Key `n` of the bottom bar at 1280 wide, from 0: Clear all, Slide, Background, Overlay, Message, Restore, Logo, Black, Back.
    private func key(_ n: Int) -> CGRect {
        let zones = Zones(width: 1280), bar = 1280 - zones.screens - 1 - 20
        let width = (bar - 2 * 10 - 10 * 4) / 9, gaps = (n > 4 ? 1 : 0) + (n > 7 ? 1 : 0)
        return CGRect(x: 10 + CGFloat(n) * (width + 4) + CGFloat(gaps) * 14, y: 800 - 100, width: width, height: 80)
    }

    private func cleared(_ more: [String: Any] = [:]) throws -> String {
        try changed(["cleared": true, "restore": true, "black_on": false, "covered": [String]()].merging(more) { $1 })
    }

    func test_liv_06_07_08_the_buttons_send_their_command() async throws {
        let on = try changed(["black_on": true, "covered": ["room"], "restore": true, "cleared": false])
        for (state, black) in [(try cleared(), true), (on, false)] {
            let fake = try FakeEngine(greeting: state)
            defer { fake.stop() }
            let engine = EngineClient(port: fake.port, retry: 0.05)
            tasks.append(Task { await engine.run() })
            await eventually("online") { engine.link == .online && engine.state != nil }
            let desk = Desk(engine)
            defer { desk.close() }
            for (n, command) in [(0, Command.clearAll), (1, .clearSlide), (5, .restore), (7, .black(black))] {
                try desk.click(key(n).midX, key(n).midY)
                await eventually("key \(n)") { fake.heard.map(self.json).last == self.json(command.text) }
            }
            // Their layers do not exist yet, and there is no logo.
            for n in [2, 3, 4, 6] { try desk.click(key(n).midX, key(n).midY) }
            try await Task.sleep(nanoseconds: 200_000_000)
            XCTAssertEqual(fake.heard.count, 4)
        }
    }

    func test_liv_07_restore_is_off_with_the_reason_when_there_is_nothing_to_restore() throws {
        XCTAssertEqual(EngineClient(port: 0).restoreOff, Words.commandsOff)
        XCTAssertEqual(engine(try changed(["restore": false])).restoreOff, Words.nothingToRestore)
        XCTAssertEqual(engine(running).restoreOff, Words.nothingToRestore, "an engine that is older")
        XCTAssertNil(engine(try cleared()).restoreOff)
    }

    func test_liv_06_a_cleared_slide_says_so_in_red_and_nothing_on_is_green() throws {
        let state = try decoded(try cleared()), song = try XCTUnwrap(state.service.items.last)
        XCTAssertEqual(state.mark(song, 0), .cleared)
        XCTAssertEqual(state.mark(song, 1), .next)
        XCTAssertEqual(try decoded(running).mark(song, 0), .live)
        XCTAssertNotEqual(state.stand(song), .live)
        XCTAssertEqual(state.stand(song), .cleared, "the list keeps the place")
        XCTAssertEqual(state.progress(song), "1/4")
        XCTAssertEqual(try decoded(running).stand(song), .live)
        XCTAssertNotNil(state.removeOff(song), "the place stays, so the item does")
        let zones = Zones(width: 1280)
        let list = CGRect(x: zones.rail + 1, y: zones.status + 24, width: 3, height: 800 - zones.status - zones.bottom - 24)
        let go = CGRect(x: 1280 - zones.screens, y: 800 - zones.bottom, width: zones.screens, height: 54)
        let slides = CGRect(x: zones.rail + zones.service + 2, y: zones.status + 24, width: Desk.cellSize.width + 6, height: Desk.cellSize.height + 6)
        for ((day, red), (_, green)) in zip(red, green) {
            let seen = try picture(of: engine(try cleared()), day: day)
            XCTAssertGreaterThan(seen.count(red, in: go), 50, "the GO block, day \(day)")
            XCTAssertEqual(seen.count(green, in: go), 0, "the GO block, day \(day)")
            XCTAssertGreaterThan(seen.count(red, in: list), 80, "the edge in the list, day \(day)")
            XCTAssertGreaterThan(seen.count(red, in: slides), 200, "the cell, day \(day)")
            XCTAssertEqual(try picture(of: engine(running), day: day).count(red, in: slides), 0, "day \(day)")
        }
    }

    /// With *Prepare* on the cleared slide can be chosen, and Enter brings it back.
    func test_liv_06_the_cleared_slide_can_be_chosen() throws {
        let ui = UIState(), state = try decoded(try cleared())
        ui.prepare = true
        _ = ui.click("song1", 0)
        ui.follow(from: state, to: try decoded(try cleared(["messages": [["text": "something"]]])))
        XCTAssertEqual(ui.enter(), .slide(item: "song1", index: 0))
        ui.follow(from: state, to: try decoded(running))
        XCTAssertNil(ui.chosen, "it is on")
    }

    func test_liv_08_each_preview_says_what_covers_it() throws {
        let stage: [String: Any] = ["room": ["slide": NSNull()], "stream": ["slide": NSNull()], "stage": ["slide": NSNull()]]
        let black = try decoded(try changed(["black_on": true, "covered": ["room", "stream"], "cleared": false, "screens": stage]))
        XCTAssertEqual(["room", "stream", "stage"].map(black.covers), [Words.black, Words.black, nil])
        let both = try decoded(try cleared(["black_on": true, "covered": ["room", "stream"], "screens": stage]))
        XCTAssertEqual(["room", "stream", "stage"].map(both.covers), [Words.black, Words.black, Words.cleared])
        XCTAssertEqual(try decoded(try changed(["black": true])).covers("stage"), Words.black, "after a start every screen")
        // Go goes on under it, so the live slide is live.
        let song = try XCTUnwrap(black.service.items.last)
        XCTAssertEqual(black.mark(song, 0), .live)
    }

    func test_liv_06_08_a_key_that_is_on_is_red() throws {
        for (day, red) in red {
            let count = { (state: String, n: Int) in try picture(of: self.engine(state), day: day).count(red, in: self.key(n)) }
            let black = try changed(["black_on": true, "covered": ["room"], "restore": true])
            XCTAssertGreaterThan(try count(black, 7), 200, "Black, day \(day)")
            XCTAssertEqual(try count(running, 7), 0, "day \(day)")
            XCTAssertGreaterThan(try count(try cleared(), 1), 200, "Slide, day \(day)")
            XCTAssertEqual(try count(black, 1), 0, "day \(day)")
        }
    }
}

/// F1, F2 and `.` as events of a real keyboard.
@MainActor final class TakenKeyTests: XCTestCase {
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

    @discardableResult
    private func press(_ characters: String, code: UInt16, _ flags: NSEvent.ModifierFlags = [], held: Bool = false) throws -> Bool {
        let event = try XCTUnwrap(NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: flags, timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
            context: nil, characters: characters, charactersIgnoringModifiers: characters, isARepeat: held, keyCode: code))
        return keys.handle(event, in: window, state: state)
    }
    private func f1(_ flags: NSEvent.ModifierFlags = [], held: Bool = false) throws -> Bool { try press("\u{F704}", code: 122, flags.union(.function), held: held) }
    private func f2() throws -> Bool { try press("\u{F705}", code: 120, .function) }
    private func dot(held: Bool = false) throws -> Bool { try press(".", code: 47, held: held) }
    private func typing() {
        let field = NSTextField(string: "")
        field.frame = CGRect(x: 10, y: 10, width: 200, height: 24)
        window.contentView?.addSubview(field)
        XCTAssertTrue(window.makeFirstResponder(field))
    }

    func test_liv_06_f1_and_f2_clear_also_while_a_text_is_typed() throws {
        XCTAssertTrue(try f1())
        XCTAssertTrue(try f2())
        XCTAssertEqual(sent, [.clearAll, .clearSlide])
        typing()
        XCTAssertTrue(try f1())
        XCTAssertTrue(try f2())
        XCTAssertEqual(sent, [.clearAll, .clearSlide, .clearAll, .clearSlide])
        // Their layers do not exist yet; with a modifier a key is the Mac's.
        for code in [99, 118, 96] as [UInt16] { XCTAssertFalse(try press("\u{F706}", code: code, .function)) }
        XCTAssertFalse(try f1(.control))
        XCTAssertEqual(sent.count, 4)
    }

    func test_liv_08_the_full_stop_is_black_and_the_other_way_when_it_is_on() throws {
        XCTAssertTrue(try dot())
        state = try decoded(try changed(["black_on": true, "covered": ["room"]]))
        XCTAssertTrue(try dot())
        XCTAssertEqual(sent, [.black(true), .black(false)])
        // On a French keyboard it needs Shift, on the numeric pad it has a mark of its own.
        XCTAssertTrue(try press(".", code: 41, .shift))
        XCTAssertTrue(try press(".", code: 65, .numericPad))
        XCTAssertEqual(sent.count, 4)
        XCTAssertFalse(try press(".", code: 47, .command))
        typing()
        XCTAssertFalse(try dot(), "in a text it is a full stop")
        XCTAssertEqual(sent.count, 4)
    }

    func test_liv_07_a_key_that_is_held_counts_once() throws {
        _ = try f1()
        _ = try dot()
        for _ in 0..<5 {
            XCTAssertTrue(try f1(held: true))
            XCTAssertTrue(try dot(held: true))
        }
        XCTAssertEqual(sent, [.clearAll, .black(true)])
    }

    /// Else the chorus that waits half a second would bring the words back that were just cleared.
    func test_liv_06_a_part_that_waits_goes_before_the_clear_after_it() async throws {
        let song: [String: Any] = ["id": "song1", "kind": "song", "title": "A song", "key": "G",
                                   "slides": ["C", "C2"].map { ["label": $0, "text": "some words"] }, "aside": [[String: Any]]()]
        state = try decoded(try changed(["service": ["id": "s", "name": "S", "look": "", "items": [song]] as [String: Any]]))
        try press("c", code: 8)
        _ = try f1()
        XCTAssertEqual(sent, [.part("C"), .clearAll])
        try await Task.sleep(nanoseconds: 700_000_000)
        XCTAssertEqual(sent.count, 2)
    }
}
