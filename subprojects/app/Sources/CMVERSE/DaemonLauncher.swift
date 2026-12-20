import Darwin
import Foundation

/// ENG-05, ENG-12: starts the daemon that lies beside the app. After CMDMX's `DaemonLauncher`, but much simpler:
/// no pid file, no adopting, no watching, no stopping. The client asks for `start()` at every refused connection, and a
/// daemon that runs is simply connected to. Closing or quitting the app never stops the daemon; after `quit()` nothing starts it.
@MainActor final class DaemonLauncher: ObservableObject {
    /// What is wrong with starting it, in words for the operator; nil when all is well.
    @Published private(set) var note: String?
    private(set) var pid: pid_t?

    private let program: URL, arguments: [String], log: URL
    private var child: Process?
    private var failures = 0
    private var quitted = false
    private var startedAt = Date()
    private var notBefore = Date.distantPast
    /// Time comes in as a parameter, so the tests decide when a wait is over.
    var now: () -> Date = { Date() }

    init(program: URL, arguments: [String], log: URL) {
        self.program = program
        self.arguments = arguments
        self.log = log
    }

    /// What the daemon gets: the port, and from the app's own arguments the file, the data folder, the output and its words.
    nonisolated static func arguments(port: UInt16, from own: [String]) -> [String] {
        let once = ["--file", "--data", "--output"].flatMap { flag in value(flag, in: own).map { [flag, $0] } ?? [] }
        let words = own.indices.filter { own[$0] == "--output-arg" }.flatMap { i in own[safe: i + 1].map { ["--output-arg", $0] } ?? [] }
        return ["--port", String(port)] + once + words
    }

    nonisolated static func value(_ flag: String, in arguments: [String]) -> String? {
        arguments.firstIndex(of: flag).flatMap { arguments[safe: $0 + 1] }
    }

    /// Seconds to wait after the nth failure in a row: 2, 4, 8, 16, then 30.
    nonisolated static func wait(_ failures: Int) -> TimeInterval { [2, 4, 8, 16][safe: failures - 1] ?? 30 }

    /// The app is going (UI-18): the engine that goes with it must not be started again.
    func quit() { quitted = true }

    /// Does nothing while the child runs, before the wait is over or after `quit()`.
    func start() {
        guard !quitted, child == nil, now() >= notBefore else { return }
        guard FileManager.default.isExecutableFile(atPath: program.path) else { note = Words.noDaemon; return }
        let process = Process()
        process.executableURL = program
        process.arguments = arguments
        process.standardInput = FileHandle.nullDevice
        let output = openLog()
        process.standardOutput = output
        process.standardError = output
        process.terminationHandler = { [weak self] done in
            let code = done.terminationStatus
            Task { @MainActor in self?.exited(code) }
        }
        do {
            try process.run()
        } catch {
            fail(Words.cannotStart(error.localizedDescription))
            return
        }
        child = process
        pid = process.processIdentifier
        startedAt = now()
    }

    /// An engine answers: what was wrong is solved.
    func connected() { note = nil }

    private func exited(_ code: Int32) {
        child = nil
        pid = nil
        if now().timeIntervalSince(startedAt) >= 60 { failures = 0 }
        fail(Words.stopped(code))
    }

    private func fail(_ words: String) {
        failures += 1
        notBefore = now().addingTimeInterval(Self.wait(failures))
        note = words
    }

    /// Appends to the log; one over 10 MB is moved to `<log>.1` first.
    private func openLog() -> FileHandle? {
        let fm = FileManager.default
        try? fm.createDirectory(at: log.deletingLastPathComponent(), withIntermediateDirectories: true)
        if let size = (try? fm.attributesOfItem(atPath: log.path))?[.size] as? Int, size > 10_000_000 {
            let old = URL(fileURLWithPath: log.path + ".1")
            try? fm.removeItem(at: old)
            try? fm.moveItem(at: log, to: old)
        }
        if !fm.fileExists(atPath: log.path) { fm.createFile(atPath: log.path, contents: nil) }
        guard let handle = try? FileHandle(forWritingTo: log) else { return nil }
        _ = try? handle.seekToEnd()
        return handle
    }
}
