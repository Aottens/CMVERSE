import AppKit
import Combine
import Foundation

/// A live command of the app (INTERFACE.md, "Commands, from the app"). Which slide it brings is the engine's.
enum Command: Equatable {
    /// `quit` stops the output and the engine for good (ENG-05); the app asks first (UI-14).
    case go, back, slide(item: String, index: Int), part(String), quit
    /// The clears, *Restore*, and *Black* on or off (LIV-06, LIV-07, LIV-08).
    case clearSlide, clearAll, restore, black(Bool)
    /// The edit of the live slide is put on (LIV-09).
    case updateLive
    /// A song of the library on without putting it in the service (LIV-03).
    case showSong(String)
    /// Edits of the service (SVC-13, SVC-14): `after` nil is the top.
    case add(id: String, EngineState.New, after: String?)
    case move(item: String, after: String?)
    case remove(item: String)
    /// All the routes of this computer, in place of those before (OUT-13).
    case routes([EngineState.RouteOutput])
    /// *Lock screens* on or off (OUT-09).
    case lock(Bool)
    case look(String)
    /// The test picture of one output on or off (OUT-08), and *Identify* on one display (OUT-02).
    case test(output: String, on: Bool), identify(String)
    case layout(EngineState.Layout), removeLayout(String)
    /// A layout being edited, drawn by the output for the editor's picture with that slide, or the fullest when `item` is nil (LAY-08).
    case drawLayout(EngineState.Layout, item: String?, index: Int)
    /// SNG-04: what is typed in the Songs page's field, as typed.
    case search(String)
    /// SVC-02: songs to add, by the 50.
    case findSongs(String, from: Int)
    /// The song editor (SNG-05): a song asked for, one being typed to be broken into slides, one to save. Whole as it came.
    case openSong(String), breakSong(EngineState.JSON), song(EngineState.JSON)
    /// The slides in sight, and of those the ones to draw (UI-08, SNG-05).
    case watchSlides(SlidePictures.Of, [Int]), drawSlides([String])
    /// SNG-10: a command of an import: its name, the import's id and what goes with it (`SongImport`).
    case importing(String, String, [String: EngineState.JSON])

    var text: String {
        var body: [String: Any] = ["v": 1]
        switch self {
        case .go: body["cmd"] = "go"
        case .back: body["cmd"] = "back"
        case .slide(let item, let index): body["cmd"] = "slide"; body["item"] = item; body["index"] = index
        case .part(let part): body["cmd"] = "part"; body["part"] = part
        case .clearSlide: body["cmd"] = "clear"; body["layer"] = "slide"
        case .clearAll: body["cmd"] = "clear"
        case .restore: body["cmd"] = "restore"
        case .black(let on): body["cmd"] = "black"; body["on"] = on
        case .updateLive: body["cmd"] = "update_live"
        case .showSong(let song): body["cmd"] = "show_song"; body["song"] = song
        case .quit: body["cmd"] = "quit"
        case .add(let id, let new, let after):
            body["cmd"] = "add"; body["after"] = after ?? NSNull()
            switch new {
            case .song(let song): body["item"] = ["id": id, "kind": "song", "song": song]
            case .heading(let title): body["item"] = ["id": id, "kind": "heading", "title": title]
            case .blank: body["item"] = ["id": id, "kind": "blank", "title": ""]
            }
        case .move(let item, let after): body["cmd"] = "move"; body["item"] = item; body["after"] = after ?? NSNull()
        case .remove(let item): body["cmd"] = "remove"; body["item"] = item
        case .routes(let outputs): body["cmd"] = "routes"; body["outputs"] = outputs.map(\.json)
        case .look(let id): body["cmd"] = "look"; body["look"] = id
        case .lock(let on): body["cmd"] = "lock"; body["on"] = on
        case .test(let output, let on): body["cmd"] = "test"; body["output"] = output; body["on"] = on
        case .identify(let display): body["cmd"] = "identify"; body["display"] = display
        case .layout(let layout): body["cmd"] = "layout"; body["layout"] = layout.whole.any
        case .removeLayout(let id): body["cmd"] = "remove_layout"; body["layout"] = id
        case .search(let text): body["cmd"] = "search"; body["text"] = text
        case .findSongs(let text, let from): body["cmd"] = "find_songs"; body["text"] = text; body["from"] = from
        case .openSong(let song): body["cmd"] = "open_song"; body["song"] = song
        case .breakSong(let song): body["cmd"] = "break_song"; body["song"] = song.any
        case .song(let song): body["cmd"] = "song"; body["song"] = song.any
        case .watchSlides(let of, let slides):
            body["cmd"] = "watch_slides"; body["slides"] = slides
            switch of {
            case .item(let item): body["item"] = item
            case .song(let song): body["song"] = song
            }
        case .drawSlides(let ids): body["cmd"] = "draw_slides"; body["ids"] = ids
        case .importing(let command, let id, let rest):
            body["cmd"] = command; body["import"] = id
            body.merge(rest.mapValues(\.any)) { _, new in new }
        case .drawLayout(let layout, let item, let index):
            body["cmd"] = "draw_layout"; body["layout"] = layout.whole.any
            body["slide"] = item.map { ["item": $0, "index": index] as [String: Any] } ?? NSNull()
        }
        return (try? JSONSerialization.data(withJSONObject: body, options: .sortedKeys)).map { String(decoding: $0, as: UTF8.self) } ?? ""
    }
}

/// The connection with the daemon (ENG-05, ENG-12): keeps the last state, draws what it gets, tries again by itself.
/// Origin of the loop: CMDMX's `EngineClient.connectForever`. Sends the live commands (LIV-01, 02, 04): at once or not at all, never kept for later.
@MainActor final class EngineClient: ObservableObject {
    enum Link: Equatable { case connecting, online, lost, stranger, otherVersion(Int) }

    @Published private(set) var state: EngineState?
    @Published private(set) var link: Link = .connecting
    /// The output's last picture of each screen on this connection (UI-11); a picture is no state.
    @Published private(set) var pictures: [String: NSImage] = [:]
    /// The output's last picture of each layout being edited (LAY-08), by layout id.
    @Published private(set) var layoutPictures: [String: NSImage] = [:]
    /// The pictures of slides in sight (UI-08). Not published: the whole window observes this object.
    private(set) lazy var slidePictures = SlidePictures { [weak self] in self?.send($0) }
    /// The slides of the song last broken (SNG-05), which may be another one than the open one.
    @Published private(set) var broken: Broken?
    /// A song the engine sent: an event and no value, so that an old one is never opened again.
    let songOpened = PassthroughSubject<SongDraft, Never>()
    /// SVC-02: the answer for the field that adds; an event too.
    let songsFound = PassthroughSubject<SongsFound, Never>()
    /// What the engine says of an import (SNG-10); an event too.
    let importHeard = PassthroughSubject<SongImport.Message, Never>()
    /// The last state could not be read: a line for the operator, the last good state stays.
    @Published private var unreadable = false

    /// The socket of the connection that lives; commands go only through it.
    private var socket: URLSessionWebSocketTask?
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

    // MARK: Sending

    /// Why no command can be given now.
    var commandsOff: String? { link == .online ? nil : Words.commandsOff }

    /// Why *Restore* brings nothing back (LIV-07).
    var restoreOff: String? { commandsOff ?? (state?.canRestore == true ? nil : Words.nothingToRestore) }

    /// Why *Update live* puts nothing on (LIV-09): no engine, or the live slide is not in the song any more.
    var updateOff: String? { commandsOff ?? (state?.live?.gone == true ? Words.liveSlideGone : nil) }

    /// Why the chosen song is neither added nor shown (SVC-17, LIV-03): no engine, no song of the library, or one the search does not find.
    func chosenOff(_ id: String?) -> String? {
        if let off = commandsOff { return off }
        guard let id, let state, state.songs?.contains(where: { $0.id == id }) == true else { return Words.noSongChosen }
        return state.finds(id) ? nil : Words.notAmongFound
    }

    /// Why *Add to service* does nothing (SVC-17): as `chosenOff`, but with no song chosen the words typed give the first one found.
    func addOff(_ id: String?, typed: String) -> String? {
        if id != nil { return chosenOff(id) }
        if let off = commandsOff { return off }
        guard typed.contains(where: { $0.isLetter || $0.isNumber }) else { return Words.noSongChosen }
        // Results of earlier words say nothing about these.
        return state?.search == typed && state?.firstFound == nil ? Words.noSong(typed) : nil
    }

    /// Why Go brings nothing: no engine, or the engine's own words.
    var goOff: String? {
        commandsOff ?? (state?.next == nil ? state?.why ?? Words.goNothing : nil)
    }

    /// Only to an engine that is there: a command that waits for one comes a minute late, on a wrong slide.
    func send(_ command: Command) {
        guard link == .online, let socket else { return }
        socket.send(.string(command.text)) { _ in }   // a broken connection is seen by the receive loop
    }

    func send(_ commands: [Command]) { for command in commands { send(command) } }

    /// Sends `quit`, then lets the app go once the send is done, whatever came of it (UI-18). Offline: at once.
    func quit(then done: @escaping @MainActor () -> Void) {
        guard link == .online, let socket else { done(); return }
        socket.send(.string(Command.quit.text)) { _ in Task { @MainActor in done() } }
    }

    /// The picture of a screen; none is right while there is no output (INTERFACE.md).
    func picture(of screen: String) -> NSImage? { state?.output == nil ? nil : pictures[screen] }

    /// The picture of a layout being edited; none while there is no output.
    func layoutPicture(of id: String) -> NSImage? { state?.output == nil ? nil : layoutPictures[id] }

    /// Why the song cannot be saved (SNG-01): no engine, nothing changed, or what the engine says it would refuse.
    func saveOff(_ draft: SongDraft) -> String? {
        commandsOff ?? (!draft.changed && !draft.isNew ? Words.nothingToSave : broken?.song == draft.id ? broken?.refused : nil)
    }

    /// Why the layout cannot be saved: no engine, layouts off, or nothing changed.
    func saveOff(_ draft: LayoutDraft) -> String? {
        commandsOff ?? state?.layoutsOff ?? (draft.changed ? nil : Words.nothingToSave)
    }

    /// What the engine names of the draft's open arrangement (SNG-03).
    func orderNotes(_ draft: SongDraft) -> [String] {
        guard let broken, broken.song == draft.id else { return [] }
        return broken.notes.filter { $0.arrangement == draft.arrangement }.map(\.text)
    }

    /// What the engine names of a new song's title (SNG-15); once saved, its last answer about it is old news.
    func titleNotes(_ draft: SongDraft) -> [String] {
        guard draft.isNew, let broken, broken.song == draft.id else { return [] }
        return broken.notes.filter { $0.field == "title" }.map(\.text)
    }

    /// What the engine names of a language of the draft, the open one when none is given (SNG-02).
    func languageNotes(_ draft: SongDraft, of language: String? = nil) -> [String] {
        guard let broken, broken.song == draft.id, let tab = language ?? draft.tab else { return [] }
        return broken.notes.filter { $0.language == tab }.map(\.text)
    }

    // MARK: Receiving

    struct Broken: Decodable, Equatable {
        /// What is wrong with an arrangement (SNG-03) or a language (SNG-02), in the engine's words.
        struct Note: Decodable, Equatable { let text: String; let arrangement: String?; let language: String?; let field: String? }
        let song: String
        let slides: [EngineState.Slide]
        let refused: String?
        /// The song's parts without repeats, in the order of the text.
        let labels: [String]
        /// Every part in the order of the text, repeats included (SNG-03).
        let order: [String]
        let notes: [Note]
        /// The text a new language begins with (SNG-02).
        let headings: String
        /// What the engine knows of the typed song (SNG-02), for the next text.
        let known: EngineState.JSON?

        private enum Key: String, CodingKey { case song, slides, refused, labels, order, notes, headings, known }
        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: Key.self)
            song = try c.decode(String.self, forKey: .song)
            slides = try c.decode([EngineState.Slide].self, forKey: .slides)
            refused = try c.decodeIfPresent(String.self, forKey: .refused)
            // An older engine sends none of these.
            labels = try c.decodeIfPresent([String].self, forKey: .labels) ?? []
            order = try c.decodeIfPresent([String].self, forKey: .order) ?? labels
            notes = try c.decodeIfPresent([Note].self, forKey: .notes) ?? []
            headings = try c.decodeIfPresent(String.self, forKey: .headings) ?? ""
            known = try c.decodeIfPresent(EngineState.JSON.self, forKey: .known)
        }
    }
    private struct SongMessage: Decodable { let song: EngineState.JSON }

    private struct Head: Decodable { let type: String?; let v: Int? }
    private struct PictureMessage: Decodable { let screen, png: String }
    private struct LayoutPictureMessage: Decodable { let layout, png: String }

    /// One message of the daemon. What is no state changes nothing (INTERFACE.md: skip what you do not know).
    func receive(_ text: String) {
        let data = Data(text.utf8)
        guard let head = try? JSONDecoder().decode(Head.self, from: data), head.type != nil else { return }
        if head.type == "picture" {
            // One that cannot be read changes nothing: the last good picture stays.
            if head.v == 1, let m = try? JSONDecoder().decode(PictureMessage.self, from: data),
               let png = Data(base64Encoded: m.png), let image = NSImage(data: png) { pictures[m.screen] = image }
            return
        }
        if head.type == "layout_picture" {
            if head.v == 1, let m = try? JSONDecoder().decode(LayoutPictureMessage.self, from: data),
               let png = Data(base64Encoded: m.png), let image = NSImage(data: png) { layoutPictures[m.layout] = image }
            return
        }
        if head.type == "broken" {
            if head.v == 1, let m = try? JSONDecoder().decode(Broken.self, from: data) { broken = m }
            return
        }
        if head.type == "song" {
            if head.v == 1, let m = try? JSONDecoder().decode(SongMessage.self, from: data), let song = SongDraft(m.song) { songOpened.send(song) }
            return
        }
        if head.type == "songs_found" {
            if head.v == 1, let m = try? JSONDecoder().decode(SongsFound.self, from: data) { songsFound.send(m) }
            return
        }
        if head.type?.hasPrefix("import") == true {
            if let message = SongImport.Message(text) { importHeard.send(message) }
            return
        }
        if head.type == "slide_ids" || head.type == "slide_picture" { slidePictures.receive(text); return }
        guard head.type == "state" else { return }
        guard head.v == 1 else { link = .otherVersion(head.v ?? 0); return }
        do {
            state = try JSONDecoder().decode(EngineState.self, from: data)
            unreadable = false
        } catch {
            unreadable = true
        }
        let connected = link != .online
        link = .online
        if connected { slidePictures.connected() }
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
        broken = nil
        layoutPictures = [:]
        pictures = [:]   // the daemon sends this connection's own
        let socket = session.webSocketTask(with: url)   // no Origin header (ENG-11)
        socket.maximumMessageSize = 16 << 20
        self.socket = socket
        var timedOut = false
        // `timeout` is for getting a connection: the first word of the daemon is its state.
        let watch = Task { [timeout] in
            guard (try? await Task.sleep(nanoseconds: UInt64(timeout * 1_000_000_000))) != nil, !answered else { return }
            timedOut = true
            socket.cancel(with: .goingAway, reason: nil)
        }
        defer { watch.cancel(); if self.socket === socket { self.socket = nil } }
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
