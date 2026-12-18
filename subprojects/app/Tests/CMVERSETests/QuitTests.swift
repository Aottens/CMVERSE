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
        XCTAssertFalse(Quitting.asks(EngineClient(port: 0)), "no engine: nothing to ask about")
        let without = EngineClient(port: 0)
        without.receive(running)
        XCTAssertFalse(Quitting.asks(without), "no output: no screen goes dark")
        for output in [["on": true, "ready": true], ["on": false, "ready": false]] {
            let with = EngineClient(port: 0)
            with.receive(try changed(["output": output]))
            XCTAssertTrue(Quitting.asks(with), "\(output)")
        }
    }

    func test_ui_14_the_question_says_the_screens_go_dark_and_return_cancels() {
        let question = Quitting.question()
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
}
