import XCTest
@testable import CMVERSE

/// SNG-04 in the app: the *Songs* page (the rail's Songs, ⌘2, UI-06) with its field and the list of what the engine finds.
/// Which songs match, and in which order, is the engine's; the page only shows them. Every song here is made up.
@MainActor final class SongsPageTests: XCTestCase {
    private let three: [[String: Any]] = [
        ["id": "morning", "title": "Morning Over Water", "key": "G"],
        ["id": "dawn", "title": "Dawn Chorus", "key": NSNull()],
        ["id": "harbour", "title": "Harbour Light", "key": "D"]]

    /// The page lists `found`, the ids of what the engine found, in its order; `songs` stays every song, for the service's
    /// `+` (SVC-13), whatever was searched.
    func test_sng_04_the_state_has_the_search_and_the_songs_it_finds() throws {
        let state = try decoded(changed(["search": "harb", "songs": three, "found": ["harbour", "morning", "gone"]]))
        XCTAssertEqual(state.search, "harb")
        XCTAssertEqual(state.found.map(\.id), ["harbour", "morning"], "in the engine's order; an id the library lacks is passed by")
        XCTAssertEqual(state.songs?.map(\.id), ["morning", "dawn", "harbour"], "SVC-13: every song for adding")
        let none = try decoded(changed(["search": "zzz", "songs": three, "found": []]))
        XCTAssertEqual(none.found, [])
        XCTAssertEqual(none.songs?.count, 3, "SVC-13: also when nothing is found")
        let old = try decoded(changed(["songs": three]))
        XCTAssertNil(old.search, "an older engine sends none")
        XCTAssertEqual(old.found.map(\.id), ["morning", "dawn", "harbour"], "an older engine: every song")
    }

    /// 10 000 songs, every one found: the list is made in one pass, well within SNG-04's 50 ms.
    func test_sng_04_ten_thousand_found_songs_are_listed_at_once() throws {
        let songs: [[String: Any]] = (0..<10_000).map { ["id": "s\($0)", "title": "Song \($0)", "key": NSNull()] }
        let state = try decoded(changed(["songs": songs, "found": songs.reversed().compactMap { $0["id"] }]))
        XCTAssertEqual(state.found.count, 10_000)
        XCTAssertEqual(state.found.first?.id, "s9999")
        // The best of the tries: a machine that stalls for a moment is slow once, a list made in more than one pass always.
        var best = TimeInterval.infinity
        let end = Date().addingTimeInterval(10)
        repeat {
            let start = Date()
            _ = state.found.count
            best = min(best, Date().timeIntervalSince(start))
        } while best >= 0.05 && Date() < end
        XCTAssertLessThan(best, 0.05)
    }

    func test_sng_04_a_search_is_one_command_with_the_text_as_typed() throws {
        let sent = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(Command.search("Morn ").text.utf8)) as? NSDictionary)
        XCTAssertEqual(sent, ["v": 1, "cmd": "search", "text": "Morn "])
    }

    /// The arrow keys move the choice through the list, and stop at its ends.
    func test_sng_04_the_arrow_keys_move_through_the_list() throws {
        let state = try decoded(changed(["songs": three]))
        XCTAssertEqual(state.picking(nil, 1), "morning", "the first")
        XCTAssertEqual(state.picking(nil, -1), "morning")
        XCTAssertEqual(state.picking("morning", 1), "dawn")
        XCTAssertEqual(state.picking("dawn", 1), "harbour")
        XCTAssertEqual(state.picking("harbour", 1), "harbour", "the last stays")
        XCTAssertEqual(state.picking("dawn", -1), "morning")
        XCTAssertEqual(state.picking("morning", -1), "morning", "the first stays")
        XCTAssertEqual(state.picking("gone", 1), "morning", "a song no longer found")
        XCTAssertNil(try decoded(changed(["songs": []])).picking(nil, 1), "nothing to choose")
        let found = try decoded(changed(["songs": three, "found": ["harbour", "dawn"]]))
        XCTAssertEqual(found.picking(nil, 1), "harbour", "through what was found, in its order")
        XCTAssertEqual(found.picking("harbour", 1), "dawn")
        XCTAssertEqual(found.picking("dawn", 1), "dawn")
    }

    /// The choice stays while its song is found, and goes when a search no longer finds it.
    func test_sng_04_the_choice_goes_with_its_song_from_the_list() throws {
        let all = try decoded(changed(["songs": three]))
        let ui = UIState()
        ui.song = "harbour"
        ui.follow(from: all, to: try decoded(changed(["search": "harb", "songs": three, "found": ["harbour"]])))
        XCTAssertEqual(ui.song, "harbour")
        ui.follow(from: all, to: try decoded(changed(["search": "dawn", "songs": three, "found": ["dawn"]])))
        XCTAssertNil(ui.song)
    }

    /// An empty list says why: nothing found for what was typed, or a library without songs.
    func test_sng_04_an_empty_list_says_why() throws {
        XCTAssertEqual(try decoded(changed(["search": "zzz", "songs": three, "found": []])).songsNote, Words.noSong("zzz"))
        XCTAssertEqual(try decoded(changed(["search": "", "songs": [], "found": []])).songsNote, Words.noSongs)
        XCTAssertNil(try decoded(changed(["search": "harb", "songs": three, "found": ["harbour"]])).songsNote)
        XCTAssertNotEqual(Words.noSong("zzz"), Words.noSongs)
        XCTAssertTrue(Words.noSong("zzz").contains("zzz"))
    }

    /// The empty list's words are on the page, in the middle of where the list would be; a list has nothing there.
    func test_sng_04_an_empty_list_shows_why_on_the_page() throws {
        let engine = EngineClient(port: 0)
        let zones = Zones(width: 1280)
        let left = zones.rail + zones.service + 2, top = zones.status + 1 + 45, bottom = 800 - zones.bottom - 1
        // A band across the middle of the list's area.
        let band = CGRect(x: left, y: (top + bottom) / 2 - 15, width: 1280 - zones.screens - 1 - left, height: 30)
        /// The pixels of the band that are not the page's background.
        func drawn(_ picture: Picture, _ bg: UInt32) -> Int {
            var n = 0
            for y in stride(from: band.minY, to: band.maxY, by: 1) {
                for x in stride(from: band.minX, to: band.maxX, by: 1) where !near(picture[x, y], bg) { n += 1 }
            }
            return n
        }
        for (day, bg) in [(false, 0x121314), (true, 0xE9EAEB)] as [(Bool, UInt32)] {
            let ui = UIState()
            ui.go(.page(.songs))
            engine.receive(try changed(["songs": three, "found": [], "search": "zzz"]))
            XCTAssertGreaterThan(drawn(try picture(of: engine, ui, day: day), bg), 50, "No song has “zzz”, day \(day)")
            engine.receive(try changed(["songs": three, "search": ""]))
            XCTAssertEqual(drawn(try picture(of: engine, ui, day: day), bg), 0, "nothing in the middle of a short list, day \(day)")
        }
    }

    /// UI-06: Songs on the rail puts the page in the middle; the chosen song has a blue edge (UI-03).
    func test_sng_04_the_songs_page_shows_the_chosen_song_in_blue() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["songs": three, "search": ""]))
        let zones = Zones(width: 1280)
        let left = zones.rail + zones.service + 2
        let middle = CGRect(x: left, y: zones.status + 1, width: 1280 - zones.screens - 1 - left, height: 800 - zones.status - zones.bottom - 2)
        for (day, blue) in [(false, 0x3E8EF7), (true, 0x0B63D6)] as [(Bool, UInt32)] {
            let ui = UIState()
            ui.go(.page(.songs))
            XCTAssertEqual(ui.page, .songs)
            XCTAssertEqual(try picture(of: engine, ui, day: day).count(blue, in: middle), 0, "nothing chosen, day \(day)")
            ui.song = "dawn"
            XCTAssertGreaterThan(try picture(of: engine, ui, day: day).count(blue, in: middle), 10, "Dawn Chorus chosen, day \(day)")
        }
    }
}
