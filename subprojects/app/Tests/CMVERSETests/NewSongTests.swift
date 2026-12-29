import SwiftUI
import XCTest
@testable import CMVERSE

/// SNG-15: *New song* on the *Songs* page. The app chooses the id and holds what is typed; the engine says whether it can be
/// saved and whether the library has that title. Every song here is made up.
@MainActor final class NewSongTests: XCTestCase {
    private let songs: [[String: Any]] = [["id": "morning", "title": "Morning Over Water", "key": "G"], ["id": "dawn", "title": "Dawn Chorus", "key": NSNull()]]
    private func broken(_ id: String, refused: String? = nil, notes: [[String: Any]] = []) throws -> String {
        String(decoding: try JSONSerialization.data(withJSONObject:
            ["v": 1, "type": "broken", "song": id, "slides": [], "labels": [], "refused": refused ?? NSNull(), "notes": notes] as [String: Any]), as: UTF8.self)
    }

    func test_sng_15_a_new_song_is_empty_with_an_id_of_its_own() throws {
        let one = SongDraft.new(title: "Quiet Harbour"), two = SongDraft.new(title: "")
        XCTAssertNotEqual(one.id, two.id)
        XCTAssertEqual(one[.title], "Quiet Harbour")
        XCTAssertEqual(try SongEditorTests.song(one.breaking), ["id": one.id, "title": "Quiet Harbour", "text": ""])
        XCTAssertEqual(one.arrangements, ["Standard"])
        XCTAssertTrue(one.isNew)
        XCTAssertFalse(one.changed, "nothing is typed yet")
        XCTAssertFalse(try SongEditorTests.draft().isNew, "a song of the library")
    }

    /// What was searched for and not found is the title already.
    func test_sng_15_the_title_is_what_was_searched_for_and_not_found() throws {
        XCTAssertEqual(try decoded(changed(["songs": songs, "search": " Quiet Harbour ", "found": []])).newTitle, "Quiet Harbour")
        XCTAssertEqual(try decoded(changed(["songs": songs, "search": "dawn", "found": ["dawn"]])).newTitle, "", "it was found")
        XCTAssertEqual(try decoded(changed(["songs": [], "search": "", "found": []])).newTitle, "", "an empty library")
        XCTAssertEqual(try decoded(changed(["songs": songs])).newTitle, "", "an older engine")
    }

    /// *Save* needs a title and nothing else: also a title that came from the search, with nothing typed.
    func test_sng_15_a_new_song_can_be_saved_with_only_its_title() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["songs": songs]))
        var draft = SongDraft.new(title: "Quiet Harbour")
        engine.receive(try broken(draft.id))
        XCTAssertNil(engine.saveOff(draft))
        engine.receive(try broken(draft.id, refused: "A song needs a title."))
        XCTAssertEqual(engine.saveOff(draft), "A song needs a title.")
        engine.receive(try broken(draft.id))
        _ = draft.save()
        XCTAssertTrue(draft.isNew, "sent, not saved yet")
        draft.saved()
        XCTAssertFalse(draft.isNew)
        XCTAssertEqual(engine.saveOff(draft), Words.nothingToSave)
    }

    func test_sng_15_a_new_song_opens_at_once_and_leaving_it_asks_only_for_what_is_typed() throws {
        let ui = UIState()
        ui.go(.page(.songs))
        ui.go(.song("morning"))
        ui.took(try SongEditorTests.draft())
        ui.songDraft?.text = "V1:\nTyped"
        let new = SongDraft.new(title: "Quiet Harbour")
        ui.go(.newSong(new))
        XCTAssertEqual(ui.asking, .newSong(new), "the song that was open has changes")
        XCTAssertEqual(ui.songDraft?.id, "morning")
        ui.leave()
        XCTAssertEqual(ui.songDraft, new)
        XCTAssertEqual(ui.openSong, new.id, "no row of the list")
        ui.took(try SongEditorTests.draft())
        XCTAssertEqual(ui.songDraft, new, "a late answer opens no other song")
        ui.go(.song("dawn"))
        XCTAssertNil(ui.asking, "nothing typed")
        ui.go(.newSong(new))
        ui.type(in: new.id) { $0.text = "V1:\nTyped" }
        XCTAssertEqual(ui.songDraft?.text, "V1:\nTyped")
        for away in [UIState.Away.song("dawn"), .page(.service)] {
            ui.go(away)
            XCTAssertEqual(ui.asking, away)
            ui.stay()
        }
        // The engine's answer to Save: the same song, and no new one any more.
        _ = ui.songDraft?.save()
        ui.took(try SongEditorTests.draft(["id": new.id, "title": "Quiet Harbour", "text": "[Verse 1]\nTyped"]))
        XCTAssertEqual(ui.songDraft?.isNew, false)
        ui.go(.page(.service))
        XCTAssertNil(ui.asking)
    }

    /// The engine's words about the title stand with the title, and stop no save; those of another song never do.
    func test_sng_15_the_note_of_a_title_that_is_there_stops_no_save() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["songs": songs]))
        var draft = SongDraft.new(title: "Dawn Chorus")
        let line = "The library already has “Dawn Chorus”."
        engine.receive(try broken(draft.id, notes: [["text": line, "field": "title"], ["text": "This song has no V9.", "arrangement": "Standard"]]))
        XCTAssertEqual(engine.titleNotes(draft), [line])
        XCTAssertEqual(engine.orderNotes(draft), ["This song has no V9."])
        XCTAssertNil(engine.saveOff(draft))
        XCTAssertEqual(engine.titleNotes(try SongEditorTests.draft()), [])
        // Saved: a song like any other, though the engine breaks it no further (the review of #84).
        _ = draft.save()
        draft.saved()
        XCTAssertEqual(engine.titleNotes(draft), [])
        XCTAssertEqual(engine.orderNotes(draft), ["This song has no V9."])
    }

    /// On a slow Mac the title is there later than the asking for its keys: it gets them all the same, with the cursor at its end.
    func test_sng_15_the_title_gets_the_keys_also_when_it_is_there_late() throws {
        let frame = CGRect(x: 0, y: 0, width: 300, height: 60)
        let window = NSWindow(contentRect: frame, styleMask: .borderless, backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        defer { window.close() }
        let view = NSHostingView(rootView: TextField("Title", text: .constant("Quiet")).background(KeysInText(asked: [], atFirst: true)))
        view.frame = frame
        view.layoutSubtreeIfNeeded()
        RunLoop.main.run(until: Date().addingTimeInterval(0.3))
        XCTAssertFalse(window.firstResponder is NSTextView)
        window.contentView = view
        let end = Date().addingTimeInterval(5)
        while !(window.firstResponder is NSTextView), Date() < end { RunLoop.main.run(until: Date().addingTimeInterval(0.05)) }
        let editor = try XCTUnwrap(window.firstResponder as? NSTextView)
        XCTAssertEqual(editor.string, "Quiet")
        XCTAssertEqual(editor.selectedRange(), NSRange(location: 5, length: 0))
    }

    /// On macOS 15 SwiftUI can give the keys back to the search right after the title got them (CI's runner): the title takes them again.
    func test_sng_15_the_title_keeps_the_keys_when_the_search_takes_them_back() throws {
        let frame = CGRect(x: 0, y: 0, width: 300, height: 90)
        let window = NSWindow(contentRect: frame, styleMask: .borderless, backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        defer { window.close() }
        let view = NSHostingView(rootView: VStack {
            TextField("Search", text: .constant("Search"))
            TextField("Title", text: .constant("Quiet")).background(KeysInText(asked: [], atFirst: true))
        })
        view.frame = frame
        window.contentView = view
        var typed: String? { (window.firstResponder as? NSTextView)?.string }
        var views: [NSView] = [view], fields: [NSTextField] = [], taken = false
        view.layoutSubtreeIfNeeded()
        while let v = views.popLast() { if let field = v as? NSTextField { fields.append(field) }; views += v.subviews }
        let search = try XCTUnwrap(fields.first { $0.stringValue == "Search" })
        let end = Date().addingTimeInterval(5)
        while !taken, Date() < end {
            RunLoop.main.run(mode: .default, before: Date().addingTimeInterval(0.01))
            if typed == "Quiet" { taken = window.makeFirstResponder(search) }
        }
        XCTAssertTrue(taken)
        XCTAssertEqual(typed, "Search")
        while typed != "Quiet", Date() < end { RunLoop.main.run(until: Date().addingTimeInterval(0.05)) }
        XCTAssertEqual(typed, "Quiet")
        XCTAssertEqual((window.firstResponder as? NSTextView)?.selectedRange(), NSRange(location: 5, length: 0))
        // Then it is the user's to go elsewhere.
        RunLoop.main.run(until: Date().addingTimeInterval(0.3))
        XCTAssertTrue(window.makeFirstResponder(search))
        RunLoop.main.run(until: Date().addingTimeInterval(0.3))
        XCTAssertEqual(typed, "Search")
    }

    /// A click on *New song*: the empty song is there, its title has the keys with the cursor after what was searched, and nothing
    /// but the asking for its slides goes to the engine until *Save*.
    func test_sng_15_new_song_puts_the_cursor_in_the_title() async throws {
        let fake = try FakeEngine(greeting: try changed(["songs": songs, "search": "Quiet", "found": []]))
        let engine = EngineClient(port: fake.port, retry: 0.05)
        let run = Task { await engine.run() }
        await eventually("a state") { engine.state != nil }
        let ui = UIState()
        ui.go(.page(.songs))
        let desk = Desk(engine, ui)
        defer { run.cancel(); fake.stop(); desk.close() }
        let zones = Zones(width: 1280), x = zones.rail + zones.service + 2 + 30
        // Under the list, as New layout is on its page.
        var y = 800 - zones.bottom - 6
        while ui.songDraft == nil, y > 800 - zones.bottom - 60 { try desk.click(x, y); y -= 6 }
        let id = try XCTUnwrap(ui.songDraft?.id, "New song is under the list")
        var editor: NSTextView? { desk.window.firstResponder as? NSTextView }
        desk.wait { editor?.isFieldEditor == true && editor?.string == "Quiet" && editor?.selectedRange().length == 0 }
        let field = (editor?.delegate as? NSTextField)?.placeholderString ?? "none"
        XCTAssertEqual(editor?.selectedRange(), NSRange(location: 5, length: 0), "the keys are in: \(field)")
        let search = try XCTUnwrap(engine.state?.search)
        editor?.insertText(" Harbour", replacementRange: NSRange(location: NSNotFound, length: 0))
        desk.wait { ui.songDraft?[.title] == "Quiet Harbour" }
        XCTAssertEqual(ui.songDraft?[.title], "Quiet Harbour")
        XCTAssertEqual(search, "Quiet", "typed in the title, not in the search")
        desk.wait { fake.heard.last?.contains("Quiet Harbour") == true }
        let cmds = Set(fake.heard.compactMap { ((try? JSONSerialization.jsonObject(with: Data($0.utf8))) as? [String: Any])?["cmd"] as? String })
        XCTAssertTrue(cmds.isSubset(of: ["break_song", "search"]), "\(cmds)")
        XCTAssertEqual(ui.songDraft?.id, id)
    }
}
