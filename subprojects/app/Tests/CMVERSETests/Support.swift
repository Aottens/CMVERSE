import AppKit
import Network
import SwiftUI
import XCTest
@testable import CMVERSE

/// The service of the engine's own tests, with `live` on the first slide of the song.
let running = """
{"v":1,"type":"state",
 "service":{"id":"sunday","name":"Sunday","look":"service","items":[
  {"id":"h1","kind":"heading","title":"Before the service","slides":[]},
  {"id":"welcome","kind":"slides","title":"Welcome","slides":[{"label":null,"text":"Good morning"},{"label":null,"text":"Coffee after the service"}]},
  {"id":"song1","kind":"song","title":"Morning Over Water","key":"G","aside":[{"label":"B","text":"Hold on, hold on"}],"slides":[
   {"label":"V1","text":"The morning comes over the water\\nand every window is gold"},
   {"label":"C","text":"Sing, for the night is behind us"},
   {"label":"V2","text":"The harbour is waking in silence"},
   {"label":"C","text":"Sing, for the night is behind us"}]}]},
 "saved":true,"leading":"room",
 "live":{"item":"song1","index":0,"aside":null},
 "next":{"item":"song1","index":1,"aside":null},
 "why":null,
 "screens":{"stream":{"slide":{"width":1920,"height":1080,"boxes":[{"x":200,"y":820,"w":1520,"h":160,"text":"The morning comes over the water"}]}},
  "room":{"slide":{"width":1920,"height":1080,"boxes":[{"x":160,"y":140,"w":1600,"h":800,"text":"The morning comes over the water\\nand every window is gold"}]}}},
 "messages":[]}
"""

/// `running` with top-level keys replaced.
func changed(_ keys: [String: Any]) throws -> String {
    var state = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(running.utf8)) as? [String: Any])
    keys.forEach { state[$0] = $1 }
    return String(decoding: try JSONSerialization.data(withJSONObject: state), as: UTF8.self)
}

func decoded(_ text: String) throws -> EngineState { try JSONDecoder().decode(EngineState.self, from: Data(text.utf8)) }

/// The root of the repo, from this file's own place.
let repo = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()

// MARK: - Pictures in memory

struct Picture {
    let rep: NSBitmapImageRep
    /// The pixel at (x, y) from the top left, as 0xRRGGBB.
    subscript(x: CGFloat, y: CGFloat) -> UInt32 {
        guard let c = rep.colorAt(x: Int(x), y: Int(y)) else { return 0xFFFF_FFFF }
        let byte = { (v: CGFloat) in UInt32((v * 255).rounded()) }
        return byte(c.redComponent) << 16 | byte(c.greenComponent) << 8 | byte(c.blueComponent)
    }
    /// How many pixels of `rect` have this colour.
    func count(_ hex: UInt32, in rect: CGRect) -> Int {
        var n = 0
        for y in stride(from: rect.minY, to: rect.maxY, by: 1) {
            for x in stride(from: rect.minX, to: rect.maxX, by: 1) where near(self[x, y], hex) { n += 1 }
        }
        return n
    }
    /// How many pixels of `rect` are another colour than in `other`.
    func differing(from other: Picture, in rect: CGRect) -> Int {
        var n = 0
        for y in stride(from: rect.minY, to: rect.maxY, by: 1) {
            for x in stride(from: rect.minX, to: rect.maxX, by: 1) where !near(self[x, y], other[x, y]) { n += 1 }
        }
        return n
    }
}

/// The same colour but for the rounding of a colour space.
func near(_ a: UInt32, _ b: UInt32) -> Bool {
    [16, 8, 0].allSatisfy { abs(Int(a >> $0 & 0xFF) - Int(b >> $0 & 0xFF)) <= 3 }
}

/// The window's content on a window of its own that nobody sees: for its picture, and for clicks.
@MainActor final class Desk {
    let window: NSWindow
    private let view: NSView

    init(_ engine: EngineClient, _ ui: UIState = UIState(), width: CGFloat = 1280, height: CGFloat = 800, mac: NSAppearance.Name = .darkAqua) {
        let frame = CGRect(x: 0, y: 0, width: width, height: height)
        window = NSWindow(contentRect: frame, styleMask: .borderless, backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.appearance = NSAppearance(named: mac)
        window.colorSpace = .sRGB
        view = NSHostingView(rootView: MainScreen().environmentObject(engine).environmentObject(ui))
        view.frame = frame
        window.contentView = view
        view.layoutSubtreeIfNeeded()
        wait()
    }

    func wait(_ seconds: TimeInterval = 0.2) { RunLoop.main.run(until: Date().addingTimeInterval(seconds)) }

    /// Until the window shows it; a slow Mac takes longer than `wait()`. After 10 s the test's own check says what is missing.
    func wait(until shown: () -> Bool) {
        let end = Date().addingTimeInterval(10)
        repeat { wait() } while !shown() && Date() < end
    }
    func close() { window.close() }

    /// A click at (x, y) from the top left. AppKit gives clicks only to a window that is there, so it is put far outside every display.
    func click(_ x: CGFloat, _ y: CGFloat) throws {
        beThere()
        for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
            NSApplication.shared.sendEvent(try XCTUnwrap(NSEvent.mouseEvent(
                with: type, location: CGPoint(x: x, y: view.frame.height - y), modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime,
                windowNumber: window.windowNumber, context: nil, eventNumber: 1, clickCount: 1, pressure: 1)))
            wait(0.02)
        }
        wait(0.1)
    }

    private func beThere() {
        guard !window.isVisible else { return }
        window.alphaValue = 0
        window.setFrameOrigin(CGPoint(x: -9000, y: -9000))
        window.orderBack(nil)
        wait()
    }

    /// Every help tag in `rect` (from the top left): what SwiftUI answers when AppKit asks for the tag under a pointer that rests,
    /// at each 4 points. AppKit's name for that question is not public, so a macOS that asks in another way skips the test.
    func helpTags(in rect: CGRect) throws -> Set<String> {
        beThere()
        let ask = NSSelectorFromString("dynamicToolTipStringAtPoint:trackingRect:")
        guard let tags = view.trackingAreas.compactMap({ $0.owner as? NSObject }).first(where: { $0.responds(to: ask) }) else {
            throw XCTSkip("this macOS asks for a help tag in another way")
        }
        typealias Ask = @convention(c) (NSObject, Selector, CGPoint, UnsafeMutablePointer<CGRect>) -> NSString?
        let answer = unsafeBitCast(tags.method(for: ask), to: Ask.self)
        var found = Set<String>(), area = CGRect.zero
        for y in stride(from: rect.minY, to: rect.maxY, by: 4) {
            for x in stride(from: rect.minX, to: rect.maxX, by: 4) {
                let at = CGPoint(x: x, y: view.isFlipped ? y : view.frame.height - y)
                if let tag = answer(tags, ask, at, &area) { found.insert(tag as String) }
            }
        }
        return found
    }

    /// The middle of slide `n`, from 1. `under` is what there is above the cells besides the title.
    func cell(_ n: Int, under: CGFloat = 0) -> (CGFloat, CGFloat) {
        let zones = Zones(width: view.frame.width), left = zones.rail + zones.service + 2
        let columns = CGFloat(zones.columns), width = (view.frame.width - left - zones.screens - 1 - 6 - 2 * (columns - 1)) / columns
        let column = CGFloat((n - 1) % zones.columns), row = CGFloat((n - 1) / zones.columns)
        let height = 24 + (width - 4) * 9 / 16 + 4
        return (left + 3 + column * (width + 2) + width / 2, zones.status + 1 + 23 + under + 3 + row * (height + 2) + height / 2)
    }

    /// A cell of the slides at 1280 wide: a line with its number, label and key, then a picture of 16:9 inside the edge, then the line under it.
    static let cellSize: CGSize = {
        let zones = Zones(width: 1280), columns = CGFloat(zones.columns)
        let width = (1280 - zones.rail - zones.service - 2 - zones.screens - 1 - 6 - 2 * (columns - 1)) / columns
        return CGSize(width: width, height: 24 + (width - 4) * 9 / 16 + 4)
    }()

    func picture() throws -> Picture {
        let width = view.frame.width, height = view.frame.height
        let rep = try XCTUnwrap(NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: Int(width), pixelsHigh: Int(height), bitsPerSample: 8, samplesPerPixel: 4,
            hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)?
            .retagging(with: .sRGB))
        view.cacheDisplay(in: view.bounds, to: rep)
        return Picture(rep: rep)
    }
}

/// The window's content drawn in memory, one pixel per point; nothing comes on the screen.
@MainActor func picture(of engine: EngineClient, _ ui: UIState = UIState(), day: Bool = false, width: CGFloat = 1280, height: CGFloat = 800,
                        mac: NSAppearance.Name = .darkAqua) throws -> Picture {
    UserDefaults.standard.set(day, forKey: "dayTheme")
    defer { UserDefaults.standard.removeObject(forKey: "dayTheme") }
    let desk = Desk(engine, ui, width: width, height: height, mac: mac)
    defer { desk.close() }
    let seen = try desk.picture()
    // To look at what a test saw: CMVERSE_PICTURES=<folder> swift test
    if let folder = ProcessInfo.processInfo.environment["CMVERSE_PICTURES"] {
        let name = "\(day ? "day" : "dark")-\(Int(width))x\(Int(height)).png"
        try seen.rep.representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: folder).appendingPathComponent(name))
    }
    return seen
}

// MARK: - An engine that is not one

/// Speaks the daemon's contract on a port of this Mac: greets every app with `greeting` and says what it is told to.
final class FakeEngine: @unchecked Sendable {
    private let listener: NWListener
    private let queue = DispatchQueue(label: "fake engine")
    private var apps: [NWConnection] = []
    private let greeting: String?
    private var said: [String] = []
    private(set) var port: UInt16 = 0

    init(port: UInt16 = 0, greeting: String?) throws {
        self.greeting = greeting
        let options = NWProtocolWebSocket.Options()
        options.autoReplyPing = true
        let parameters = NWParameters.tcp
        parameters.allowLocalEndpointReuse = true
        parameters.defaultProtocolStack.applicationProtocols.insert(options, at: 0)
        listener = try NWListener(using: parameters, on: NWEndpoint.Port(rawValue: port) ?? .any)
        let ready = DispatchSemaphore(value: 0)
        listener.stateUpdateHandler = { if case .ready = $0 { ready.signal() } }
        listener.newConnectionHandler = { [weak self] app in
            guard let self else { return }
            apps.append(app)
            app.stateUpdateHandler = { [weak self, weak app] state in
                if case .ready = state, let app, let greeting = self?.greeting { self?.send(greeting, to: app) }
            }
            app.start(queue: queue)
            listen(to: app)
        }
        listener.start(queue: queue)
        XCTAssertEqual(ready.wait(timeout: .now() + 5), .success, "the fake engine listens")
        self.port = listener.port?.rawValue ?? 0
    }

    private func send(_ text: String, to app: NWConnection) {
        let context = NWConnection.ContentContext(identifier: "text", metadata: [NWProtocolWebSocket.Metadata(opcode: .text)])
        app.send(content: Data(text.utf8), contentContext: context, completion: .idempotent)
    }

    private func listen(to app: NWConnection) {
        app.receiveMessage { [weak self, weak app] data, _, _, error in
            guard let self, let app, error == nil else { return }
            if let data, !data.isEmpty { said.append(String(decoding: data, as: UTF8.self)) }
            listen(to: app)
        }
    }

    private static func isAsking(_ text: String) -> Bool { text.contains(#""cmd":"watch_slides""#) || text.contains(#""cmd":"draw_slides""#) }

    /// What the apps sent, in order, but for the pictures they asked: the pages do that by themselves.
    var heard: [String] { queue.sync { said.filter { !Self.isAsking($0) } } }

    /// What they asked for the pictures of slides (UI-08).
    var asked: [String] { queue.sync { said.filter(Self.isAsking) } }

    func say(_ text: String) { queue.sync { apps.forEach { send(text, to: $0) } } }

    /// Every connection breaks and the port is free again.
    func stop() { queue.sync { listener.cancel(); apps.forEach { $0.forceCancel() }; apps = [] } }
}

/// Waits until `condition` holds, 5 s at most.
@MainActor func eventually(_ what: String, _ condition: () -> Bool, file: StaticString = #filePath, line: UInt = #line) async {
    for _ in 0..<250 {
        if condition() { return }
        try? await Task.sleep(nanoseconds: 20_000_000)
    }
    XCTFail("did not happen: \(what)", file: file, line: line)
}
