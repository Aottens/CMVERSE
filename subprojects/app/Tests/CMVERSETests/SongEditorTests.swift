import AppKit
import XCTest
@testable import CMVERSE

/// SNG-05, SNG-01: the song editor on the *Songs* page. The engine reads the text, breaks it and saves it; the app holds what is
/// typed and shows what the engine answers. Every song here is made up.
@MainActor final class SongEditorTests: XCTestCase {
    nonisolated(unsafe) static let morning: [String: Any] = [
        "id": "morning", "title": "Morning Over Water", "other_titles": ["Over Water", "Morning; again"], "authors": ["A. Maker", "B. Writer"],
        "copyright": "© 2026 A. Maker", "ccli": "7000001", "language": "English", "key": "G", "tempo": 72, "tags": ["quiet"],
        "notes": "Begin softly.\nNo drums.", "layout": "full", "arrangements": ["Standard": "V1 C"], "later": ["a": 1],
        "text": "[Verse 1]\nThe morning comes\n\n[Chorus]\nSing", "translations": ["Dutch": "[Verse 1]\nDe morgen komt\n\n[Chorus]"]]

    static func message(_ song: [String: Any] = morning) throws -> String {
        String(decoding: try JSONSerialization.data(withJSONObject: ["v": 1, "type": "song", "song": song]), as: UTF8.self)
    }
    static func broken(_ slides: [(String, String)], song: String = "morning", refused: String? = nil) throws -> String {
        let all = slides.map { ["label": $0.0, "text": $0.1] }
        return String(decoding: try JSONSerialization.data(withJSONObject:
            ["v": 1, "type": "broken", "song": song, "slides": all, "refused": refused ?? NSNull()] as [String: Any]), as: UTF8.self)
    }
    static func draft(_ song: [String: Any] = morning) throws -> SongDraft {
        let json = try JSONDecoder().decode(EngineState.JSON.self, from: JSONSerialization.data(withJSONObject: song))
        return try XCTUnwrap(SongDraft(json))
    }
    /// The song in a command, as the engine reads it.
    static func song(_ command: Command) throws -> NSDictionary {
        let sent = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(command.text.utf8)) as? NSDictionary)
        return try XCTUnwrap(sent["song"] as? NSDictionary)
    }
    private let songs: [[String: Any]] = [["id": "morning", "title": "Morning Over Water", "key": "G"], ["id": "dawn", "title": "Dawn Chorus", "key": NSNull()]]

    // MARK: What is typed

    func test_sng_05_the_commands_of_the_editor() throws {
        let open = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(Command.openSong("morning").text.utf8)) as? NSDictionary)
        XCTAssertEqual(open, ["v": 1, "cmd": "open_song", "song": "morning"])
        var draft = try Self.draft()
        for (command, name) in [(draft.breaking, "break_song"), (draft.save(), "song")] {
            let sent = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(command.text.utf8)) as? NSDictionary)
            XCTAssertEqual(sent["cmd"] as? String, name)
            XCTAssertEqual(sent["song"] as? NSDictionary, Self.morning as NSDictionary, "as it came, also what this app does not know")
        }
    }

    func test_sng_01_every_field_is_typed() throws {
        var draft = try Self.draft()
        XCTAssertEqual(SongDraft.Field.allCases.map { draft[$0] }, [
            "Morning Over Water", "Over Water; Morning; again", "A. Maker; B. Writer", "© 2026 A. Maker", "7000001", "English", "G", "72", "quiet",
            "Begin softly.\nNo drums."])
        XCTAssertFalse(draft.changed)
        draft[.title] = "Evening"
        draft[.otherTitles] = "Over Water; At Sea;  "
        draft[.authors] = "C. Example"
        draft[.key] = "F#m"
        draft[.tempo] = "9x0"
        draft[.tags] = "easter; quiet"
        draft[.notes] = ""
        draft.layout = "lower"
        draft.text = "V1:\nThe evening"
        XCTAssertTrue(draft.changed)
        XCTAssertEqual(draft[.tempo], "90", "digits only")
        XCTAssertEqual(draft[.otherTitles], "Over Water; At Sea;  ", "as typed, or a space could never be typed")
        let song = try Self.song(draft.breaking)
        var expected = Self.morning
        expected.merge(["title": "Evening", "other_titles": ["Over Water", "At Sea"], "authors": ["C. Example"], "key": "F#m", "tempo": 90,
                        "tags": ["easter", "quiet"], "notes": "", "layout": "lower", "text": "V1:\nThe evening"]) { $1 }
        XCTAssertEqual(song, expected as NSDictionary)
    }

    func test_sng_01_an_empty_key_tempo_and_layout_are_none() throws {
        var draft = try Self.draft()
        draft[.key] = " "
        draft[.tempo] = ""
        draft.layout = nil
        let song = try Self.song(draft.breaking)
        for key in ["key", "tempo", "layout"] { XCTAssertEqual(song[key] as? NSNull, NSNull(), key) }
        // A song with only its title and a text, as the engine sends one without fields.
        let short = try Self.draft(["id": "s", "title": "Short", "text": ""])
        XCTAssertEqual(short[.key], "")
        XCTAssertNil(short.layout)
        XCTAssertNil(SongDraft(.object(["id": .string("s")])), "no song")
    }

    /// A save is done when the engine says so: until then, and when it refuses, the changes count as not saved.
    func test_sng_05_a_draft_is_saved_when_the_engine_says_so() throws {
        var draft = try Self.draft()
        draft.text += "\nmore"
        _ = draft.save()
        XCTAssertTrue(draft.changed, "sent, not saved yet")
        draft.saved()
        XCTAssertFalse(draft.changed)
        draft.text += "\nand more"
        _ = draft.save()
        draft.text += "\nand still more"
        draft.saved()
        XCTAssertTrue(draft.changed, "typed after the save")
        draft.revert()
        XCTAssertEqual(draft.text, "[Verse 1]\nThe morning comes\n\n[Chorus]\nSing\nmore\nand more", "back to what was saved last")
        XCTAssertFalse(draft.changed)
        // Back to before a Save that is still on its way: the engine has the other text, so this one is not saved.
        let before = draft.text
        draft.text = "V1:\nSent"
        _ = draft.save()
        draft.revert()
        draft.saved()
        XCTAssertEqual(draft.text, before)
        XCTAssertTrue(draft.changed)
    }

    // MARK: Which song is open

    func test_sng_05_the_song_chosen_opens_when_the_engine_gives_it() throws {
        let ui = UIState()
        ui.go(.page(.songs))
        ui.go(.song("morning"))
        XCTAssertEqual(ui.song, "morning")
        XCTAssertNil(ui.songDraft, "not before the engine gave it")
        ui.took(try Self.draft(["id": "dawn", "title": "Dawn Chorus", "text": ""]))
        XCTAssertNil(ui.songDraft, "another one than the one chosen")
        ui.took(try Self.draft())
        XCTAssertEqual(ui.songDraft?.id, "morning")
        // The answer to a save confirms it and leaves what is typed as it is.
        ui.songDraft?.text = "V1:\nTyped"
        _ = ui.songDraft?.save()
        ui.took(try Self.draft(Self.morning.merging(["text": "[Verse 1]\nTyped"]) { $1 }))
        XCTAssertEqual(ui.songDraft?.text, "V1:\nTyped")
        XCTAssertEqual(ui.songDraft?.changed, false)
    }

    func test_sng_05_another_song_or_page_asks_before_it_drops_what_was_typed() throws {
        let ui = UIState()
        ui.go(.page(.songs))
        ui.go(.song("morning"))
        ui.took(try Self.draft())
        ui.go(.song("dawn"))
        XCTAssertNil(ui.asking, "nothing typed")
        XCTAssertEqual(ui.song, "dawn")
        ui.go(.song("morning"))
        ui.songDraft?.text = "V1:\nTyped"
        for away in [UIState.Away.song("dawn"), .page(.service)] {
            ui.go(away)
            XCTAssertEqual(ui.asking, away)
            XCTAssertEqual(ui.song, "morning", "nothing moved yet")
            ui.stay()
            XCTAssertEqual(ui.songDraft?.text, "V1:\nTyped")
        }
        ui.go(.song("morning"))
        XCTAssertNil(ui.asking, "the song that is open")
        ui.go(.song("dawn"))
        ui.leave()
        XCTAssertEqual(ui.song, "dawn")
        XCTAssertNotEqual(ui.songDraft?.changed, true, "what was typed is gone")
        ui.took(try Self.draft(["id": "dawn", "title": "Dawn Chorus", "text": ""]))
        XCTAssertEqual(ui.songDraft?.id, "dawn")
        ui.songDraft?.text = "V1:\nTyped"
        ui.go(.page(.service))
        ui.leave()
        XCTAssertEqual(ui.page, .service)
        XCTAssertNil(ui.songDraft)
    }

    /// The one that is left stays in sight until the engine gives the next, however long that takes: it takes no typing that would be lost.
    func test_sng_05_a_song_that_is_left_takes_no_typing() throws {
        let ui = UIState()
        ui.go(.page(.songs))
        ui.go(.song("morning"))
        ui.took(try Self.draft())
        ui.type(in: "morning") { $0.text = "V1:\nTyped" }
        XCTAssertEqual(ui.songDraft?.text, "V1:\nTyped")
        ui.go(.song("dawn"))
        ui.leave()
        ui.type(in: "morning") { $0.text = "V1:\nToo late" }
        XCTAssertEqual(ui.songDraft?.changed, false)
        ui.took(try Self.draft(["id": "dawn", "title": "Dawn Chorus", "text": ""]))
        ui.type(in: "morning") { $0.text = "V1:\nToo late" }
        XCTAssertEqual(ui.songDraft?.text, "")
    }

    /// SNG-04: a search that no longer finds the open song takes its row away, never what is typed.
    func test_sng_05_a_search_leaves_the_open_song_open() throws {
        let ui = UIState()
        ui.go(.page(.songs))
        ui.go(.song("morning"))
        ui.took(try Self.draft())
        ui.songDraft?.text = "V1:\nTyped"
        let all = try decoded(changed(["songs": songs]))
        ui.follow(from: all, to: try decoded(changed(["songs": songs, "search": "dawn", "found": ["dawn"]])))
        XCTAssertEqual(ui.songDraft?.text, "V1:\nTyped")
        XCTAssertEqual(ui.openSong, "morning", "its row is still the open one when the list has it again")
        ui.type(in: "morning") { $0.text = "V1:\nTyped on" }
        XCTAssertEqual(ui.songDraft?.text, "V1:\nTyped on")
        ui.go(.song("dawn"))
        XCTAssertEqual(ui.asking, .song("dawn"))
    }

    // MARK: The page

    /// The page with the song open on a connection that lives.
    private func open() async throws -> (FakeEngine, EngineClient, UIState, Desk, Task<Void, Never>) {
        let fake = try FakeEngine(greeting: try changed(["songs": songs, "search": ""]))
        let engine = EngineClient(port: fake.port, retry: 0.05)
        let run = Task { await engine.run() }
        await eventually("a state") { engine.state != nil }
        let ui = UIState()
        ui.go(.page(.songs))
        let desk = Desk(engine, ui)
        ui.go(.song("morning"))
        await eventually("the page asks for the song") { fake.heard.contains(Command.openSong("morning").text) }
        fake.say(try Self.message())
        await eventually("the song is open") { ui.songDraft != nil }
        return (fake, engine, ui, desk, run)
    }

    private struct NoTextView: Error {}
    /// The song's text; `small` is the notes. A plain error: a test may ask again.
    private func textView(_ desk: Desk, small: Bool = false) throws -> NSTextView {
        var views: [NSView] = [desk.window.contentView].compactMap { $0 }, found: [NSTextView] = []
        while let v = views.popLast() {
            if let text = v as? NSTextView, text.isEditable, !text.isFieldEditor { found.append(text) }
            views += v.subviews
        }
        found.sort { $0.visibleRect.height > $1.visibleRect.height }
        guard let text = small ? (found.count > 1 ? found.last : nil) : found.first else { throw NoTextView() }
        return text
    }

    private static func breaks(_ fake: FakeEngine) -> [String] {
        fake.heard.compactMap { heard in
            let sent = (try? JSONSerialization.jsonObject(with: Data(heard.utf8))) as? [String: Any]
            return sent?["cmd"] as? String == "break_song" ? (sent?["song"] as? [String: Any])?["text"] as? String : nil
        }
    }

    func test_sng_05_every_change_of_the_text_asks_for_its_slides() async throws {
        let (fake, _, ui, desk, run) = try await open()
        defer { run.cancel(); fake.stop(); desk.close() }
        desk.wait { Self.breaks(fake).count == 1 }
        XCTAssertEqual(Self.breaks(fake), [try Self.draft().text], "as soon as it is open")
        desk.wait { (try? self.textView(desk)) != nil }
        let text = try textView(desk)
        XCTAssertEqual(text.string, try Self.draft().text)
        XCTAssertTrue(desk.window.makeFirstResponder(text))
        text.setSelectedRange(NSRange(location: (text.string as NSString).length, length: 0))
        for typed in ["a", "b"] { text.insertText(typed, replacementRange: text.selectedRange()); desk.wait(0.05) }
        let now = try Self.draft().text + "ab"
        desk.wait { Self.breaks(fake).last == now }
        XCTAssertEqual(ui.songDraft?.text, now)
        XCTAssertEqual(Self.breaks(fake).last, now)
    }

    /// Notes have lines: Return makes one, and the letter after it does not replace the whole note.
    func test_sng_01_return_makes_a_new_line_in_the_notes() async throws {
        let (fake, _, ui, desk, run) = try await open()
        defer { run.cancel(); fake.stop(); desk.close() }
        desk.wait { (try? self.textView(desk, small: true)) != nil }
        let notes = try textView(desk, small: true)
        XCTAssertTrue(desk.window.makeFirstResponder(notes))
        notes.setSelectedRange(NSRange(location: 13, length: 0))
        notes.doCommand(by: #selector(NSResponder.insertNewline(_:)))
        desk.wait(0.05)
        notes.insertText("x", replacementRange: NSRange(location: NSNotFound, length: 0))
        desk.wait(0.05)
        XCTAssertEqual(ui.songDraft?[.notes], "Begin softly.\nx\nNo drums.")
    }

    /// In the middle of the text each letter stands after the one before it: the cursor never jumps.
    func test_sng_05_typing_in_the_middle_keeps_the_cursor() async throws {
        let (fake, _, ui, desk, run) = try await open()
        defer { run.cancel(); fake.stop(); desk.close() }
        desk.wait { (try? self.textView(desk)) != nil }
        let text = try textView(desk)
        XCTAssertTrue(desk.window.makeFirstResponder(text))
        text.setSelectedRange(NSRange(location: 9, length: 0))
        for typed in ["a", "b", "\n", "c"] {
            text.insertText(typed, replacementRange: NSRange(location: NSNotFound, length: 0))
            desk.wait(0.05)
        }
        XCTAssertEqual(ui.songDraft?.text, "[Verse 1]ab\nc\nThe morning comes\n\n[Chorus]\nSing")
        XCTAssertEqual(text.selectedRange(), NSRange(location: 13, length: 0))
    }

    /// The live keys leave the text alone: Space, the arrows, the letters of the parts and Enter with *Prepare* on (FIX-41).
    func test_sng_05_typing_in_the_text_is_no_live_key() async throws {
        let (fake, engine, ui, desk, run) = try await open()
        defer { run.cancel(); fake.stop(); desk.close() }
        desk.wait { (try? self.textView(desk)) != nil }
        XCTAssertTrue(desk.window.makeFirstResponder(try textView(desk)))
        ui.prepare = true
        var sent: [Command] = []
        let keys = LiveKeys(ui: ui) { sent.append($0) }
        for (characters, code) in [(" ", 49), ("\u{F703}", 124), ("\u{F702}", 123), ("v", 9), ("1", 18), ("c", 8), ("\r", 36)] as [(String, UInt16)] {
            let event = try XCTUnwrap(NSEvent.keyEvent(
                with: .keyDown, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: desk.window.windowNumber,
                context: nil, characters: characters, charactersIgnoringModifiers: characters, isARepeat: false, keyCode: code))
            XCTAssertFalse(keys.handle(event, in: desk.window, state: engine.state), "\(code) is the text's")
        }
        XCTAssertEqual(sent, [])
    }

    /// The slides stand beside the text as the engine broke them; those of another song never do.
    func test_sng_05_the_slides_stand_beside_the_text() async throws {
        let (fake, engine, _, desk, run) = try await open()
        defer { run.cancel(); fake.stop(); desk.close() }
        let zones = Zones(width: 1280)
        let right = 1280 - zones.screens - 1
        let beside = CGRect(x: right - 188, y: 300, width: 183, height: 300)
        func words() throws -> Int {
            let seen = try desk.picture()   // the labels and the words, in the colours of the service's slides
            return seen.count(0xD8DADC, in: beside) + seen.count(0x8A8E93, in: beside)
        }
        desk.wait { (try? words()) != nil }
        let none = try words()
        fake.say(try Self.broken([("V1", "Not these words")], song: "dawn"))
        await eventually("another song's slides") { engine.broken?.song == "dawn" }
        desk.wait()
        XCTAssertEqual(try words(), none, "another song's")
        fake.say(try Self.broken((1...8).map { ("V\($0)", "The morning comes\nand every window") }))
        await eventually("the slides") { engine.broken?.song == "morning" }
        desk.wait { ((try? words()) ?? 0) > none + 10 }
        XCTAssertGreaterThan(try words(), none + 10)
    }

    /// *Save* is off with the reason: nothing changed, or what the engine says it would refuse.
    func test_sng_01_save_is_off_with_the_reason() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["songs": songs]))
        var draft = try Self.draft()
        XCTAssertEqual(engine.saveOff(draft), Words.nothingToSave)
        draft.text += "x"
        XCTAssertNil(engine.saveOff(draft))
        engine.receive(try Self.broken([], refused: "A song needs a title."))
        XCTAssertEqual(engine.saveOff(draft), "A song needs a title.")
        engine.receive(try Self.broken([], song: "dawn", refused: "A song needs a title."))
        XCTAssertNil(engine.saveOff(draft), "that was another song")
    }

    // MARK: Arrangements (SNG-03)

    func test_sng_03_arrangements_are_typed_with_standard_first() throws {
        var draft = try Self.draft(Self.morning.merging(["arrangements": ["Standard": "V1 C", "Short": "C"]]) { $1 })
        XCTAssertEqual(draft.arrangements, ["Standard", "Short"])
        XCTAssertEqual(draft.arrangement, "Standard")
        XCTAssertEqual(draft.order, "V1 C")
        draft.arrangement = "Short"
        XCTAssertFalse(draft.changed, "only looked at")
        draft.order = "C  V1 "
        XCTAssertTrue(draft.changed)
        XCTAssertFalse(draft.addArrangement(" "), "no name")
        XCTAssertFalse(draft.addArrangement("short"), "taken")
        XCTAssertTrue(draft.addArrangement(" Advent "))
        XCTAssertEqual(draft.arrangement, "Advent")
        XCTAssertEqual(draft.order, "")
        XCTAssertEqual(draft.arrangements, ["Standard", "Advent", "Short"])
        XCTAssertEqual(try Self.song(draft.breaking)["arrangements"] as? [String: String], ["Standard": "V1 C", "Short": "C  V1 ", "Advent": ""])
        draft.removeArrangement()
        XCTAssertEqual(draft.arrangement, "Standard")
        XCTAssertEqual(draft.arrangements, ["Standard", "Short"])
        draft.removeArrangement()
        XCTAssertEqual(draft.arrangements, ["Standard", "Short"], "Standard is every song's")
        draft.arrangement = "Short"
        draft.addArrangement("Advent")
        draft.revert()
        XCTAssertEqual(draft.arrangement, "Standard", "the one looked at is gone")
        // An older engine names no Standard: every song has one.
        XCTAssertEqual(try Self.draft(["id": "s", "title": "Short", "text": ""]).arrangements, ["Standard"])
    }

    /// The parts are dragged into the order, along it and out of it; an empty line is the order of the text, so a drag begins with that.
    func test_sng_03_arrangements_are_dragged() throws {
        var draft = try Self.draft()
        let parts = ["V1", "C", "B"]
        XCTAssertEqual(draft.ordered(parts), ["V1", "C"])
        draft.drop(.part("B"), at: 1, parts)
        XCTAssertEqual(draft.order, "V1 B C")
        draft.drop(.part("C"), at: 3, parts)
        XCTAssertEqual(draft.order, "V1 B C C", "at the end")
        draft.drop(.placed(0), at: 3, parts)
        XCTAssertEqual(draft.order, "B C V1 C", "before the one it is dropped on")
        draft.drop(.placed(3), at: 0, parts)
        XCTAssertEqual(draft.order, "C B C V1")
        draft.drop(.placed(0), at: 4, parts)
        XCTAssertEqual(draft.order, "B C V1 C")
        for (what, at) in [(SongDraft.Chip.placed(9), 0), (.placed(1), 1), (.placed(1), 2), (.part("V1"), 9)] {
            draft.drop(what, at: at, parts)
            XCTAssertEqual(draft.order, "B C V1 C", "\(what) at \(at) moves nothing")
        }
        draft.takeOut(1, parts)
        XCTAssertEqual(draft.order, "B V1 C")
        draft.order = "  "
        XCTAssertEqual(draft.ordered(parts), parts)
        draft.drop(.placed(2), at: 0, parts)
        XCTAssertEqual(draft.order, "B V1 C")
    }

    /// What the engine names of the arrangement that is open, in its words.
    func test_sng_03_the_notes_are_those_of_the_open_arrangement() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["songs": songs]))
        var draft = try Self.draft(Self.morning.merging(["arrangements": ["Standard": "V1 V9", "Short": "C"]]) { $1 })
        draft.text += "x"
        let notes = [["text": "This song has no V9.", "arrangement": "Standard"], ["text": "C is not sung in this arrangement.", "arrangement": "Standard"],
                     ["text": "V1 is not sung in this arrangement.", "arrangement": "Short"]]
        let message: [String: Any] = ["v": 1, "type": "broken", "song": "morning", "slides": [], "refused": NSNull(), "labels": ["V1", "C"], "notes": notes]
        engine.receive(String(decoding: try JSONSerialization.data(withJSONObject: message), as: UTF8.self))
        XCTAssertEqual(engine.broken?.labels, ["V1", "C"])
        XCTAssertEqual(engine.orderNotes(draft), ["This song has no V9.", "C is not sung in this arrangement."])
        XCTAssertNil(engine.saveOff(draft), "neither stops Save")
        draft.arrangement = "Short"
        XCTAssertEqual(engine.orderNotes(draft), ["V1 is not sung in this arrangement."])
        XCTAssertEqual(engine.orderNotes(try Self.draft(["id": "dawn", "title": "Dawn", "text": ""])), [], "another song")
    }

    /// FIX-107: with an empty line the order is the whole text's, a part that comes twice also twice; each part is one chip to add.
    /// What a click on a part does, without the click: a chip can be dragged, and AppKit then holds a mouse down until it comes up.
    func test_sng_03_a_part_that_comes_twice_stays_in_the_order_when_a_chip_is_added() throws {
        let engine = EngineClient(port: 0)
        engine.receive(#"{"v":1,"type":"broken","song":"morning","slides":[],"refused":null,"notes":[],"labels":["V1","C","V2"],"order":["V1","C","V2","C"]}"#)
        let broken = try XCTUnwrap(engine.broken)
        XCTAssertEqual(broken.labels, ["V1", "C", "V2"])
        var draft = try Self.draft()
        draft.order = ""
        XCTAssertEqual(draft.ordered(broken.order), ["V1", "C", "V2", "C"])
        draft.drop(.part("V1"), at: draft.ordered(broken.order).count, broken.order)
        XCTAssertEqual(draft.order, "V1 C V2 C V1")
        // Dragged along the empty line, and taken out of it: the other chorus stays as well.
        draft.order = ""
        draft.drop(.placed(3), at: 0, broken.order)
        XCTAssertEqual(draft.order, "C V1 C V2")
        draft.order = ""
        draft.takeOut(1, broken.order)
        XCTAssertEqual(draft.order, "V1 V2 C")
    }

    /// FIX-110: the line that a chip writes on an empty order is asked about at once, and the note of the engine stands under it.
    func test_sng_03_a_line_written_by_a_chip_is_asked_about_at_once() async throws {
        let (fake, engine, ui, desk, run) = try await open()
        defer { run.cancel(); fake.stop(); desk.close() }
        ui.songDraft?.order = ""
        fake.say(#"{"v":1,"type":"broken","song":"morning","slides":[],"refused":null,"notes":[],"labels":["V1","C"],"order":["V1","C","C"]}"#)
        await eventually("the order of the text") { engine.broken?.order == ["V1", "C", "C"] }
        // What a click on a part does.
        ui.type(in: "morning") { $0.drop(.part("V1"), at: 3, ["V1", "C", "C"]) }
        await eventually("asked") { fake.heard.last?.contains(#""Standard":"V1 C C V1""#) == true }
        let note = "A later C with other words is not sung: give it its own label, such as Chorus 2, sung with C2."
        fake.say(#"{"v":1,"type":"broken","song":"morning","slides":[],"refused":null,"notes":[{"text":"\#(note)","arrangement":"Standard"}],"labels":["V1","C"],"order":["V1","C","C"]}"#)
        await eventually("the note") { ui.songDraft.map(engine.orderNotes) == [note] }
        XCTAssertNil(ui.songDraft.flatMap(engine.saveOff), "it stops no save")
    }

    /// An engine from before this one sends no order: its parts are.
    func test_sng_03_an_older_engine_gives_its_parts_as_the_order() throws {
        let engine = EngineClient(port: 0)
        engine.receive(#"{"v":1,"type":"broken","song":"morning","slides":[],"refused":null,"labels":["V1","C"]}"#)
        XCTAssertEqual(engine.broken?.order, ["V1", "C"])
    }

    // MARK: Languages (SNG-02)

    /// FIX-114: whose a translation is, the engine says in each answer (`known`), and the next text takes it back to it, untouched.
    func test_sng_02_what_the_engine_knows_goes_back_with_the_next_text() throws {
        var draft = try Self.draft()
        let known = { (c: Command) in (try Self.song(c)["known"] as? NSDictionary)?["n"] as? Int }
        XCTAssertNil(try known(draft.breaking), "nothing said yet: the library's song")
        draft.saw(.object(["n": .number(1)]))
        XCTAssertEqual(try known(draft.breaking), 1)
        XCTAssertFalse(draft.changed, "knowing is no change")
        draft.text += "\nmore"
        XCTAssertEqual(try known(draft.save()), 1, "Save too")
        draft.saw(.object(["n": .number(2)]))
        draft.saved()
        XCTAssertFalse(draft.changed)
        XCTAssertEqual(try known(draft.breaking), 2, "the text stays as it was typed, and so what is known of it")
        // Back to what was saved, and to what was known when it was.
        draft.text += "\nyet more"
        draft.saw(.object(["n": .number(3)]))
        draft.revert()
        XCTAssertEqual(try known(draft.breaking), 1)
        var opened = try Self.draft()
        opened.saw(.object(["n": .number(4)]))
        opened.revert()
        XCTAssertNil(try known(opened.breaking))
        opened.saw(nil)
        XCTAssertNil(try known(opened.breaking), "an older engine says nothing")
    }

    func test_sng_02_the_page_keeps_what_the_engine_knows_and_asks_nothing_for_it() async throws {
        let (fake, engine, ui, desk, run) = try await open()
        defer { run.cancel(); fake.stop(); desk.close() }
        let answer = { (song: String, n: Int) in #"{"v":1,"type":"broken","song":"\#(song)","slides":[],"refused":null,"labels":["C"],"known":{"n":\#(n)}}"# }
        let known = { ((try? ui.songDraft.map { try Self.song($0.breaking)["known"] }) as? NSDictionary)?["n"] as? Int }
        desk.wait { Self.breaks(fake).count == 1 }
        fake.say(answer("morning", 1))
        await eventually("known") { known() == 1 }
        fake.say(answer("dawn", 2))
        await eventually("the last answer") { engine.broken?.song == "dawn" }
        desk.wait(0.1)
        XCTAssertEqual(known(), 1, "of this song only")
        XCTAssertEqual(Self.breaks(fake).count, 1, "no text changed")
        ui.type(in: "morning") { $0.text += "\nmore" }
        desk.wait { Self.breaks(fake).count == 2 }
        XCTAssertTrue(fake.heard.last?.contains(#""known":{"n":1}"#) ?? false, "the next one takes it along: \(fake.heard.last ?? "")")
    }

    func test_sng_02_each_language_has_a_tab_beside_the_songs_text() throws {
        var draft = try Self.draft()
        XCTAssertEqual(draft.languages, ["Dutch"])
        XCTAssertNil(draft.tab, "the song's own text first")
        draft.tab = "Dutch"
        XCTAssertEqual(draft.typed, "[Verse 1]\nDe morgen komt\n\n[Chorus]")
        XCTAssertFalse(draft.changed, "only looked at")
        draft.typed += "\nZing"
        XCTAssertTrue(draft.changed)
        XCTAssertEqual(draft.text, try Self.draft().text, "the song's own text stays")
        let headings = "[Verse 1]\n\n[Chorus]"
        for taken in [" ", "dutch", "English"] { XCTAssertFalse(draft.addLanguage(taken, headings), taken) }
        XCTAssertTrue(draft.addLanguage(" Frisian ", headings))
        XCTAssertEqual(draft.tab, "Frisian")
        XCTAssertEqual(draft.typed, headings)
        XCTAssertEqual(draft.languages, ["Dutch", "Frisian"])
        XCTAssertEqual(try Self.song(draft.breaking)["translations"] as? [String: String],
                       ["Dutch": "[Verse 1]\nDe morgen komt\n\n[Chorus]\nZing", "Frisian": headings])
        draft.revert()
        XCTAssertNil(draft.tab, "the tab that was open is gone")
        XCTAssertEqual(draft.languages, ["Dutch"])
        draft.typed = "V1:\nNew"
        XCTAssertEqual(draft.text, "V1:\nNew")
    }

    /// Only the open tab's: a label the song lacks, in the engine's words; and each slide's lines in that language.
    func test_sng_02_the_open_tab_shows_its_notes_and_its_lines() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["songs": songs]))
        var draft = try Self.draft()
        let message: [String: Any] = [
            "v": 1, "type": "broken", "song": "morning", "refused": NSNull(), "labels": ["V1"], "headings": "[Verse 1]",
            "slides": [["label": "V1", "text": "The morning comes", "translations": ["Dutch": "De morgen komt"]]],
            "notes": [["text": "C is not sung in this arrangement.", "arrangement": "Standard"], ["text": "This song has no V3.", "language": "Dutch"]]]
        engine.receive(String(decoding: try JSONSerialization.data(withJSONObject: message), as: UTF8.self))
        XCTAssertEqual(engine.broken?.headings, "[Verse 1]")
        XCTAssertEqual(engine.broken?.slides.first?.translations?["Dutch"], "De morgen komt")
        XCTAssertEqual(engine.languageNotes(draft), [])
        XCTAssertEqual(engine.languageNotes(draft, of: "Dutch"), ["This song has no V3."], "its tab says so while another is open")
        draft.tab = "Dutch"
        XCTAssertEqual(engine.languageNotes(draft), ["This song has no V3."])
        XCTAssertEqual(engine.orderNotes(draft), ["C is not sung in this arrangement."])
    }

    /// A tab that is chosen has the keys in its text: a letter typed next is text and no part made live (FIX-41).
    func test_sng_02_a_chosen_tab_has_the_keys_in_its_text() async throws {
        let (fake, engine, ui, desk, run) = try await open()
        defer { run.cancel(); fake.stop(); desk.close() }
        desk.wait { (try? self.textView(desk)) != nil }
        desk.window.makeFirstResponder(nil)
        ui.songDraft?.tab = "Dutch"
        desk.wait { desk.window.firstResponder === (try? self.textView(desk)) }
        XCTAssertTrue(desk.window.firstResponder === (try textView(desk)))
        XCTAssertEqual(try textView(desk).string, ui.songDraft?.typed)
        XCTAssertNotNil(engine.state)
    }

    /// Return in the search puts the keys in the open song's text; opening a song leaves them in the search.
    func test_sng_05_return_in_the_search_puts_the_keys_in_the_text() async throws {
        let (fake, _, _, desk, run) = try await open()
        defer { run.cancel(); fake.stop(); desk.close() }
        desk.wait { (try? self.textView(desk)) != nil }
        XCTAssertFalse(desk.window.firstResponder === (try textView(desk)), "opening takes no keys")
        var views: [NSView] = [desk.window.contentView].compactMap { $0 }, search: NSTextField?
        while let v = views.popLast() {
            if let field = v as? NSTextField, field.placeholderString == Words.findSong || field.placeholderAttributedString?.string == Words.findSong { search = field }
            views += v.subviews
        }
        XCTAssertTrue(desk.window.makeFirstResponder(try XCTUnwrap(search)))
        try XCTUnwrap(search?.currentEditor() as? NSTextView).doCommand(by: #selector(NSResponder.insertNewline(_:)))
        desk.wait { desk.window.firstResponder === (try? self.textView(desk)) }
        XCTAssertTrue(desk.window.firstResponder === (try textView(desk)))
    }
}
