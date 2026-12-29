import SwiftUI
import XCTest
@testable import CMVERSE

/// SNG-10, 16 and 18: the sheet of an import. The engine reads, compares and saves; the app shows the list and holds what is chosen.
/// Every song here is made up.
@MainActor final class ImportTests: XCTestCase {
    private func text(_ message: [String: Any]) throws -> String {
        String(decoding: try JSONSerialization.data(withJSONObject: message.merging(["v": 1]) { a, _ in a }), as: UTF8.self)
    }

    private func row(_ n: Int, _ kind: String, _ title: String, _ more: [String: Any] = [:]) -> [String: Any] {
        ["row": n, "is": kind, "title": title, "file": "Songs/\(title).xml", "format": "OpenLyrics", "against": NSNull(),
         "differs": [], "says": [], "why": NSNull()].merging(more) { _, b in b }
    }

    private func list(_ id: String) throws -> String {
        try text(["type": "import_list", "import": id, "passed": 28, "more": 0, "rows": [
            row(4, "changed", "Morning Over Water", ["against": "morning", "differs": ["words", "order"]]),
            row(2, "changed", "Dawn Chorus", ["against": "dawn", "differs": ["key"]]),
            row(5, "unread", "Someday", ["format": NSNull(), "why": "ProPresenter files cannot be read yet."]),
            row(0, "new", "Bread for the Road", ["says": ["The tablature is left out."], "look": ["Part “Interlude” is now O."]]),
            row(1, "new", "Stone Bridge"),
            row(3, "same", "Winter Orchard", ["against": "winter"])]])
    }

    private func object(_ command: Command?) throws -> [String: Any] {
        let command = try XCTUnwrap(command)
        return try XCTUnwrap(JSONSerialization.jsonObject(with: Data(command.json.utf8)) as? [String: Any])
    }

    /// A client with an import that has its list.
    private func listed() throws -> (EngineClient, UIState) {
        let engine = EngineClient(port: 0), ui = UIState()
        engine.receive(running)
        ui.go(.page(.songs))
        ui.importing = SongImport()
        let id = try XCTUnwrap(ui.importing?.id)
        ui.heard(try XCTUnwrap(SongImport.Message(try list(id))))
        return (engine, ui)
    }

    func test_sng_10_what_is_asked_of_the_engine() throws {
        let one = SongImport(), two = SongImport()
        XCTAssertNotEqual(one.id, two.id)
        let files = try object(one.read(files: [URL(fileURLWithPath: "/Songs"), URL(fileURLWithPath: "/a.txt")]))
        XCTAssertEqual(files["cmd"] as? String, "import")
        XCTAssertEqual(files["import"] as? String, one.id)
        XCTAssertEqual(files["paths"] as? [String], ["/Songs", "/a.txt"])
        let pasted = try object(one.read(text: "One\n\nTwo"))
        XCTAssertEqual(pasted["text"] as? String, "One\n\nTwo")
        XCTAssertNil(pasted["paths"])
        XCTAssertEqual(try object(one.cancel)["cmd"] as? String, "import_cancel")
    }

    /// Groups in the order of the engine, each with its number.
    func test_sng_10_the_list_is_in_groups_with_their_number() throws {
        let (_, ui) = try listed()
        let it = try XCTUnwrap(ui.importing)
        XCTAssertEqual(it.groups.map(\.kind), [.changed, .unread, .new, .same])
        XCTAssertEqual(it.groups.map(\.rows.count), [2, 1, 2, 1])
        XCTAssertEqual(it.passed, 28)
    }

    /// New is chosen and yours stays; the button says what it will do.
    func test_sng_10_new_comes_in_and_yours_stays_unless_chosen() throws {
        let (_, ui) = try listed()
        var it = try XCTUnwrap(ui.importing)
        XCTAssertEqual(it.button, "Import 2 songs")
        var save = try object(it.save())
        XCTAssertEqual(save["cmd"] as? String, "import_save")
        XCTAssertEqual(save["leave"] as? [Int], [])
        XCTAssertEqual(save["both"] as? [Int], [])

        it = try XCTUnwrap(ui.importing)
        it.leave(0, true)
        XCTAssertEqual(it.button, "Import 1 song")
        it.keepBoth(4, true)
        XCTAssertEqual(it.button, "Import 2 songs")
        it.keepBoth(3, true)
        it.leave(4, true)
        XCTAssertEqual(it.button, "Import 2 songs", "a choice that a row does not have changes nothing")
        save = try object(it.save())
        XCTAssertEqual(save["leave"] as? [Int], [0])
        XCTAssertEqual(save["both"] as? [Int], [4])
        XCTAssertNil(it.save(), "once")
    }

    func test_sng_10_one_choice_for_all_changed_ones() throws {
        let (_, ui) = try listed()
        var it = try XCTUnwrap(ui.importing)
        it.keepAllBoth(true)
        XCTAssertEqual(it.button, "Import 4 songs")
        it.keepAllBoth(false)
        XCTAssertEqual(it.button, "Import 2 songs")
        it.leave(0, true)
        it.leave(1, true)
        XCTAssertNil(it.save(), "nothing to import")
    }

    func test_sng_18_it_counts_along_and_hears_only_its_own_import() throws {
        let ui = UIState()
        ui.importing = SongImport()
        let id = try XCTUnwrap(ui.importing?.id)
        func hear(_ message: [String: Any]) throws { ui.heard(try XCTUnwrap(SongImport.Message(try text(message)))) }
        try hear(["type": "import_progress", "import": id, "phase": "reading", "done": 120, "of": 480])
        XCTAssertEqual(ui.importing?.stage, .reading(done: 120, of: 480))
        try hear(["type": "import_progress", "import": id, "phase": "reading", "done": 7, "of": NSNull()])
        XCTAssertEqual(ui.importing?.stage, .reading(done: 7, of: nil))
        try hear(["type": "import_progress", "import": "another", "phase": "reading", "done": 300, "of": 480])
        XCTAssertEqual(ui.importing?.stage, .reading(done: 7, of: nil))
        ui.heard(try XCTUnwrap(SongImport.Message(try list(id))))
        XCTAssertEqual(ui.importing?.stage, .listed)
        XCTAssertNotNil(ui.importing?.save())
        try hear(["type": "import_progress", "import": id, "phase": "saving", "done": 1, "of": 2])
        XCTAssertEqual(ui.importing?.stage, .saving(done: 1, of: 2))
        try hear(["type": "imported", "import": id, "added": 2, "saved": false, "why": "The disk is full."])
        XCTAssertEqual(ui.importing?.stage, .imported(added: 2, saved: false, why: "The disk is full."))
        try hear(["type": "imported", "import": id, "added": 2, "saved": true, "why": NSNull()])
        XCTAssertEqual(ui.importing?.stage, .imported(added: 2, saved: true, why: nil))
        XCTAssertNil(SongImport.Message(running), "a state is none of it")
    }

    /// Yours and theirs of a changed row.
    func test_sng_10_both_texts_of_a_changed_song() throws {
        let (_, ui) = try listed()
        let id = try XCTUnwrap(ui.importing?.id)
        XCTAssertEqual(try object(ui.importing?.look(at: 4))["cmd"] as? String, "import_row")
        XCTAssertEqual(ui.importing?.looking, 4)
        ui.heard(try XCTUnwrap(SongImport.Message(try text(["type": "import_row", "import": id, "row": 4,
            "theirs": ["id": "", "title": "Morning Over Water", "text": "[Verse 1]\nTheirs"],
            "yours": ["id": "morning", "title": "Morning Over Water", "text": "[Verse 1]\nYours"]]))))
        XCTAssertEqual(ui.importing?.theirs?.text, "[Verse 1]\nTheirs")
        XCTAssertEqual(ui.importing?.yours?.text, "[Verse 1]\nYours")
    }

    /// The engine is gone: the list is too, and the sheet says so. Once it was being saved, the same import again tells.
    func test_sng_18_the_engine_goes_away() throws {
        let (_, ui) = try listed()
        ui.importing?.lost()
        XCTAssertEqual(ui.importing?.stage, .lost)
        XCTAssertNil(ui.importing?.save())
    }

    /// The list stands in the middle: the service, the screens and GO stay where they are (UI-06), and the keys still go to GO.
    func test_sng_10_the_sheet_takes_only_the_middle() async throws {
        let (engine, ui) = try listed()
        let with = try picture(of: engine, ui)
        ui.importing = nil
        let without = try picture(of: engine, ui)
        let zones = Zones(width: 1280)
        let left = zones.rail + zones.service + 2, right = 1280 - zones.screens
        var middle = 0, around = 0
        for y in stride(from: CGFloat(40), to: 560, by: 3) {
            for x in stride(from: CGFloat(0), to: 1280, by: 3) where !near(with[x, y], without[x, y]) {
                if x > left && x < right { middle += 1 } else { around += 1 }
            }
        }
        XCTAssertGreaterThan(middle, 500)
        XCTAssertEqual(around, 0)
    }

    /// Leaving the page or quitting with a list that is not imported loses nothing that was typed: it does not ask. A saving is waited for.
    func test_sng_18_quit_waits_for_a_saving() throws {
        let (_, ui) = try listed()
        XCTAssertFalse(ui.importIsSaving)
        XCTAssertNotNil(ui.importing?.save())
        XCTAssertTrue(ui.importIsSaving)
        let id = try XCTUnwrap(ui.importing?.id)
        ui.heard(try XCTUnwrap(SongImport.Message(try text(["type": "imported", "import": id, "added": 2, "saved": true, "why": NSNull()]))))
        XCTAssertFalse(ui.importIsSaving)
    }

    // MARK: Quit during a saving (UI-14, SNG-18)

    /// A connection that lives, with an import that is being saved.
    private func saving() async throws -> (FakeEngine, EngineClient, UIState, Task<Void, Never>) {
        let fake = try FakeEngine(greeting: running)
        let engine = EngineClient(port: fake.port, retry: 0.05, timeout: 2)
        let task = Task { await engine.run() }
        await eventually("online") { engine.link == .online }
        let ui = UIState()
        ui.importing = SongImport()
        ui.heard(try XCTUnwrap(SongImport.Message(try list(try XCTUnwrap(ui.importing?.id)))))
        XCTAssertNotNil(ui.importing?.save())
        return (fake, engine, ui, task)
    }

    private func imported(_ ui: UIState, saved: Bool, why: String? = nil) throws -> SongImport.Message {
        try XCTUnwrap(SongImport.Message(try text(["type": "imported", "import": try XCTUnwrap(ui.importing?.id), "added": 2,
                                                    "saved": saved, "why": why ?? NSNull()])))
    }

    func test_sng_18_quit_quits_once_the_songs_are_saved_and_asks_nothing() async throws {
        let (fake, engine, ui, task) = try await saving()
        defer { fake.stop(); task.cancel() }
        var replies: [Bool] = [], asked = 0
        XCTAssertEqual(Quitting.begin(engine, ui, launcher: nil, ask: { _ in asked += 1; return .alertFirstButtonReturn },
                                      reply: { replies.append($0) }), .terminateLater)
        XCTAssertTrue(ui.quitWaits, "the sheet says that it is saved first")
        try? await Task.sleep(nanoseconds: 200_000_000)
        XCTAssertEqual(replies, [])
        XCTAssertFalse(fake.heard.contains { $0.contains(#""cmd":"quit""#) })
        ui.heard(try imported(ui, saved: true))
        await eventually("let go") { replies == [true] }
        await eventually("quit") { fake.heard.contains { $0.contains(#""cmd":"quit""#) } }
        XCTAssertEqual(asked, 0)
    }

    func test_ui_14_a_saving_that_fails_keeps_the_app_and_says_why() async throws {
        let (fake, engine, ui, task) = try await saving()
        defer { fake.stop(); task.cancel() }
        var replies: [Bool] = [], asked: [NSAlert] = []
        XCTAssertEqual(Quitting.begin(engine, ui, launcher: nil, ask: { asked.append($0); return .alertSecondButtonReturn },
                                      reply: { replies.append($0) }), .terminateLater)
        ui.heard(try imported(ui, saved: false, why: "The disk is full."))
        await eventually("stays") { replies == [false] }
        await eventually("says why") { asked.count == 1 }
        XCTAssertTrue(asked.first?.informativeText.hasPrefix("The disk is full.") == true)
        XCTAssertFalse(ui.quitWaits)
        XCTAssertFalse(fake.heard.contains { $0.contains(#""cmd":"quit""#) })
    }

    /// A disk that stays full does not keep the operator in the app.
    func test_sng_18_quit_is_possible_when_the_songs_cannot_be_saved() async throws {
        let (fake, engine, ui, task) = try await saving()
        defer { fake.stop(); task.cancel() }
        ui.heard(try imported(ui, saved: false, why: "The disk is full."))
        var replies: [Bool] = [], asked: [NSAlert] = []
        _ = Quitting.begin(engine, ui, launcher: nil, ask: { asked.append($0); return .alertFirstButtonReturn }, reply: { replies.append($0) })
        await eventually("quits") { replies == [true] }
        XCTAssertEqual(asked.map { $0.buttons.map(\.title) }, [["Quit", "Cancel"]])
        XCTAssertEqual(asked.first?.buttons.last?.keyEquivalent, "\r")
    }

    /// *Done* on a saving that failed closes the sheet, not the wait: the engine still tries.
    func test_sng_18_done_on_a_failed_saving_is_not_forgotten() async throws {
        let (fake, engine, ui, task) = try await saving()
        defer { fake.stop(); task.cancel() }
        let later = try imported(ui, saved: true)
        ui.heard(try imported(ui, saved: false, why: "The disk is full."))
        ui.importDone()
        XCTAssertNil(ui.importing, "the Songs page is back")
        XCTAssertTrue(ui.importIsSaving)
        // *Import…* shows it again: another import would end the engine's word on this one.
        ui.go(.importing)
        XCTAssertEqual(ui.importing?.stage, .imported(added: 2, saved: false, why: "The disk is full."))
        ui.importDone()
        var replies: [Bool] = [], asked: [NSAlert] = []
        XCTAssertEqual(Quitting.begin(engine, ui, launcher: nil, ask: { asked.append($0); return .alertSecondButtonReturn },
                                      reply: { replies.append($0) }), .terminateLater)
        await eventually("stays") { replies == [false] }
        XCTAssertTrue(asked.first?.informativeText.hasPrefix("The disk is full.") == true)
        ui.importDone()
        ui.heard(later)
        XCTAssertFalse(ui.importIsSaving, "they are on the disk")
        ui.go(.importing)
        XCTAssertEqual(ui.importing?.stage, .choosing)
    }

    func test_sng_18_done_when_all_is_saved_forgets_it_and_an_engine_that_goes_ends_the_wait() throws {
        let (_, ui) = try listed()
        _ = ui.importing?.save()
        ui.heard(try imported(ui, saved: false, why: "The disk is full."))
        ui.importDone()
        ui.importLost()
        XCTAssertFalse(ui.importIsSaving, "there is no engine left to wait for")
        let (_, other) = try listed()
        _ = other.importing?.save()
        other.heard(try imported(other, saved: true))
        other.importDone()
        XCTAssertNil(other.importing)
        XCTAssertFalse(other.importIsSaving)
    }

    /// The songs that are not on the disk are named: the new ones that were not left out and the changed ones of which both are kept.
    func test_sng_18_the_songs_that_are_not_on_the_disk_are_named() throws {
        let (_, ui) = try listed()
        ui.importing?.leave(1, true)
        ui.importing?.keepBoth(2, true)
        XCTAssertEqual(ui.importing?.chosen, ["Bread for the Road", "Dawn Chorus"])
    }

    /// A message over 1 MiB costs the connection: so many separate files are not sent, and the sheet says to choose their folder.
    func test_sng_18_too_many_separate_files_are_not_sent() throws {
        var it = SongImport()
        let many = (0..<9000).map { "/Users/Shared/" + String(repeating: "a long folder name/", count: 6) + "\($0).txt" }
        XCTAssertNil(it.begin(.files(many)))
        XCTAssertEqual(it.stage, .choosing)
        XCTAssertTrue(it.tooManyChosen)
        XCTAssertNotNil(it.begin(.files(["/Users/Shared/Songs"])))
        XCTAssertFalse(it.tooManyChosen)
        XCTAssertEqual(it.stage, .reading(done: 0, of: nil))
    }

    /// Folders that lie too deep are told, as files beyond the limit are.
    func test_sng_18_folders_too_deep_are_told() throws {
        let ui = UIState()
        ui.importing = SongImport()
        ui.heard(try XCTUnwrap(SongImport.Message(try text(["type": "import_list", "import": try XCTUnwrap(ui.importing?.id), "passed": 0, "more": 0,
                                                             "deeper": 2, "rows": []]))))
        XCTAssertEqual(ui.importing?.deeper, 2)
        XCTAssertEqual(Words.tooDeep(1), "1 folder lies deeper than 8 folders and was not looked into.")
        XCTAssertEqual(Words.tooDeep(2), "2 folders lie deeper than 8 folders and were not looked into.")
    }

    func test_ui_14_a_saving_without_an_answer_keeps_the_app() async throws {
        let (fake, engine, ui, task) = try await saving()
        defer { fake.stop(); task.cancel() }
        var replies: [Bool] = [], asked: [NSAlert] = []
        _ = Quitting.begin(engine, ui, launcher: nil, importWithin: 0.2, ask: { asked.append($0); return .alertSecondButtonReturn },
                           reply: { replies.append($0) })
        await eventually("stays") { replies == [false] }
        await eventually("says why") { asked.first?.informativeText.hasPrefix(Words.stillSaving) == true }
    }

    // MARK: The sheet's own

    func test_sng_10_a_changed_song_leaves_asking_first_and_the_list_stays_over_pages() throws {
        let ui = UIState()
        ui.page = .songs
        ui.songDraft = try SongEditorTests.draft()
        ui.songDraft?.text += "\nmore"
        ui.go(.importing)
        XCTAssertNil(ui.importing)
        XCTAssertEqual(ui.asking, .importing)
        ui.leave()
        let id = try XCTUnwrap(ui.importing?.id)
        ui.go(.page(.service))
        ui.go(.page(.songs))
        XCTAssertEqual(ui.importing?.id, id)
    }

    /// The four messages of the daemon go on to the window, and change no state.
    func test_sng_10_the_client_passes_the_messages_on() throws {
        let engine = EngineClient(port: 0)
        var heard: [String] = []
        let sink = engine.importHeard.sink { heard.append($0.id) }
        defer { sink.cancel() }
        engine.receive(try list("i1"))
        XCTAssertEqual(heard, ["i1"])
        XCTAssertNil(engine.state)
    }

    func test_sng_18_read_again_is_the_same_source_with_a_new_id() throws {
        var it = SongImport()
        _ = it.begin(.text("One"))
        let first = it.id
        it.lost()
        let again = try object(it.begin(try XCTUnwrap(it.source)))
        XCTAssertNotEqual(it.id, first)
        XCTAssertEqual(again["text"] as? String, "One")
    }

    /// SNG-10: the lines that differ are marked; capitals and punctuation are no difference (SNG-16), a chord is.
    func test_sng_10_the_lines_that_differ_are_marked() {
        let pairs = SongImport.compare(["Calm water,", "old line", "end"], ["calm water", "new line", "one more", "end"], exact: false)
        XCTAssertEqual(pairs.map(\.differs), [false, true, true, false])
        XCTAssertEqual(pairs.map(\.yours), ["Calm water,", "old line", nil, "end"])
        XCTAssertEqual(SongImport.compare(["[G]Calm"], ["[G#]Calm"], exact: true).map(\.differs), [true])
    }

    /// What a test saw, to look at: CMVERSE_IMPORT_PICTURES=<folder>.
    func test_sng_10_pictures_of_the_sheet() throws {
        guard let folder = ProcessInfo.processInfo.environment["CMVERSE_IMPORT_PICTURES"] else { throw XCTSkip("only to look at") }
        func shot(_ name: String, _ engine: EngineClient, _ ui: UIState, day: Bool = false) throws {
            let seen = try picture(of: engine, ui, day: day)
            try seen.rep.representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: folder).appendingPathComponent("\(name).png"))
        }
        let (engine, ui) = try listed()
        try shot("list", engine, ui)
        try shot("list-day", engine, ui, day: true)
        _ = ui.importing?.look(at: 4)
        let song = { (text: String, key: String) -> [String: Any] in ["id": "x", "title": "Morning Over Water", "key": key, "text": text] }
        ui.heard(try XCTUnwrap(SongImport.Message(try text(["type": "import_row", "import": try XCTUnwrap(ui.importing?.id), "row": 4,
            "theirs": song("[Verse 1]\nThe morning comes over the water and every window of the harbour is gold\nA new line of the file\n\n[Chorus]\nSing, for the night is behind us", "A"),
            "yours": song("[Verse 1]\nThe morning comes over the water and every window is gold\n\n[Chorus]\nSing, for the night is behind us", "G")]))))
        try shot("texts", engine, ui)
        var other = SongImport()
        ui.importing = other
        try shot("choosing", engine, ui)
        _ = ui.importing?.begin(.files((0..<20_000).map { "/Users/Shared/a long folder name/a long file name \($0).txt" }))
        try shot("too-many", engine, ui)
        _ = other.begin(.files(["/Songs"]))
        ui.importing = other
        ui.heard(try XCTUnwrap(SongImport.Message(try text(["type": "import_progress", "import": other.id, "phase": "reading", "done": 120, "of": 480]))))
        try shot("reading", engine, ui)
        ui.heard(try XCTUnwrap(SongImport.Message(try list(other.id))))
        _ = ui.importing?.save()
        ui.quitWaits = true
        try shot("saving", engine, ui)
        ui.quitWaits = false
        ui.heard(try imported(ui, saved: false, why: "The disk is full."))
        try shot("not-saved", engine, ui)
        ui.heard(try imported(ui, saved: true))
        try shot("done", engine, ui)
        ui.importing = SongImport()
        ui.importing?.pasted = "x"
        _ = ui.importing?.begin(.text("x"))
        ui.importing?.lost()
        try shot("lost", engine, ui)
    }
}

