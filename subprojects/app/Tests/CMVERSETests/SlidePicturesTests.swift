import AppKit
import XCTest
@testable import CMVERSE

/// The pictures of slides that are not on, in the cells of the Service page (UI-08) and beside the song's text (SNG-05): each comes from
/// the output and only ever stands where its own slide is.
@MainActor final class SlidePicturesTests: XCTestCase {
    private let red: UInt32 = 0xC02040, blue: UInt32 = 0x2040C0, green: UInt32 = 0x46A758
    private let zones = Zones(width: 1280)
    private let words = ["The morning comes over the water\nand every window is gold", "Sing, for the night is behind us",
                         "The harbour is waking in silence", "Sing, for the night is behind us"]

    /// A `slide_ids` of the daemon: per slide its index, text and id.
    private func ids(_ slides: [(Int, String, String?)], item: String? = "song1", song: String? = nil) throws -> String {
        let all = slides.map { ["index": $0.0, "text": $0.1, "id": $0.2 ?? NSNull()] as [String: Any] }
        let message: [String: Any] = ["v": 1, "type": "slide_ids", "item": item ?? NSNull(), "song": song ?? NSNull(), "slides": all]
        return String(decoding: try JSONSerialization.data(withJSONObject: message), as: UTF8.self)
    }
    private func drawn(_ id: String, _ colour: UInt32) throws -> String {
        #"{"v":1,"type":"slide_picture","id":"\#(id)","png":"\#(try png(colour, width: 480, height: 270))"}"#
    }
    private func notDrawn(_ id: String) -> String { #"{"v":1,"type":"slide_picture","id":"\#(id)","png":null}"# }

    /// The pictures alone, with what they send written down and no engine.
    private final class Sent { var all: [Command] = [] }
    private func pictures(pause: TimeInterval = 0.05) -> (SlidePictures, Sent) {
        let sent = Sent()
        return (SlidePictures(pause: pause) { sent.all.append($0) }, sent)
    }
    private func many(_ n: Int, from: Int = 0) -> [(Int, String, String?)] { (from..<from + n).map { ($0, "t\($0)", "s\($0)") } }

    private func cell(_ desk: Desk, _ n: Int) -> CGRect {
        let (x, y) = desk.cell(n)
        return CGRect(x: x - Desk.cellSize.width / 2, y: y - Desk.cellSize.height / 2, width: Desk.cellSize.width, height: Desk.cellSize.height)
    }
    /// Under the line with its number and label: the picture or the words. Thin letters have few pixels of their whole colour.
    private func below(_ desk: Desk, _ n: Int) -> CGRect { cell(desk, n).divided(atDistance: 26, from: .minYEdge).remainder }

    // MARK: The Service page (UI-08)

    func test_ui_08_a_cell_shows_its_slides_picture_when_it_comes_and_the_text_until_then() throws {
        let engine = EngineClient(port: 0), desk = Desk(engine)
        defer { desk.close() }
        engine.receive(running)
        desk.wait()
        let text: UInt32 = 0x8A8E93
        engine.receive(try ids([(0, words[0], "a"), (1, words[1], "b"), (2, words[2], "c"), (3, words[3], "b")]))
        desk.wait()
        var seen = try desk.picture()
        for n in 1...4 { XCTAssertGreaterThan(seen.count(text, in: below(desk, n)), 3, "cell \(n) has its words") }

        engine.receive(try drawn("b", red))
        engine.receive(try drawn("c", blue))
        desk.wait()
        seen = try desk.picture()
        let whole = Int((Desk.cellSize.width - 4) * (Desk.cellSize.width - 4) * 9 / 16)
        for (n, colour) in [(2, red), (3, blue), (4, red)] {
            XCTAssertEqual(Double(seen.count(colour, in: cell(desk, n))), Double(whole), accuracy: Double(whole) * 0.04, "cell \(n), its whole picture")
            XCTAssertEqual(seen.count(text, in: below(desk, n)), 0, "cell \(n): no words over it")
        }
        XCTAssertEqual(seen.count(red, in: cell(desk, 1)) + seen.count(blue, in: cell(desk, 1)), 0)
        XCTAssertGreaterThan(seen.count(text, in: below(desk, 1)), 3, "this one has none yet")
    }

    /// The edges, the label and the key are those from before the pictures.
    func test_ui_08_the_picture_leaves_the_edge_and_the_label_free() throws {
        let engine = EngineClient(port: 0), desk = Desk(engine)
        defer { desk.close() }
        engine.receive(running)
        desk.wait()
        let before = try desk.picture()
        engine.receive(try ids(words.enumerated().map { ($0, $1, "s") }))
        engine.receive(try drawn("s", red))
        desk.wait()
        let after = try desk.picture()
        for n in 1...4 {
            let cell = cell(desk, n), head = CGRect(x: cell.minX, y: cell.minY, width: cell.width, height: 22)
            XCTAssertGreaterThan(after.count(red, in: cell), 5000)
            XCTAssertEqual(after.count(green, in: cell), before.count(green, in: cell), "cell \(n), its edge")
            for colour in [0xD8DADC, 0x55595E, green] as [UInt32] { XCTAssertEqual(after.count(colour, in: head), before.count(colour, in: head), "cell \(n)") }
        }
        XCTAssertGreaterThan(after.count(green, in: cell(desk, 1)), after.count(green, in: cell(desk, 2)) + 200, "live wide, next thin")
    }

    /// Darker, not gone, as its words are.
    func test_ui_08_the_picture_of_a_slide_that_is_past_is_darker() throws {
        let engine = EngineClient(port: 0), desk = Desk(engine)
        defer { desk.close() }
        engine.receive(try changed(["live": ["item": "song1", "index": 1, "aside": NSNull()], "next": ["item": "song1", "index": 2, "aside": NSNull()]]))
        desk.wait()
        engine.receive(try ids(words.enumerated().map { ($0, $1, "s") }))
        engine.receive(try drawn("s", red))
        desk.wait()
        let seen = try desk.picture(), at = { (n: Int) in let (x, y) = desk.cell(n); return seen[x, y] }
        XCTAssertTrue(near(at(2), red), "live")
        XCTAssertTrue(near(at(3), red), "to come")
        let past = at(1) >> 16
        XCTAssertLessThan(past, 0xA0)
        XCTAssertGreaterThan(past, 0x40)
    }

    /// Never the picture of other words: from the state with an edit until the ids that go with it, the cell has its new text.
    func test_ui_08_other_words_never_have_the_old_picture() throws {
        let engine = EngineClient(port: 0), desk = Desk(engine)
        defer { desk.close() }
        engine.receive(running)
        desk.wait()
        engine.receive(try ids([(0, words[0], "a"), (1, words[1], "b")]))
        engine.receive(try drawn("a", red))
        engine.receive(try drawn("b", red))
        desk.wait()
        XCTAssertGreaterThan(try desk.picture().count(red, in: cell(desk, 2)), 5000)
        engine.receive(running.replacingOccurrences(of: "\"label\":\"C\",\"text\":\"Sing", with: "\"label\":\"C\",\"text\":\"Ring"))
        desk.wait()
        var seen = try desk.picture()
        XCTAssertEqual(seen.count(red, in: cell(desk, 2)), 0, "edited")
        XCTAssertGreaterThan(seen.count(red, in: cell(desk, 1)), 5000, "not edited")
        // Another look: the same words, other scenes. The old pictures go with the ids.
        engine.receive(try ids([(0, words[0], "a2"), (1, words[1].replacingOccurrences(of: "Sing", with: "Ring"), nil)]))
        desk.wait()
        seen = try desk.picture()
        XCTAssertEqual(seen.count(red, in: cell(desk, 1)) + seen.count(red, in: cell(desk, 2)), 0)
        // Another item in the middle: its cells do not take those of the song.
        engine.receive(try ids([(0, words[0], "a"), (1, words[1], "b")]))
        engine.receive(running)
        desk.wait()
        XCTAssertGreaterThan(try desk.picture().count(red, in: cell(desk, 1)), 5000)
        XCTAssertNil(engine.slidePictures.picture(.item("welcome"), 0, words[0]))
        XCTAssertNil(engine.slidePictures.picture(.song("song1"), 0, words[0]))
    }

    /// The page asks for what is in sight, and again for another item; what it asked is no command to the screens.
    func test_ui_08_the_page_asks_for_the_slides_in_sight() async throws {
        let slides = (0..<150).map { ["label": NSNull(), "text": "Slide \($0)"] as [String: Any] }
        let service: [String: Any] = ["id": "sunday", "name": "Sunday", "look": "", "items": [["id": "long", "kind": "slides", "title": "Long", "slides": slides],
                                                                                          ["id": "short", "kind": "slides", "title": "Short", "slides": Array(slides.prefix(2))]]]
        let fake = try FakeEngine(greeting: try changed(["service": service, "live": NSNull(), "next": ["item": "long", "index": 0, "aside": NSNull()]]))
        let engine = EngineClient(port: fake.port, retry: 0.05), ui = UIState(), run = Task { await engine.run() }
        await eventually("a state") { engine.state != nil }
        let desk = Desk(engine, ui)
        defer { run.cancel(); fake.stop(); desk.close() }
        await eventually("asked") { fake.asked.contains { $0.contains(#""item":"long""#) } }
        desk.wait()
        let first = try XCTUnwrap(SlidePicturesTests.slides(fake.asked.last))
        XCTAssertTrue(first.starts(with: [0, 1, 2, 3, 4, 5]), "\(first)")
        XCTAssertLessThan(first.count, 60, "not the whole item")
        // Go took it far down.
        fake.say(try changed(["service": service, "live": ["item": "long", "index": 120, "aside": NSNull()], "next": ["item": "long", "index": 121, "aside": NSNull()]]))
        await eventually("scrolled") { SlidePicturesTests.slides(fake.asked.last)?.contains(120) == true }
        desk.wait()
        XCTAssertLessThan(try XCTUnwrap(SlidePicturesTests.slides(fake.asked.last)).count, 90)
        ui.look(at: "short", in: try XCTUnwrap(engine.state))
        await eventually("the other item") { fake.asked.last.map { $0.contains(#""item":"short""#) && SlidePicturesTests.slides($0) == [0, 1] } == true }
        ui.go(.page(.screens))
        await eventually("nothing in sight") { SlidePicturesTests.slides(fake.asked.last) == [] }
        XCTAssertEqual(fake.heard, [])
    }

    private static func slides(_ text: String?) -> [Int]? {
        text.flatMap { try? JSONSerialization.jsonObject(with: Data($0.utf8)) as? [String: Any] }?["slides"] as? [Int]
    }

    // MARK: Asking

    func test_ui_08_pictures_are_asked_by_the_16_and_the_next_when_those_are_there() throws {
        let (pictures, sent) = pictures()
        // The first three are one slide: asked once. One has no picture at all.
        var slides = many(40)
        slides[1].2 = "s0"; slides[2].2 = "s0"; slides[3].2 = nil
        pictures.receive(try ids(slides))
        let first = ["s0"] + (4...18).map { "s\($0)" }
        XCTAssertEqual(sent.all, [.drawSlides(first)])
        for id in first.dropLast() { pictures.receive(try drawn(id, red)) }
        XCTAssertEqual(sent.all.count, 1)
        // One that cannot be drawn is an answer too, and is not asked again.
        pictures.receive(notDrawn("s18"))
        XCTAssertEqual(sent.all.last, .drawSlides((19...34).map { "s\($0)" }))
        for n in 19...34 { pictures.receive(try drawn("s\(n)", red)) }
        XCTAssertEqual(sent.all.last, .drawSlides((35...39).map { "s\($0)" }))
        for n in 35...39 { pictures.receive(try drawn("s\(n)", red)) }
        XCTAssertEqual(sent.all.count, 3, "all are there")
        XCTAssertNotNil(pictures.picture(.item("song1"), 1, "t1"))
        XCTAssertNil(pictures.picture(.item("song1"), 18, "t18"))
        XCTAssertNil(pictures.picture(.item("song1"), 3, "t3"))
        // What is there is not asked again.
        pictures.receive(try ids(slides + [(40, "t40", "s40")]))
        XCTAssertEqual(sent.all.last, .drawSlides(["s40"]))
    }

    func test_ui_08_a_picture_that_cannot_be_read_leaves_the_text_and_asks_the_next() throws {
        let (pictures, sent) = pictures()
        pictures.receive(try ids(many(17)))
        for n in 0..<15 { pictures.receive(try drawn("s\(n)", red)) }
        pictures.receive(#"{"v":1,"type":"slide_picture","id":"s15","png":"not a picture"}"#)
        XCTAssertEqual(sent.all.last, .drawSlides(["s16"]))
        XCTAssertNil(pictures.picture(.item("song1"), 15, "t15"))
        for wrong in ["{}", #"{"v":1,"type":"slide_ids"}"#, #"{"v":2,"type":"slide_ids","item":"song1","song":null,"slides":[]}"#, #"{"v":1,"type":"slide_picture"}"#] {
            pictures.receive(wrong)
        }
        XCTAssertNotNil(pictures.picture(.item("song1"), 0, "t0"), "what it does not know changes nothing")
        XCTAssertEqual(sent.all.count, 2)
    }

    /// Newest wins: what scrolled away is not waited for.
    func test_ui_08_other_slides_in_sight_are_asked_at_once() throws {
        let (pictures, sent) = pictures()
        pictures.receive(try ids(many(12)))
        pictures.receive(try ids(many(12, from: 50)))
        XCTAssertEqual(sent.all, [.drawSlides((0..<12).map { "s\($0)" }), .drawSlides((50..<62).map { "s\($0)" })])
        // One that was on its way still counts when it is seen again.
        pictures.receive(try drawn("s3", red))
        pictures.receive(try ids([(3, "t3", "s3")]))
        XCTAssertNotNil(pictures.picture(.item("song1"), 3, "t3"))
        XCTAssertEqual(sent.all.count, 2)
    }

    /// The engine started again knows nothing of this app: it hears once more what is in sight. What was drawn is still right.
    func test_eng_07_a_new_connection_asks_again_and_keeps_what_was_drawn() async throws {
        let (pictures, sent) = pictures()
        for n in 0..<3 { pictures.see(.item("song1"), n, true) }
        await eventually("asked in one") { sent.all == [.watchSlides(.item("song1"), [0, 1, 2])] }
        pictures.receive(try ids(many(3)))
        pictures.receive(try drawn("s0", red))
        pictures.connected()
        XCTAssertEqual(sent.all.last, .watchSlides(.item("song1"), [0, 1, 2]))
        XCTAssertNotNil(pictures.picture(.item("song1"), 0, "t0"))
        pictures.receive(try ids(many(3)))
        XCTAssertEqual(sent.all.last, .drawSlides(["s1", "s2"]))
    }

    /// OUT: without an output, or with one that waits, the pictures that are right stay, and nothing is said.
    func test_eng_07_without_an_output_the_pictures_stay() throws {
        let engine = EngineClient(port: 0), desk = Desk(engine)
        defer { desk.close() }
        engine.receive(try changed(["output": ["on": true, "ready": true]]))
        desk.wait()
        engine.receive(try ids([(0, words[0], "a")]))
        engine.receive(try drawn("a", red))
        engine.receive(running)
        desk.wait()
        XCTAssertGreaterThan(try desk.picture().count(red, in: cell(desk, 1)), 5000)
        XCTAssertEqual(engine.problems, [])
    }

    func test_ui_08_what_is_kept_has_a_limit_and_never_costs_a_slide_in_sight() throws {
        let (pictures, _) = pictures()
        pictures.receive(try ids(many(5)))
        for n in 0..<5 { pictures.receive(try drawn("s\(n)", red)) }
        for start in stride(from: 5, to: 205, by: 20) {
            pictures.receive(try ids(many(5) + many(20, from: start)))
            for n in start..<start + 20 { pictures.receive(try drawn("s\(n)", red)) }
        }
        XCTAssertLessThanOrEqual(pictures.kept, 100)
        for n in [0, 4, 185, 204] { XCTAssertNotNil(pictures.picture(.item("song1"), n, "t\(n)"), "\(n)") }
        pictures.receive(try ids(many(1, from: 5)))
        XCTAssertNil(pictures.picture(.item("song1"), 5, "t5"), "the oldest went")
    }

    /// A page that goes says so late; the next one's slides are what is in sight by then.
    func test_ui_08_a_page_that_goes_takes_nothing_from_the_next() async throws {
        let (pictures, sent) = pictures()
        pictures.see(.item("song1"), 0, true)
        pictures.see(.song("morning"), 0, true)
        pictures.see(.item("song1"), 0, false)
        await eventually("asked") { sent.all == [.watchSlides(.song("morning"), [0])] }
        pictures.see(.song("morning"), 0, false)
        await eventually("nothing in sight") { sent.all.last == .watchSlides(.song("morning"), []) }
    }

    // MARK: Beside the song's text (SNG-05)

    /// Typing never fills a queue: the pictures are asked when the keys rest, and only the last ones.
    func test_sng_05_typing_fast_asks_only_for_the_last_slides() async throws {
        let (pictures, sent) = pictures(pause: 0.2)
        for n in 0..<20 {
            pictures.receive(try ids([(0, "first", "a"), (1, "typed \(n)", "k\(n)")], item: nil, song: "morning"))
            try await Task.sleep(nanoseconds: 5_000_000)
        }
        XCTAssertEqual(sent.all, [])
        await eventually("the keys rest") { !sent.all.isEmpty }
        XCTAssertEqual(sent.all, [.drawSlides(["a", "k19"])])
        pictures.receive(try drawn("a", red))
        pictures.receive(try drawn("k19", red))
        XCTAssertNotNil(pictures.picture(.song("morning"), 1, "typed 19"))
        // Text first: the slide typed in has its words, the other keeps its picture.
        pictures.receive(try ids([(0, "first", "a"), (1, "typed 20", "k20")], item: nil, song: "morning"))
        XCTAssertNotNil(pictures.picture(.song("morning"), 0, "first"))
        XCTAssertNil(pictures.picture(.song("morning"), 1, "typed 20"))
    }

    func test_sng_05_the_slides_beside_the_text_show_their_pictures() async throws {
        let fake = try FakeEngine(greeting: try changed(["songs": [["id": "morning", "title": "Morning Over Water", "key": "G"]], "search": ""]))
        let engine = EngineClient(port: fake.port, retry: 0.05), ui = UIState(), run = Task { await engine.run() }
        await eventually("a state") { engine.state != nil }
        ui.go(.page(.songs))
        let desk = Desk(engine, ui)
        defer { run.cancel(); fake.stop(); desk.close() }
        ui.songDraft = try SongEditorTests.draft()
        fake.say(try SongEditorTests.broken([("V1", "The morning comes"), ("C", "Sing")]))
        await eventually("the slides") { engine.broken != nil }
        await eventually("the page asks") { fake.asked.last == Command.watchSlides(.song("morning"), [0, 1]).text }
        let beside = CGRect(x: 1280 - zones.screens - 1 - 190, y: zones.status + 1, width: 190, height: 604)
        XCTAssertEqual(try desk.picture().count(red, in: beside), 0)
        fake.say(try ids([(0, "The morning comes", "a"), (1, "Sing", "b")], item: nil, song: "morning"))
        await eventually("the pictures are asked") { fake.asked.last == Command.drawSlides(["a", "b"]).text }
        fake.say(try drawn("a", red))
        fake.say(try drawn("b", blue))
        await eventually("both are there") { desk.wait(0.05); return (try? desk.picture().count(blue, in: beside)) ?? 0 > 5000 }
        let seen = try desk.picture()
        XCTAssertGreaterThan(seen.count(red, in: beside), 10_000)
        XCTAssertGreaterThan(seen.count(blue, in: beside), 10_000)
        let under = (0..<604).first { near(seen[beside.midX, beside.minY + CGFloat($0)], blue) }
        // The next key: its words at once, and the picture of the old ones gone. What is under it stays where it is.
        fake.say(try SongEditorTests.broken([("V1", "The morning came"), ("C", "Sing")]))
        await eventually("the old one is gone") { desk.wait(0.05); return (try? desk.picture().count(red, in: beside)) ?? 1 == 0 }
        let typed = try desk.picture()
        XCTAssertEqual(typed.count(red, in: beside), 0)
        XCTAssertGreaterThan(typed.count(blue, in: beside), 10_000)
        XCTAssertNotNil(under)
        XCTAssertEqual((0..<604).first { near(typed[beside.midX, beside.minY + CGFloat($0)], blue) }, under)
    }

    // MARK: VoiceOver (UI-15)

    func test_ui_15_a_slide_is_read_with_its_words_also_with_a_picture() {
        XCTAssertEqual(Words.slideLabel(2, "C", "Sing"), "Slide 2, C: Sing")
        XCTAssertEqual(Words.slideLabel(2, "C", "Sing", "Zing"), "Slide 2, C: Sing. Zing")
        XCTAssertEqual(Words.slideLabel(1, nil, "Good morning"), "Slide 1: Good morning")
    }
}
