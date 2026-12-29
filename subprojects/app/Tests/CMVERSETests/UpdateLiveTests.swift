import XCTest
@testable import CMVERSE

/// *Update live* in the app (LIV-09): it shows when a screen would look different, on every page.
@MainActor final class UpdateLiveTests: XCTestCase {
    private var tasks: [Task<Void, Never>] = []
    override func tearDown() async throws { tasks.forEach { $0.cancel() }; tasks = [] }

    /// At the right end of the row above the keys: 110 wide, 36 high.
    private let button: CGRect = {
        let zones = Zones(width: 1280)
        return CGRect(x: 1280 - zones.screens - 1 - 10 - 110, y: 800 - zones.bottom + 10, width: 110, height: 36)
    }()
    private let gone: [String: Any] = ["item": "song1", "index": 0, "aside": NSNull(), "gone": true]

    func test_liv_09_update_live_shows_in_amber_on_every_page_and_sends_its_command() async throws {
        let fake = try FakeEngine(greeting: try changed(["changed": true]))
        defer { fake.stop() }
        let engine = EngineClient(port: fake.port, retry: 0.05)
        tasks.append(Task { await engine.run() })
        await eventually("online") { engine.link == .online && engine.state != nil }
        XCTAssertNil(engine.updateOff)
        for (day, amber) in [(false, 0xF5A524), (true, 0xB36B00)] as [(Bool, UInt32)] {
            for page in [UIState.Page.service, .songs, .layouts, .screens] {
                let ui = UIState()
                ui.go(.page(page))
                XCTAssertGreaterThan(try picture(of: engine, ui, day: day).count(amber, in: button), 200, "\(page), day \(day)")
            }
        }
        let desk = Desk(engine)
        defer { desk.close() }
        try desk.click(button.midX, button.midY)
        await eventually("the command") { fake.heard.contains { $0.contains("update_live") } }
    }

    /// UI-10: until *Update live* the GO block has the words the screens have, not those that wait.
    func test_liv_09_the_go_block_says_what_is_on_while_an_edit_waits() throws {
        let words: [String: Any] = ["label": "V1", "text": "The old words\nof the verse"]
        let state = try decoded(try changed(["changed": true, "words": words]))
        XCTAssertEqual(state.now, EngineState.Words(place: "Morning Over Water · 1 of 4", label: "V1", first: "The old words"))
        XCTAssertEqual(try decoded(try changed(["live": gone, "words": words])).now,
                       EngineState.Words(place: "Morning Over Water", label: "V1", first: "The old words"), "the screens keep it")
        XCTAssertEqual(try decoded(running).now?.first, "The morning comes over the water", "an engine that is older")
    }

    func test_liv_09_it_is_not_there_when_nothing_would_look_different() throws {
        for state in [running, try changed(["changed": false])] {
            let engine = EngineClient(port: 0)
            engine.receive(state)
            XCTAssertEqual(try picture(of: engine).count(0xF5A524, in: button), 0)
        }
    }

    func test_liv_09_it_is_off_with_the_reason_when_the_live_slide_is_gone() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["changed": true, "live": gone]))
        XCTAssertEqual(engine.updateOff, Words.liveSlideGone)
        XCTAssertEqual(try picture(of: engine).count(0xF5A524, in: button), 0, "off is dim")
    }
}
