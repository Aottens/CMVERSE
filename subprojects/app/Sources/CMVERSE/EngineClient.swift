import Foundation

/// The connection with the daemon (ENG-05, ENG-12): keeps the last state, draws what it gets, tries again by itself.
/// Origin of the loop: CMDMX's `EngineClient.connectForever`. No sending yet (VSA-03b).
@MainActor final class EngineClient: ObservableObject {
    enum Link: Equatable { case connecting, online, lost, stranger, otherVersion(Int) }

    @Published private(set) var state: EngineState?
    @Published private(set) var link: Link = .connecting
    /// The last state could not be read: a line for the operator, the last good state stays.
    @Published private var unreadable = false

    private let port: UInt16, retry: TimeInterval, timeout: TimeInterval
    private let nobodyListens: @MainActor () -> Void
    /// No limit of its own on a quiet connection: the daemon says nothing until something changes, for an hour if need be.
    private let session: URLSession = {
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = 315_360_000
        configuration.timeoutIntervalForResource = 315_360_000
        return URLSession(configuration: configuration)
    }()

    init(port: UInt16, retry: TimeInterval = 1, timeout: TimeInterval = 5, nobodyListens: @escaping @MainActor () -> Void = {}) {
        self.port = port
        self.retry = retry
        self.timeout = timeout
        self.nobodyListens = nobodyListens
    }

    /// The engine's messages while online in its order, then the app's own line about the link or an unreadable state.
    /// Offline the stale messages are left out: only the link's line.
    var problems: [String] {
        switch link {
        case .connecting: return []
        case .online: return (state?.messages.map(\.text) ?? []) + (unreadable ? [Words.unreadable] : [])
        case .lost: return [state == nil ? Words.connecting : Words.engineLost]
        case .stranger: return [Words.stranger(port)]
        case .otherVersion(let v): return [Words.otherVersion(v)]
        }
    }

    /// This connection gave a state, if only one of another version.
    private var answered: Bool {
        switch link {
        case .online, .otherVersion: return true
        case .connecting, .lost, .stranger: return false
        }
    }

    // MARK: Receiving

    private struct Head: Decodable { let type: String?; let v: Int? }

    /// One message of the daemon. What is no state changes nothing (INTERFACE.md: skip what you do not know).
    func receive(_ text: String) {
        let data = Data(text.utf8)
        guard let head = try? JSONDecoder().decode(Head.self, from: data), head.type == "state" else { return }
        guard head.v == 1 else { link = .otherVersion(head.v ?? 0); return }
        do {
            state = try JSONDecoder().decode(EngineState.self, from: data)
            unreadable = false
        } catch {
            unreadable = true
        }
        link = .online
    }

    // MARK: Connecting

    /// Connects, receives for ever, and tries again after `retry`. Ends when the task that runs it is cancelled.
    func run() async {
        while !Task.isCancelled {
            await connection()
            if Task.isCancelled { return }
            try? await Task.sleep(nanoseconds: UInt64(retry * 1_000_000_000))
        }
    }

    private func connection() async {
        guard let url = URL(string: "ws://127.0.0.1:\(port)") else { return }
        let socket = session.webSocketTask(with: url)   // no Origin header (ENG-11)
        socket.maximumMessageSize = 16 << 20
        var timedOut = false
        // `timeout` is for getting a connection: the first word of the daemon is its state.
        let watch = Task { [timeout] in
            guard (try? await Task.sleep(nanoseconds: UInt64(timeout * 1_000_000_000))) != nil, !answered else { return }
            timedOut = true
            socket.cancel(with: .goingAway, reason: nil)
        }
        defer { watch.cancel() }
        await withTaskCancellationHandler {
            socket.resume()
            do {
                while true {
                    switch try await socket.receive() {
                    case .string(let text): receive(text)
                    case .data(let data): receive(String(decoding: data, as: UTF8.self))
                    @unknown default: break
                    }
                }
            } catch {
                guard !Task.isCancelled else { return }
                let code = (error as? URLError)?.code
                if code == .cannotConnectToHost { nobodyListens() }
                // Something has the port but does not speak the contract.
                link = timedOut || code == .badServerResponse || code == .cannotParseResponse ? .stranger : .lost
            }
        } onCancel: {
            socket.cancel(with: .goingAway, reason: nil)
        }
    }
}
