import XCTest
@testable import CMVERSE

/// The connection with the daemon: ENG-05, ENG-12 and ENG-11's side of the app, against a fake engine on this Mac.
@MainActor final class ConnectionTests: XCTestCase {
    private var tasks: [Task<Void, Never>] = []

    override func tearDown() async throws { tasks.forEach { $0.cancel() }; tasks = [] }

    /// A client that tries again every 50 ms, so that a test does not wait.
    private func client(port: UInt16, timeout: TimeInterval = 2, start: @escaping @MainActor () -> Void = {}) -> EngineClient {
        let engine = EngineClient(port: port, retry: 0.05, timeout: timeout, nobodyListens: start)
        tasks.append(Task { await engine.run() })
        return engine
    }

    func test_eng_05_the_app_draws_the_state_it_gets_and_every_new_one() async throws {
        let fake = try FakeEngine(greeting: running)
        defer { fake.stop() }
        let engine = client(port: fake.port)
        await eventually("the first state") { engine.link == .online && engine.state?.live?.index == 0 }
        fake.say(try changed(["live": ["item": "song1", "index": 1, "aside": NSNull()] as [String: Any]]))
        await eventually("the next state") { engine.state?.live?.index == 1 }
    }

    func test_eng_05_when_the_connection_breaks_the_last_state_stays_and_the_app_comes_back_by_itself() async throws {
        let fake = try FakeEngine(greeting: running)
        let engine = client(port: fake.port)
        await eventually("online") { engine.link == .online }
        XCTAssertTrue(engine.problems.isEmpty)
        fake.stop()
        await eventually("offline") { engine.link != .online }
        XCTAssertEqual(engine.state?.service.name, "Sunday", "the last state stays")
        XCTAssertEqual(engine.problems.count, 1, "\(engine.problems)")
        let again = try FakeEngine(port: fake.port, greeting: try changed(["live": ["item": "welcome", "index": 1, "aside": NSNull()] as [String: Any]]))
        defer { again.stop() }
        await eventually("online again") { engine.link == .online && engine.state?.live?.item == "welcome" }
        XCTAssertTrue(engine.problems.isEmpty, "solved: \(engine.problems)")
    }

    /// The daemon says nothing until something changes, for an hour if need be.
    func test_eng_05_a_quiet_engine_is_not_a_lost_one() async throws {
        let fake = try FakeEngine(greeting: running)
        defer { fake.stop() }
        var started = 0
        let engine = client(port: fake.port, timeout: 1) { started += 1 }
        await eventually("online") { engine.link == .online }
        for _ in 0..<60 {
            try await Task.sleep(nanoseconds: 50_000_000)
            XCTAssertEqual(engine.link, .online)
        }
        XCTAssertEqual(started, 0)
    }

    /// URLSession's own limit is 1 MiB; the daemon has none for what it sends.
    func test_eng_05_a_very_large_service_arrives() async throws {
        let text = String(repeating: "a very long sermon ", count: 120_000)
        let fake = try FakeEngine(greeting: try changed(["service": ["id": "s", "name": "Large", "look": "", "items": [
            ["id": "a", "kind": "slides", "title": "A", "slides": [["label": NSNull(), "text": text]]] as [String: Any]]] as [String: Any]]))
        defer { fake.stop() }
        let engine = client(port: fake.port)
        await eventually("the large state") { engine.state?.service.name == "Large" }
    }

    func test_eng_05_the_daemon_is_started_only_when_nobody_listens() async throws {
        let free = try FakeEngine(greeting: nil), port = free.port
        free.stop()
        var fake: FakeEngine?
        defer { fake?.stop() }
        let engine = client(port: port) { if fake == nil { fake = try? FakeEngine(port: port, greeting: running) } }
        await eventually("started and connected") { engine.link == .online }

        let busy = try FakeEngine(greeting: running)
        defer { busy.stop() }
        var started = false
        let other = client(port: busy.port) { started = true }
        await eventually("connected") { other.link == .online }
        XCTAssertFalse(started)
    }

    func test_eng_12_the_engines_messages_are_shown_until_they_are_solved() async throws {
        let line = "The screen stage has no layout: “notes” does not exist any more.", refused = "No song is live."
        let fake = try FakeEngine(greeting: try changed(["messages": [["text": line], ["text": refused, "code": 12]]]))
        defer { fake.stop() }
        let engine = client(port: fake.port)
        await eventually("both lines, in the engine's words") { engine.problems == [line, refused] }
        fake.say(try changed(["messages": [["text": line]]]))
        await eventually("one is solved") { engine.problems == [line] }
        fake.say(running)
        await eventually("all is solved") { engine.problems.isEmpty }
    }

    /// INTERFACE.md: a higher `v` means that this app would misread it.
    func test_eng_12_an_engine_of_another_version_is_named_and_its_state_is_not_drawn() async throws {
        let fake = try FakeEngine(greeting: try changed(["v": 2]))
        defer { fake.stop() }
        let engine = client(port: fake.port)
        await eventually("named") { engine.link == .otherVersion(2) }
        XCTAssertNil(engine.state)
        XCTAssertEqual(engine.problems.count, 1)
        XCTAssertTrue(engine.problems[0].contains("2"), engine.problems[0])
    }

    /// A state without a version, or of an older one, would be misread just the same.
    func test_eng_12_only_version_1_is_drawn() throws {
        for v in [0, -1, NSNull()] as [Any] {
            let engine = EngineClient(port: 0)
            engine.receive(try changed(["v": v]))
            XCTAssertNil(engine.state, "\(v)")
            XCTAssertEqual(engine.problems.count, 1, "\(v)")
        }
    }

    /// Another program on our port that speaks WebSocket but never sends a state, such as a CMDMX.
    func test_eng_12_another_program_on_the_port_is_named() async throws {
        let fake = try FakeEngine(greeting: #"{"v":1,"type":"snapshot"}"#)
        defer { fake.stop() }
        var started = false
        let engine = client(port: fake.port, timeout: 0.3) { started = true }
        await eventually("named") { engine.link == .stranger }
        XCTAssertTrue(engine.problems.first?.contains(String(fake.port)) == true, "\(engine.problems)")
        XCTAssertFalse(started, "the port is taken")
    }

    func test_eng_12_what_is_not_a_state_changes_nothing() throws {
        let engine = EngineClient(port: 0)
        engine.receive(running)
        for text in [#"{"v":1,"type":"error","message":"That is no command."}"#, #"{"v":1,"type":"levels"}"#, "not json", "[]", "{}"] {
            engine.receive(text)
            XCTAssertEqual(engine.link, .online, text)
            XCTAssertEqual(engine.state?.service.name, "Sunday", text)
        }
        // A state of this version that cannot be read is a fault worth a line; the last good one stays.
        engine.receive(#"{"v":1,"type":"state","service":3}"#)
        XCTAssertEqual(engine.state?.service.name, "Sunday")
        XCTAssertEqual(engine.problems.count, 1)
        engine.receive(running)
        XCTAssertTrue(engine.problems.isEmpty)
    }
}

/// Starting the daemon, with small shell scripts in its place.
@MainActor final class LauncherTests: XCTestCase {
    private var folder = URL(fileURLWithPath: "/")

    override func setUp() async throws {
        folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    }
    override func tearDown() async throws { try FileManager.default.removeItem(at: folder) }

    private func launcher(_ script: String, arguments: [String] = []) throws -> DaemonLauncher {
        let program = folder.appendingPathComponent("daemon")
        try "#!/bin/sh\n\(script)\n".write(to: program, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: program.path)
        return DaemonLauncher(program: program, arguments: arguments, log: folder.appendingPathComponent("logs/daemon.log"))
    }
    private func text(_ name: String) -> String { (try? String(contentsOf: folder.appendingPathComponent(name), encoding: .utf8)) ?? "" }

    func test_eng_05_the_daemon_is_started_once_with_its_arguments_and_its_words_are_kept() async throws {
        let launcher = try launcher("echo \"$@\" >> '\(folder.path)/arguments'; echo said; exec sleep 30", arguments: ["--port", "7999"])
        launcher.start()
        launcher.start()
        await eventually("it runs") { self.text("logs/daemon.log").contains("said") }
        launcher.start()
        XCTAssertEqual(text("arguments"), "--port 7999\n")
        XCTAssertNil(launcher.note)
        let pid = try XCTUnwrap(launcher.pid)
        kill(pid, SIGTERM)
    }

    /// A try or a test gives the daemon a folder of its own, or it goes on where the last service was.
    func test_eng_08_the_file_and_the_data_folder_go_to_the_daemon() {
        XCTAssertEqual(DaemonLauncher.arguments(port: 7461, from: ["CMVERSE", "--data", "/tmp/a folder", "-dayTheme", "YES", "--file", "/tmp/s.json"]),
                       ["--port", "7461", "--file", "/tmp/s.json", "--data", "/tmp/a folder"])
        XCTAssertEqual(DaemonLauncher.arguments(port: 7330, from: ["CMVERSE", "--data"]), ["--port", "7330"])
    }

    /// The daemon starts the output and starts it again when it stops (ENG-07): a try tells it which program, with which words.
    func test_eng_07_the_output_and_its_words_go_to_the_daemon() {
        XCTAssertEqual(DaemonLauncher.arguments(port: 7461, from: ["CMVERSE", "--output", "/tmp/a folder/cmverse-output", "--output-arg", "--window",
                                                                   "-dayTheme", "YES", "--output-arg", "--screen", "--output-arg", "room"]),
                       ["--port", "7461", "--output", "/tmp/a folder/cmverse-output",
                        "--output-arg", "--window", "--output-arg", "--screen", "--output-arg", "room"])
    }

    func test_eng_12_a_daemon_that_stops_is_named_and_started_again_but_not_in_a_loop() async throws {
        let launcher = try launcher("echo x >> '\(folder.path)/starts'; exit 3")
        // Time comes in as a parameter: however slow the machine, only this clock says when the wait is over.
        var now = Date(timeIntervalSinceReferenceDate: 0)
        launcher.now = { now }
        launcher.start()
        await eventually("named") { launcher.note?.contains("3") == true }
        for _ in 0..<20 { launcher.start() }
        now += 1.9
        launcher.start()
        XCTAssertEqual(text("starts"), "x\n", "it waits before the second start")
        now += 0.1
        launcher.start()
        await eventually("started again after 2 s") { self.text("starts") == "x\nx\n" && launcher.pid == nil }
        XCTAssertEqual([1, 2, 3, 4, 5, 9].map(DaemonLauncher.wait), [2, 4, 8, 16, 30, 30])
        launcher.connected()
        XCTAssertNil(launcher.note, "an engine answers: solved")
    }

    /// `swift run` has no daemon beside it.
    func test_eng_12_an_app_without_a_daemon_says_so() {
        let launcher = DaemonLauncher(program: folder.appendingPathComponent("none"), arguments: [], log: folder.appendingPathComponent("log"))
        launcher.start()
        XCTAssertNotNil(launcher.note)
        XCTAssertNil(launcher.pid)
    }
}
