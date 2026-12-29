import AppKit
import XCTest
@testable import CMVERSE

/// UI-14 and UI-18: *Quit* asks while an output is there, sends `quit` and starts no engine again (ENG-05).
@MainActor final class QuitTests: XCTestCase {
    private var tasks: [Task<Void, Never>] = []

    override func tearDown() async throws { tasks.forEach { $0.cancel() }; tasks = [] }

    private func json(_ text: String) -> NSDictionary? {
        (try? JSONSerialization.jsonObject(with: Data(text.utf8))) as? NSDictionary
    }

    func test_ui_14_quitting_asks_only_while_an_output_is_there() throws {
        XCTAssertFalse(Quitting.asks(EngineClient(port: 0), UIState()), "no engine: nothing to ask about")
        let without = EngineClient(port: 0)
        without.receive(running)
        XCTAssertFalse(Quitting.asks(without, UIState()), "no output: no screen goes dark")
        for output in [["on": true, "ready": true], ["on": false, "ready": false]] {
            let with = EngineClient(port: 0)
            with.receive(try changed(["output": output]))
            XCTAssertTrue(Quitting.asks(with, UIState()), "\(output)")
        }
    }

    func test_ui_14_the_question_says_the_screens_go_dark_and_return_cancels() throws {
        let engine = EngineClient(port: 0)
        engine.receive(try changed(["output": ["on": true, "ready": true]]))
        let question = Quitting.question(engine, UIState())
        XCTAssertEqual(question.messageText, Words.quitQuestion)
        XCTAssertEqual(question.informativeText, Words.screensGoDark)
        XCTAssertEqual(question.buttons.map(\.title), [Words.quit, Words.cancel])
        XCTAssertEqual(question.buttons.first?.keyEquivalent, "", "Return never quits")
        XCTAssertEqual(question.buttons.last?.keyEquivalent, "\r")
    }

    func test_ui_18_after_quit_the_app_starts_no_engine() throws {
        let log = FileManager.default.temporaryDirectory.appendingPathComponent("cmverse-quit-\(UUID().uuidString).log")
        defer { try? FileManager.default.removeItem(at: log) }
        let started = DaemonLauncher(program: URL(fileURLWithPath: "/bin/sleep"), arguments: ["5"], log: log)
        started.start()
        let pid = try XCTUnwrap(started.pid, "a launcher that did not quit starts it")
        kill(pid, SIGTERM)

        let quitted = DaemonLauncher(program: URL(fileURLWithPath: "/bin/sleep"), arguments: ["5"], log: log)
        quitted.quit()
        quitted.start()
        XCTAssertNil(quitted.pid)
    }

    func test_ui_18_quit_sends_the_command_and_then_lets_the_app_go() async throws {
        let fake = try FakeEngine(greeting: try changed(["output": ["on": true, "ready": true]]))
        defer { fake.stop() }
        let engine = EngineClient(port: fake.port, retry: 0.05, timeout: 2)
        tasks.append(Task { await engine.run() })
        await eventually("online") { engine.link == .online }
        var done = false
        engine.quit { done = true }
        await eventually("let go") { done }
        await eventually("heard") { !fake.heard.isEmpty }
        XCTAssertEqual(fake.heard.map(json), [json(Command.quit.text)])
    }

    func test_ui_18_without_an_engine_the_app_goes_at_once() {
        var done = false
        EngineClient(port: 0).quit { done = true }
        XCTAssertTrue(done)
    }

    func test_ui_18_closing_the_main_window_is_quit() {
        var asked = 0
        let close = QuitOnClose(original: nil) { asked += 1 }
        let window = NSWindow(contentRect: .zero, styleMask: .titled, backing: .buffered, defer: true)
        window.isReleasedWhenClosed = false
        XCTAssertFalse(close.windowShouldClose(window), "the window stays until the app goes")
        XCTAssertEqual(asked, 1)
    }

    // MARK: What is not saved (UI-14, FIX-109)

    /// A window with a song that is typed on, or a layout that is changed.
    private func typed() throws -> UIState {
        let ui = UIState()
        ui.page = .songs
        ui.songDraft = try SongEditorTests.draft()
        ui.songDraft?.text += "\nmore"
        return ui
    }
    private static let full: [String: Any] = ["id": "full", "name": "Full", "width": 1920, "height": 1080,
                                              "boxes": [["x": 100, "y": 100, "w": 800, "h": 400, "content": "slide"] as [String: Any]]]
    private func resized() throws -> UIState {
        let ui = UIState()
        ui.page = .layouts
        ui.draft = LayoutDraft(try layout(Self.full))
        ui.draft?.resize(width: 1280, height: 1080)
        XCTAssertEqual(ui.draft?.changed, true)
        return ui
    }

    func test_ui_14_quitting_asks_when_a_song_or_a_layout_is_not_saved() throws {
        let engine = EngineClient(port: 0)
        engine.receive(running)
        XCTAssertTrue(Quitting.asks(engine, try typed()))
        XCTAssertTrue(Quitting.asks(engine, try resized()))
        let ui = try typed()
        ui.songDraft?.revert()
        XCTAssertFalse(Quitting.asks(engine, ui), "open and as it was saved: nothing is lost")
        ui.songDraft = .new(title: "Quiet Harbour")
        XCTAssertFalse(Quitting.asks(engine, ui), "a new song with nothing typed (SNG-15)")
        ui.songDraft?.text = "V1:\nCalm"
        XCTAssertTrue(Quitting.asks(engine, ui))
    }

    func test_ui_14_one_question_says_what_is_not_saved_and_that_the_screens_go_dark() throws {
        let engine = EngineClient(port: 0)
        engine.receive(running)
        var question = Quitting.question(engine, try typed())
        XCTAssertEqual(question.messageText, Words.quitQuestion)
        XCTAssertEqual(question.informativeText, Words.songNotSaved)
        XCTAssertEqual(question.buttons.map(\.title), [Words.save, Words.dontSave, Words.cancel])
        XCTAssertEqual(question.buttons.map(\.isEnabled), [true, true, true])
        XCTAssertEqual(question.buttons.last?.keyEquivalent, "\r", "Return cancels (UI-18)")
        XCTAssertFalse(question.buttons.dropLast().contains { $0.keyEquivalent == "\r" })
        XCTAssertEqual(Quitting.question(engine, try resized()).informativeText, Words.layoutNotSaved)
        engine.receive(try changed(["output": ["on": true, "ready": true]]))
        question = Quitting.question(engine, try typed())
        XCTAssertEqual(question.informativeText, Words.songNotSaved + "\n" + Words.screensGoDark)
        XCTAssertEqual(question.buttons.count, 3)
    }

    /// What the page's own *Save* would be off for is off here too, with the reason in sight.
    func test_ui_14_save_is_off_with_the_reason_when_it_cannot_be_saved() throws {
        let engine = EngineClient(port: 0)
        engine.receive(running)
        let ui = try typed()
        ui.songDraft?[.title] = ""
        engine.receive(try SongEditorTests.broken([], refused: "A song needs a title."))
        var question = Quitting.question(engine, ui)
        XCTAssertEqual(question.buttons.map(\.isEnabled), [false, true, true])
        XCTAssertEqual(question.informativeText, Words.songNotSaved + "\n" + Words.cannotSave("A song needs a title."))
        engine.receive(try changed(["locked": true]))
        question = Quitting.question(engine, try resized())
        XCTAssertEqual(question.buttons.map(\.isEnabled), [false, true, true])
        XCTAssertEqual(question.informativeText, Words.layoutNotSaved + "\n" + Words.cannotSave(Words.lockedLayouts))
    }

    /// UI-18: without an engine nothing can be saved, and nothing is lost without a word.
    func test_ui_18_without_an_engine_quit_asks_only_for_what_is_not_saved() throws {
        let engine = EngineClient(port: 0)
        var asked: [NSAlert] = []
        let begin = { (ui: UIState, answer: NSApplication.ModalResponse) in
            Quitting.begin(engine, ui, launcher: nil, ask: { asked.append($0); return answer }, reply: { _ in XCTFail("answered at once") })
        }
        XCTAssertEqual(begin(UIState(), .alertThirdButtonReturn), .terminateNow)
        XCTAssertEqual(asked.count, 0)
        XCTAssertEqual(begin(try typed(), .alertThirdButtonReturn), .terminateCancel)
        XCTAssertEqual(asked.first?.buttons.map(\.isEnabled), [false, true, true])
        XCTAssertEqual(asked.first?.informativeText, Words.songNotSaved + "\n" + Words.cannotSave(Words.commandsOff))
        XCTAssertEqual(begin(try typed(), .alertSecondButtonReturn), .terminateNow, "Don't Save")
    }

    /// *Quit* on a connection that lives: what was heard, what was asked and what the app was told.
    @MainActor private final class Try {
        let fake: FakeEngine, engine: EngineClient, launcher: DaemonLauncher
        var asked: [NSAlert] = [], replies: [Bool] = []
        init(_ greeting: String = running) throws {
            fake = try FakeEngine(greeting: greeting)
            engine = EngineClient(port: fake.port, retry: 0.05, timeout: 2)
            launcher = DaemonLauncher(program: URL(fileURLWithPath: "/bin/sleep"), arguments: ["5"],
                                      log: FileManager.default.temporaryDirectory.appendingPathComponent("cmverse-quit-\(UUID().uuidString).log"))
        }
        func begin(_ ui: UIState, _ answer: NSApplication.ModalResponse, within: TimeInterval = 5) -> NSApplication.TerminateReply {
            Quitting.begin(engine, ui, launcher: launcher, within: within, ask: { self.asked.append($0); return answer }, reply: { self.replies.append($0) })
        }
        func heard(_ command: String) -> Bool { fake.heard.contains { $0.contains("\"cmd\":\"\(command)\"") } }
        /// The engine can still be started: the app stays.
        func canStart() -> Bool {
            launcher.start()
            defer { launcher.pid.map { _ = kill($0, SIGTERM) } }
            return launcher.pid != nil
        }
    }
    private func online(_ greeting: String = running) async throws -> Try {
        let t = try Try(greeting)
        tasks.append(Task { await t.engine.run() })
        await eventually("online") { t.engine.link == .online }
        return t
    }

    func test_ui_14_cancel_leaves_everything_as_it_is() async throws {
        let t = try await online(), ui = try typed(), before = ui.songDraft
        defer { t.fake.stop() }
        XCTAssertEqual(t.begin(ui, .alertThirdButtonReturn), .terminateCancel)
        try? await Task.sleep(nanoseconds: 200_000_000)
        XCTAssertEqual(ui.songDraft, before)
        XCTAssertEqual(t.fake.heard, [])
        XCTAssertEqual(t.replies, [])
        XCTAssertTrue(t.canStart())
    }

    func test_ui_14_dont_save_quits_without_saving() async throws {
        let t = try await online(), ui = try typed()
        defer { t.fake.stop() }
        XCTAssertEqual(t.begin(ui, .alertSecondButtonReturn), .terminateLater)
        await eventually("let go") { t.replies == [true] }
        await eventually("quit") { t.heard("quit") }
        XCTAssertFalse(t.heard("song"))
        XCTAssertEqual(t.asked.count, 1)
        XCTAssertFalse(t.canStart())
    }

    func test_ui_14_save_quits_only_after_the_engine_says_that_it_is_saved() async throws {
        let t = try await online(), ui = try typed()
        defer { t.fake.stop() }
        let sent = try XCTUnwrap(ui.songDraft?.breaking)
        XCTAssertEqual(t.begin(ui, .alertFirstButtonReturn), .terminateLater)
        await eventually("the song is sent") { t.heard("song") }
        XCTAssertEqual(try SongEditorTests.song(sent)["text"] as? String, ui.songDraft?.text)
        // Another song's answer, and a state with nothing new, are not the word it waits for.
        t.fake.say(try SongEditorTests.message(["id": "dawn", "title": "Dawn", "text": ""]))
        t.fake.say(try changed(["search": "x"]))
        try? await Task.sleep(nanoseconds: 300_000_000)
        XCTAssertFalse(t.heard("quit"), "not answered yet")
        XCTAssertEqual(t.replies, [])
        t.fake.say(try SongEditorTests.message())
        await eventually("let go") { t.replies == [true] }
        await eventually("quit") { t.heard("quit") }
        XCTAssertEqual(t.asked.count, 1)
        XCTAssertFalse(t.canStart())
    }

    func test_ui_14_a_layout_is_saved_when_the_engine_has_it() async throws {
        for new in [false, true] {
            let old = new ? [] : [Self.full]
            let t = try await online(try changed(["layouts": old])), ui = try resized()
            defer { t.fake.stop() }
            XCTAssertEqual(t.begin(ui, .alertFirstButtonReturn), .terminateLater)
            await eventually("the layout is sent") { t.heard("layout") }
            t.fake.say(try changed(["layouts": old, "search": "x"]))
            try? await Task.sleep(nanoseconds: 200_000_000)
            XCTAssertFalse(t.heard("quit"), "the engine has the old one")
            t.fake.say(try changed(["layouts": [Self.full.merging(["width": 1280]) { $1 }]]))
            await eventually("let go") { t.replies == [true] }
            await eventually("quit") { t.heard("quit") }
        }
    }

    func test_ui_14_a_refused_save_keeps_the_app_open_and_says_why() async throws {
        let old: [String: Any] = ["level": "warning", "text": "An old line."]
        let t = try await online(try changed(["messages": [old]])), ui = try typed()
        defer { t.fake.stop() }
        XCTAssertEqual(t.begin(ui, .alertFirstButtonReturn), .terminateLater)
        await eventually("the song is sent") { t.heard("song") }
        t.fake.say(try changed(["messages": [["level": "warning", "text": "That song is not in the library any more."], old]]))
        await eventually("stays") { t.replies == [false] }
        await eventually("says why") { t.asked.count == 2 }
        XCTAssertEqual(t.asked.last?.messageText, Words.notSavedStays)
        XCTAssertEqual(t.asked.last?.informativeText, "That song is not in the library any more.")
        XCTAssertEqual(ui.songDraft?.changed, true)
        XCTAssertFalse(t.heard("quit"))
        XCTAssertTrue(t.canStart())
    }

    /// A line that was there before is no news and brings no state: it is shown when the wait is over.
    func test_ui_14_no_answer_keeps_the_app_open_and_says_so() async throws {
        for lines in [[], ["The same line."]] {
            let t = try await online(try changed(["messages": lines.map { ["level": "warning", "text": $0] }])), ui = try typed()
            defer { t.fake.stop() }
            XCTAssertEqual(t.begin(ui, .alertFirstButtonReturn, within: 0.3), .terminateLater)
            await eventually("stays") { t.replies == [false] }
            await eventually("says why") { t.asked.count == 2 }
            XCTAssertEqual(t.asked.last?.informativeText, ([Words.noAnswer] + lines).joined(separator: "\n"))
            XCTAssertFalse(t.heard("quit"))
            XCTAssertEqual(ui.songDraft?.changed, true)
        }
    }

    func test_ui_14_an_engine_that_goes_while_it_saves_keeps_the_app_open() async throws {
        let t = try await online(), ui = try typed()
        XCTAssertEqual(t.begin(ui, .alertFirstButtonReturn), .terminateLater)
        await eventually("the song is sent") { t.heard("song") }
        t.fake.stop()
        await eventually("stays") { t.replies == [false] }
        await eventually("says why") { t.asked.count == 2 }
        XCTAssertEqual(t.asked.last?.informativeText, Words.engineLost)
        XCTAssertEqual(ui.songDraft?.changed, true)
    }
}
