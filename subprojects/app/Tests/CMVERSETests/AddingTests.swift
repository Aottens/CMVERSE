import AppKit
import XCTest
@testable import CMVERSE

/// Adding by typing (SVC-02), the same list behind the + and *Add below* (SVC-13), and its keys (SVC-16). Which songs match
/// and how the service changes is the engine's; here is what is asked, what is chosen and where it lands. Every song is made up.
@MainActor final class AddingTests: XCTestCase {
    private func place(_ item: String, _ index: Int = 0) -> [String: Any] { ["item": item, "index": index, "aside": NSNull()] }

    /// A service of these blanks; `live` is on, Go brings the first.
    private func service(_ ids: [String], live: String? = nil, id: String = "sunday", _ more: [String: Any] = [:]) throws -> EngineState {
        try decoded(text(ids, live: live, id: id, more))
    }
    private func text(_ ids: [String], live: String? = nil, id: String = "sunday", _ more: [String: Any] = [:]) throws -> String {
        let items = ids.map { ["id": $0, "kind": "blank", "title": "Item \($0)", "slides": [["label": NSNull(), "text": ""]]] as [String: Any] }
        return try changed(["service": ["id": id, "name": "S", "look": "", "items": items] as [String: Any],
                            "live": live.map { place($0) } ?? NSNull(), "next": ids.first.map { place($0) } ?? NSNull()].merging(more) { $1 })
    }
    /// What the engine answers: songs `from` to `to` of `total`, `s0`, `s1` and on.
    private func found(_ text: String, _ from: Int, _ to: Int, of total: Int) throws -> SongsFound {
        let songs = (from..<to).map { ["id": "s\($0)", "title": "Song \($0)", "key": NSNull()] as [String: Any] }
        let data = try JSONSerialization.data(withJSONObject: ["v": 1, "type": "songs_found", "text": text, "from": from, "total": total, "songs": songs] as [String: Any])
        return try JSONDecoder().decode(SongsFound.self, from: data)
    }
    /// A window with the list open and the answer for `text` there.
    private func typed(_ text: String, _ state: EngineState, songs: Int = 3, from: Adding.From = .field) throws -> UIState {
        let ui = UIState()
        _ = ui.openAdding(from)
        _ = ui.find(text)
        _ = ui.heard(try found(text, 0, min(songs, 50), of: songs), state)
        return ui
    }
    /// The song and place of an add, whatever its id.
    private func added(_ commands: [Command], file: StaticString = #filePath, line: UInt = #line) -> (id: String, new: EngineState.New, after: String?)? {
        for case .add(let id, let new, let after) in commands { return (id, new, after) }
        XCTFail("nothing is added: \(commands)", file: file, line: line)
        return nil
    }

    // MARK: The command

    func test_svc_02_finding_to_add_is_a_command_of_its_own() throws {
        let sent = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(Command.findSongs("Morn ", from: 50).text.utf8)) as? NSDictionary)
        XCTAssertEqual(sent, ["v": 1, "cmd": "find_songs", "text": "Morn ", "from": 50])
    }

    // MARK: The list

    func test_svc_02_the_list_opens_with_the_library_and_follows_what_is_typed() throws {
        let ui = UIState(), state = try service(["a"])
        XCTAssertEqual(ui.openAdding(.field), [.findSongs("", from: 0)])
        XCTAssertEqual(ui.adding?.from, .field)
        _ = ui.heard(try found("", 0, 50, of: 120), state)
        XCTAssertEqual(ui.adding?.total, 120)
        XCTAssertEqual(ui.find("mo"), [.findSongs("mo", from: 0)])
        XCTAssertEqual(ui.adding?.songs.count, 50, "the list stays until the next is there: no blink")
        _ = ui.heard(try found("m", 0, 9, of: 9), state)
        XCTAssertEqual(ui.adding?.total, 120, "an answer to an earlier text is passed by")
        _ = ui.heard(try found("mo", 0, 2, of: 2), state)
        XCTAssertEqual(ui.adding?.songs.map(\.id), ["s0", "s1"])
        XCTAssertEqual(ui.adding?.total, 2)
    }

    func test_svc_02_it_scrolls_through_all_of_them_by_the_50() throws {
        let state = try service(["a"]), ui = try typed("", state, songs: 120)
        XCTAssertEqual(ui.seen(5), [], "far from the end of what is there")
        XCTAssertEqual(ui.seen(45), [.findSongs("", from: 50)])
        XCTAssertEqual(ui.seen(46), [], "asked already")
        _ = ui.heard(try found("", 50, 100, of: 120), state)
        XCTAssertEqual(ui.adding?.songs.count, 100)
        _ = ui.heard(try found("", 50, 100, of: 120), state)
        XCTAssertEqual(ui.adding?.songs.count, 100, "the same answer twice is there once")
        XCTAssertEqual(ui.seen(99), [.findSongs("", from: 100)])
        _ = ui.heard(try found("", 100, 120, of: 120), state)
        XCTAssertEqual(ui.adding?.songs.count, 120)
        XCTAssertEqual(ui.seen(119), [], "there are no more")
    }

    func test_svc_02_the_arrows_choose_and_go_on_past_what_is_there() throws {
        let state = try service(["a"]), ui = try typed("", state, songs: 120)
        XCTAssertNil(ui.adding?.chosen)
        _ = ui.choose(1)
        XCTAssertEqual(ui.adding?.chosen, "s0")
        _ = ui.choose(1)
        XCTAssertEqual(ui.adding?.chosen, "s1")
        _ = ui.choose(-1); _ = ui.choose(-1)
        XCTAssertEqual(ui.adding?.chosen, "s0", "the first stays")
        var asked: [Command] = []
        for _ in 0..<49 { asked += ui.choose(1) }
        XCTAssertEqual(asked, [.findSongs("", from: 50)], "the next ones are asked before the end is there")
        _ = ui.heard(try found("", 50, 100, of: 120), state)
        _ = ui.choose(1)
        XCTAssertEqual(ui.adding?.chosen, "s50")
    }

    /// The ↓ of quick fingers counts in the list that is still to come, not in the one of an earlier text.
    func test_svc_02_an_arrow_before_the_results_chooses_in_the_new_ones() throws {
        let state = try service(["a"]), ui = try typed("so", state)
        _ = ui.find("son")
        _ = ui.choose(1); _ = ui.choose(1)
        XCTAssertEqual(ui.enter(state), [])
        let sent = ui.heard(try found("son", 0, 3, of: 3), state)
        XCTAssertEqual(added(sent)?.new, .song("s1"))
    }

    // MARK: Adding

    func test_svc_02_enter_adds_the_first_or_the_chosen_and_empties_the_field() throws {
        let state = try service(["a", "b"]), ui = try typed("so", state)
        let first = ui.enter(state)
        XCTAssertEqual(added(first)?.new, .song("s0"))
        XCTAssertEqual(added(first)?.after, "b", "at the end")
        XCTAssertEqual(first.last, .findSongs("", from: 0))
        XCTAssertEqual(ui.adding?.text, "", "the field is empty and the list stays")
        let other = try typed("so", state)
        _ = other.choose(1); _ = other.choose(1)
        XCTAssertEqual(added(other.enter(state))?.new, .song("s1"))
        XCTAssertNil(other.adding?.chosen)
        let clicked = try typed("so", state)
        XCTAssertEqual(added(clicked.add(.song("s2"), state))?.new, .song("s2"))
        XCTAssertEqual(clicked.adding?.text, "")
    }

    func test_svc_16_enter_adds_nothing_when_nothing_is_typed_or_found() throws {
        let state = try service(["a"])
        let library = try typed("", state)
        XCTAssertEqual(library.enter(state), [])
        _ = library.choose(1)
        XCTAssertEqual(added(library.enter(state))?.new, .song("s0"), "a chosen one is added without typing")
        for text in ["  ", "…!"] { XCTAssertEqual(try typed(text, state).enter(state), [], "no words in \(text)") }
        XCTAssertEqual(try typed("zzz", state, songs: 0).enter(state), [])
    }

    func test_svc_16_enter_before_the_results_waits_for_those_of_its_text() throws {
        let state = try service(["a"]), ui = try typed("so", state)
        _ = ui.find("son")
        XCTAssertEqual(ui.enter(state), [])
        XCTAssertEqual(ui.adding?.waits, true)
        XCTAssertEqual(ui.heard(try found("so", 0, 3, of: 3), state), [], "never one of an earlier text")
        XCTAssertEqual(added(ui.heard(try found("son", 0, 1, of: 1), state))?.new, .song("s0"))
        XCTAssertEqual(ui.adding?.waits, false)
        // Another key takes it back.
        _ = ui.find("x")
        _ = ui.enter(state)
        _ = ui.find("xy")
        XCTAssertEqual(ui.heard(try found("xy", 0, 1, of: 1), state), [])
        // After 2 s one line says that nothing was added, until the next key.
        _ = ui.find("xyz")
        _ = ui.enter(state)
        ui.gaveUp()
        XCTAssertEqual(ui.adding?.note, Words.nothingAdded)
        XCTAssertEqual(ui.heard(try found("xyz", 0, 1, of: 1), state), [], "too late")
        _ = ui.find("xy")
        XCTAssertNil(ui.adding?.note)
    }

    func test_svc_16_without_an_engine_nothing_is_added_and_the_list_says_so() throws {
        let state = try service(["a"]), ui = try typed("so", state)
        XCTAssertEqual(ui.enter(state, off: Words.commandsOff), [])
        XCTAssertEqual(ui.add(.song("s1"), state, off: Words.commandsOff), [])
        XCTAssertEqual(ui.adding?.note, Words.commandsOff)
        XCTAssertEqual(ui.adding?.text, "so", "what was typed stays")
    }

    // MARK: Where it lands

    func test_svc_02_it_lands_below_the_clicked_item_and_the_next_below_the_one_before() throws {
        let ui = UIState(), state = try service(["a", "b", "c"], live: "c")
        XCTAssertNil(ui.addsBelow(state), "at the end")
        ui.look(at: "a", in: state)
        XCTAssertEqual(ui.addsBelow(state), "a")
        _ = ui.openAdding(.field)
        let one = try XCTUnwrap(added(ui.add(.song("x"), state)))
        XCTAssertEqual(one.after, "a")
        // Also before the engine has said that it is there.
        let two = try XCTUnwrap(added(ui.add(.song("y"), state)))
        XCTAssertEqual(two.after, one.id)
        XCTAssertNotEqual(two.id, one.id)
        let now = try service(["a", one.id, two.id, "b", "c"], live: "c")
        ui.follow(from: state, to: now)
        XCTAssertEqual(ui.addsBelow(now), two.id)
        // Closed and opened again the row goes on.
        ui.closeAdding()
        _ = ui.openAdding(.field)
        XCTAssertEqual(added(ui.add(.blank, now))?.after, two.id)
    }

    func test_svc_02_two_at_the_end_stand_in_the_order_they_were_added() throws {
        let ui = UIState(), state = try service(["a"])
        let one = try XCTUnwrap(added(ui.add(.song("x"), state)))
        XCTAssertEqual(one.after, "a")
        XCTAssertEqual(added(ui.add(.song("y"), state))?.after, one.id, "the engine has not answered yet")
        let now = try service(["a", one.id, "z"])
        let later = UIState()
        _ = later.add(.song("x"), state)
        later.follow(from: state, to: now)
        XCTAssertNil(ui.place.clicked)
        let empty = try service([])
        XCTAssertNil(try XCTUnwrap(added(UIState().add(.song("x"), empty))).after, "the first of an empty service")
    }

    func test_svc_02_what_was_at_the_end_lands_at_the_end_when_others_came_after_it() throws {
        let ui = UIState(), state = try service(["a"])
        let one = try XCTUnwrap(added(ui.add(.song("x"), state)))
        let now = try service(["a", one.id, "z"])
        ui.follow(from: state, to: now)
        XCTAssertEqual(added(ui.add(.song("y"), now))?.after, "z")
    }

    /// Taken out again, as ⌘Z will: below the one before it, then the clicked item, then the end.
    func test_svc_02_after_a_removal_the_next_lands_where_the_removed_one_stood() throws {
        let ui = UIState(), state = try service(["a", "b"])
        ui.look(at: "a", in: state)
        let one = try XCTUnwrap(added(ui.add(.song("x"), state))), two = try XCTUnwrap(added(ui.add(.song("y"), state)))
        let both = try service(["a", one.id, two.id, "b"]), first = try service(["a", one.id, "b"])
        ui.follow(from: state, to: both)
        ui.follow(from: both, to: first)
        XCTAssertEqual(ui.addsBelow(first), one.id)
        ui.follow(from: first, to: state)
        XCTAssertEqual(ui.addsBelow(state), "a")
        let none = try service(["b"])
        ui.follow(from: state, to: none)
        XCTAssertNil(ui.addsBelow(none))
    }

    func test_svc_02_the_live_item_counts_when_it_was_clicked_until_the_service_leaves_it() throws {
        let ui = UIState(), state = try service(["a", "b", "c"], live: "b")
        XCTAssertNil(ui.addsBelow(state), "live alone is not clicked")
        ui.look(at: "b", in: state)
        XCTAssertEqual(ui.addsBelow(state), "b")
        // A song off the list does not move the service.
        let off = try service(["a", "b", "c"], live: "off", ["off_list": ["id": "off", "kind": "song", "title": "Off", "slides": [["label": "V1", "text": "x"]]] as [String: Any],
                                                           "service_place": place("b")])
        ui.follow(from: state, to: off)
        XCTAssertEqual(ui.addsBelow(off), "b")
        let next = try service(["a", "b", "c"], live: "c")
        ui.follow(from: off, to: next)
        XCTAssertNil(ui.addsBelow(next))
    }

    func test_svc_02_what_ends_the_clicked_place() throws {
        let state = try service(["a", "b", "c"], live: "c")
        func clicked() -> UIState { let ui = UIState(); ui.look(at: "a", in: state); return ui }
        let live = clicked()
        live.goToLive()
        XCTAssertNil(live.addsBelow(state))
        let cross = clicked()
        cross.toTheEnd()
        XCTAssertNil(cross.addsBelow(state))
        XCTAssertEqual(cross.looking, "a", "the slides still show it")
        let on = clicked()
        on.follow(from: state, to: try service(["a", "b", "c"], live: "a"))
        XCTAssertNil(on.addsBelow(state), "it came on")
        let other = clicked()
        other.follow(from: state, to: try service(["a"], id: "evening"))
        XCTAssertNil(other.addsBelow(state))
        let again = clicked()
        again.look(at: "b", in: state)
        XCTAssertEqual(again.addsBelow(state), "b")
    }

    /// The speaker's clicker brings the clicked item on while songs are being added below it: the order stays.
    func test_svc_02_a_row_goes_on_when_its_item_comes_on_until_the_list_closes() throws {
        let ui = UIState(), state = try service(["a", "b", "c"], live: "c")
        ui.look(at: "a", in: state)
        _ = ui.openAdding(.field)
        let one = try XCTUnwrap(added(ui.add(.song("x"), state)))
        let now = try service(["a", one.id, "b", "c"], live: "a")
        ui.follow(from: state, to: now)
        XCTAssertEqual(ui.addsBelow(now), one.id)
        ui.closeAdding()
        XCTAssertNil(ui.addsBelow(now))
    }

    func test_svc_02_what_was_sent_to_an_engine_that_went_is_no_place() throws {
        let ui = UIState(), state = try service(["a", "b"])
        ui.look(at: "a", in: state)
        _ = ui.add(.song("x"), state)
        ui.addingLost()
        XCTAssertEqual(ui.addsBelow(state), "a")
    }

    // MARK: SVC-13

    func test_svc_13_add_below_adds_there_until_its_list_closes() throws {
        let ui = UIState(), state = try service(["a", "b", "c"])
        ui.look(at: "a", in: state)
        _ = ui.openAdding(.item("b"))
        XCTAssertEqual(ui.addsBelow(state), "b")
        let heading = try XCTUnwrap(added(ui.add(.heading("Prayer"), state)))
        XCTAssertEqual(heading.after, "b")
        XCTAssertEqual(added(ui.add(.blank, state))?.after, heading.id)
        ui.closeAdding()
        XCTAssertEqual(ui.addsBelow(state), "a", "the clicked one counts again")
        _ = ui.openAdding(.plus)
        XCTAssertEqual(ui.addsBelow(state), "a")
    }

    // MARK: SVC-16, the keys

    private func key(_ code: UInt16, _ characters: String, _ flags: NSEvent.ModifierFlags = [], held: Bool = false, in window: NSWindow) throws -> NSEvent {
        try XCTUnwrap(NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: flags, timestamp: ProcessInfo.processInfo.systemUptime,
                                       windowNumber: window.windowNumber, context: nil, characters: characters, charactersIgnoringModifiers: characters,
                                       isARepeat: held, keyCode: code))
    }

    func test_svc_16_the_keys_are_the_lists_while_it_is_open() throws {
        let state = try service(["a", "b"]), ui = try typed("so", state)
        var sent: [Command] = []
        let keys = LiveKeys(ui: ui) { sent.append($0) }
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 300, height: 100), styleMask: .borderless, backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        defer { window.close() }
        let field = NSTextView(frame: CGRect(x: 0, y: 0, width: 300, height: 100))
        window.contentView?.addSubview(field)
        func press(_ code: UInt16, _ characters: String, _ flags: NSEvent.ModifierFlags = [], held: Bool = false) throws -> Bool {
            keys.handle(try key(code, characters, flags, held: held, in: window), in: window, state: state)
        }
        // Even when the field has lost the keys for a moment: no letter, space, arrow, digit or full stop is a live command.
        for (code, characters) in [(49, " "), (124, "\u{F703}"), (123, "\u{F702}"), (9, "v"), (18, "1"), (47, ".")] as [(UInt16, String)] {
            XCTAssertTrue(try press(code, characters), "\(code)")
        }
        XCTAssertEqual(sent, [])
        window.makeFirstResponder(field)
        XCTAssertFalse(try press(49, " "), "typed in the field")
        XCTAssertFalse(try press(124, "\u{F703}"), "moves the cursor")
        XCTAssertTrue(try press(48, "\t"), "Tab does not take the keys out of the field")
        XCTAssertTrue(try press(48, "\u{19}", .shift))
        XCTAssertEqual(sent, [])
        // ⇧⌘Return does nothing at all.
        XCTAssertTrue(try press(36, "\r", [.command, .shift]))
        XCTAssertEqual(sent, [])
        // ↓ chooses, ⌘Return adds as Enter does; held it counts once.
        XCTAssertTrue(try press(125, "\u{F701}"))
        XCTAssertEqual(ui.adding?.chosen, "s0")
        XCTAssertTrue(try press(36, "\r", .command, held: true))
        XCTAssertEqual(sent, [])
        XCTAssertTrue(try press(36, "\r", .command))
        XCTAssertEqual(added(sent)?.new, .song("s0"))
        // The clicker and the clears work as always.
        sent = []
        XCTAssertTrue(try press(121, "\u{F72D}"))
        XCTAssertTrue(try press(116, "\u{F72C}"))
        XCTAssertTrue(try press(120, "\u{F705}"))
        XCTAssertEqual(sent, [.go, .back, .clearSlide])
        // Esc empties, then closes, and only then the keys are the service's again.
        sent = []
        _ = ui.find("mo")
        XCTAssertTrue(try press(53, "\u{1B}"))
        XCTAssertEqual(ui.adding?.text, "")
        XCTAssertEqual(sent, [.findSongs("", from: 0)])
        XCTAssertTrue(try press(53, "\u{1B}"))
        XCTAssertNil(ui.adding)
        window.makeFirstResponder(nil)
        sent = []
        XCTAssertTrue(try press(49, " "))
        XCTAssertEqual(sent, [.go])
    }

    func test_svc_16_a_key_of_an_input_method_is_its_own() throws {
        let state = try service(["a"]), ui = try typed("so", state)
        var sent: [Command] = []
        let keys = LiveKeys(ui: ui) { sent.append($0) }
        let window = NSWindow(contentRect: CGRect(x: 0, y: 0, width: 300, height: 100), styleMask: .borderless, backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        defer { window.close() }
        let field = NSTextView(frame: CGRect(x: 0, y: 0, width: 300, height: 100))
        window.contentView?.addSubview(field)
        window.makeFirstResponder(field)
        field.setMarkedText("か", selectedRange: NSRange(location: 1, length: 0), replacementRange: NSRange(location: NSNotFound, length: 0))
        XCTAssertFalse(keys.handle(try key(36, "\r", in: window), in: window, state: state))
        XCTAssertEqual(sent, [])
    }

    // MARK: The window

    private let zones = Zones(width: 1280)
    /// The place in the bottom bar where the field is, and the + above the service.
    private var field: (x: CGFloat, y: CGFloat) { (60, 800 - zones.bottom + 10 + 18) }
    private var plus: (x: CGFloat, y: CGFloat) { (zones.rail + 1 + zones.service - 13, zones.status + 1 + 11) }

    private func online(_ state: String) async throws -> (FakeEngine, EngineClient, Task<Void, Never>) {
        let fake = try FakeEngine(greeting: state)
        let engine = EngineClient(port: fake.port, retry: 0.05), task = Task { await engine.run() }
        await eventually("online") { engine.link == .online && engine.state != nil }
        return (fake, engine, task)
    }
    private func answer(_ text: String, _ songs: Int) throws -> String {
        let all = (0..<songs).map { ["id": "s\($0)", "title": "Lantern \($0)", "key": "G"] }
        return String(decoding: try JSONSerialization.data(withJSONObject: ["v": 1, "type": "songs_found", "text": text, "from": 0, "total": songs, "songs": all] as [String: Any]), as: UTF8.self)
    }

    func test_svc_02_a_click_in_the_bottom_bar_opens_the_list_with_the_keys_in_its_field() async throws {
        let (fake, engine, task) = try await online(text(["a", "b"], live: "a"))
        defer { task.cancel(); fake.stop() }
        let ui = UIState(), desk = Desk(engine, ui)
        defer { desk.close() }
        try desk.click(field.x, field.y)
        XCTAssertEqual(ui.adding?.from, .field)
        await eventually("asked") { fake.heard.contains(Command.findSongs("", from: 0).text) }
        desk.wait { (desk.window.firstResponder as? NSText)?.isEditable == true }
        XCTAssertEqual((desk.window.firstResponder as? NSText)?.isEditable, true, "one types at once")
        let before = try desk.picture()
        fake.say(try answer("", 20))
        await eventually("there") { ui.adding?.songs.count == 20 }
        desk.wait()
        let above = CGRect(x: zones.rail + zones.service + 12, y: 800 - zones.bottom - 250, width: 300, height: 240)
        let after = try desk.picture()
        XCTAssertGreaterThan(after.count(0xD8DADC, in: above), before.count(0xD8DADC, in: above) + 100, "the songs stand above the field")
        // A click on a song adds it, and the field keeps the keys.
        try desk.click(zones.rail + zones.service + 150, 800 - zones.bottom - 100)
        await eventually("added") { fake.heard.contains { $0.contains(#""cmd":"add""#) } }
        XCTAssertEqual((desk.window.firstResponder as? NSText)?.isEditable, true)
        XCTAssertNotNil(ui.adding, "the list stays")
        XCTAssertFalse(fake.heard.contains { $0.contains(#""cmd":"slide""#) || $0.contains(#""cmd":"go""#) })
        // A click elsewhere closes it and does what it always does.
        try desk.click(zones.rail + 100, zones.status + 24 + 49 + 24)
        XCTAssertNil(ui.adding)
        XCTAssertEqual(ui.looking, "b")
        XCTAssertNotEqual((desk.window.firstResponder as? NSText)?.isEditable, true, "the keys are the service's again")
    }

    func test_svc_13_the_plus_opens_the_same_list_there() async throws {
        let (fake, engine, task) = try await online(text(["a", "b"]))
        defer { task.cancel(); fake.stop() }
        let ui = UIState(), desk = Desk(engine, ui)
        defer { desk.close() }
        try desk.click(plus.x, plus.y)
        XCTAssertEqual(ui.adding?.from, .plus)
        desk.wait { (desk.window.firstResponder as? NSText)?.isEditable == true }
        XCTAssertEqual((desk.window.firstResponder as? NSText)?.isEditable, true)
    }

    /// In a long service what was added at the end comes into view.
    func test_svc_02_the_service_scrolls_to_what_was_added() throws {
        let engine = EngineClient(port: 0), ui = UIState()
        let ids = (0..<40).map { "i\($0)" }
        engine.receive(try text(ids, live: "i0"))
        let desk = Desk(engine, ui)
        defer { desk.close() }
        let state = try XCTUnwrap(engine.state)
        let new = try XCTUnwrap(added(ui.add(.blank, state)))
        let list = CGRect(x: zones.rail + 1, y: zones.status + 24, width: 3, height: 560), green: UInt32 = 0x46A758
        XCTAssertGreaterThan(try desk.picture().count(green, in: list), 50)
        engine.receive(try text(ids + [new.id], live: "i0"))
        desk.wait()
        XCTAssertEqual(try desk.picture().count(green, in: list), 0, "the live one is out of sight for now")
        engine.receive(try text(ids + [new.id], live: "i1"))
        desk.wait()
        XCTAssertGreaterThan(try desk.picture().count(green, in: list), 50, "UI-07: what comes on is in view")
    }

    // MARK: Beside the service

    /// What is added is seen to come (SVC-02, 13): the open list leaves every row of the service as it was, wherever it opens.
    func test_svc_02_the_open_list_never_lies_over_the_service() throws {
        let ids = (0..<20).map { "i\($0)" }
        for width in [1280, 1440] as [CGFloat] {
            let engine = EngineClient(port: 0), ui = UIState(), zones = Zones(width: width)
            engine.receive(try text(ids, live: "i0"))
            let desk = Desk(engine, ui, width: width)
            defer { desk.close() }
            let rows = CGRect(x: zones.rail + 1, y: zones.status + 1 + 24, width: zones.service, height: 800 - zones.status - zones.bottom - 28)
            let beside = CGRect(x: zones.rail + zones.service + 2, y: zones.status + 1, width: 420, height: 800 - zones.status - 2)
            let before = try desk.picture()
            for from in [.field, .plus, .item("i1"), .item("i10")] as [Adding.From] {
                _ = ui.openAdding(from)
                _ = ui.heard(try found("", 0, 50, of: 120), try XCTUnwrap(engine.state))
                desk.wait()
                let open = try desk.picture()
                XCTAssertEqual(open.differing(from: before, in: rows), 0, "\(from) at \(width)")
                XCTAssertGreaterThan(open.differing(from: before, in: beside), 2000, "it is there: \(from) at \(width)")
                ui.closeAdding()
                desk.wait()
            }
        }
    }

    /// The list stays where it opened, also when an add scrolls the service and the right-clicked row is long out of sight.
    func test_svc_02_the_open_list_stays_where_it_opened() throws {
        for row in ["i3", "i9"] {
            var ids = (0..<40).map { "i\($0)" }
            let engine = EngineClient(port: 0), ui = UIState()
            engine.receive(try text(ids, live: "i0"))
            let desk = Desk(engine, ui)
            defer { desk.close() }
            _ = ui.openAdding(.item(row))
            desk.wait { field(in: desk.window) != nil }
            let opened = try XCTUnwrap(field(in: desk.window))
            var at = try XCTUnwrap(ids.firstIndex(of: row))
            for _ in 0..<25 {
                let new = try XCTUnwrap(added(ui.add(.blank, try XCTUnwrap(engine.state))))
                at += 1
                ids.insert(new.id, at: at)
                engine.receive(try text(ids, live: "i0"))
                desk.wait(0.05)
            }
            desk.wait()
            XCTAssertEqual(field(in: desk.window), opened, row)
        }
    }

    /// ⌘F's list stands beside the service; between it and the service is elsewhere.
    func test_svc_16_a_click_beside_the_field_and_under_the_list_closes_it() throws {
        let engine = EngineClient(port: 0), ui = UIState()
        engine.receive(try text((0..<20).map { "i\($0)" }, live: "i0"))
        let desk = Desk(engine, ui)
        defer { desk.close() }
        _ = ui.openAdding(.field)
        desk.wait { field(in: desk.window) != nil }
        try desk.click(zones.rail + 100, zones.status + 24 + 49 * 8 + 24)
        XCTAssertNil(ui.adding)
        XCTAssertEqual(ui.looking, "i8", "and the row under it got the click")
    }

    /// Where the field that is typed in stands, in the window.
    private func field(in window: NSWindow) -> CGRect? {
        func find(_ view: NSView) -> NSTextField? {
            if let text = view as? NSTextField, text.isEditable { return text }
            return view.subviews.lazy.compactMap(find).first
        }
        return window.contentView.flatMap(find).map { $0.convert($0.bounds, to: nil) }
    }
}
