import AppKit
import SwiftUI
import XCTest
@testable import CMVERSE

/// UI-11: the screens are the pictures the output drew (LAY-10), as the daemon passes them on.
@MainActor final class PictureTests: XCTestCase {
    private var tasks: [Task<Void, Never>] = []

    override func tearDown() async throws { tasks.forEach { $0.cancel() }; tasks = [] }

    /// The test service with an output that is there.
    private func withOutput() throws -> String { try changed(["output": ["on": true, "ready": true]]) }

    /// A picture message of the contract: one colour, as an RGB PNG without a colour profile, as the output makes it.
    private func picture(_ screen: String, red: Bool = true) throws -> String {
        let rep = try XCTUnwrap(NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 96, pixelsHigh: 54, bitsPerSample: 8, samplesPerPixel: 3,
                                                 hasAlpha: false, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0))
        for x in 0..<96 { for y in 0..<54 { rep.setColor(NSColor(deviceRed: red ? 1 : 0, green: 0, blue: red ? 0 : 1, alpha: 1), atX: x, y: y) } }
        let png = try XCTUnwrap(rep.representation(using: .png, properties: [:]))
        return "{\"v\":1,\"type\":\"picture\",\"screen\":\"\(screen)\",\"id\":\"a1\",\"png\":\"\(png.base64EncodedString())\"}"
    }

    private func engine(_ texts: String...) -> EngineClient {
        let engine = EngineClient(port: 0)
        texts.forEach(engine.receive)
        return engine
    }

    /// Red as an untagged picture is drawn: near enough.
    private func isRed(_ c: UInt32) -> Bool { c >> 16 & 0xFF >= 0xD0 && c >> 8 & 0xFF <= 0x40 && c & 0xFF <= 0x40 }

    private func reds(_ seen: Picture, in rect: CGRect) -> Int {
        var n = 0
        for y in stride(from: rect.minY, to: rect.maxY, by: 2) {
            for x in stride(from: rect.minX, to: rect.maxX, by: 2) where isRed(seen[x, y]) { n += 1 }
        }
        return n
    }

    func test_ui_11_a_picture_is_kept_by_its_screen_and_shown_while_an_output_is_there() throws {
        let engine = engine(try withOutput(), try picture("room"))
        XCTAssertNotNil(engine.picture(of: "room"))
        XCTAssertNil(engine.picture(of: "stream"), "no picture of it came")
        // A newer one takes its place; a picture is no state.
        engine.receive(try picture("room", red: false))
        XCTAssertNotNil(engine.picture(of: "room"))
        XCTAssertEqual(engine.state?.live?.index, 0)
        // Without an output no picture is right (INTERFACE.md).
        engine.receive(running)
        XCTAssertNil(engine.picture(of: "room"))
    }

    func test_ui_11_what_is_no_picture_changes_nothing() throws {
        let engine = engine(try withOutput(), try picture("room"))
        for wrong in ["{\"v\":1,\"type\":\"picture\",\"screen\":\"room\",\"png\":\"not base64 at all\"}",
                      "{\"v\":1,\"type\":\"picture\",\"screen\":\"room\",\"png\":\"aGVsbG8=\"}",
                      "{\"v\":1,\"type\":\"picture\",\"png\":\"aGVsbG8=\"}"] {
            engine.receive(wrong)
        }
        XCTAssertNotNil(engine.picture(of: "room"), "the last good picture stays")
        XCTAssertTrue(engine.problems.isEmpty, "\(engine.problems)")
    }

    func test_ui_11_the_screens_zone_shows_the_pictures_the_output_drew() throws {
        let zones = Zones(width: 1280)
        let area = CGRect(x: 1280 - zones.screens, y: zones.status + 1, width: zones.screens, height: 800 - zones.status - zones.bottom - 2)
        let shown = try CMVERSETests.picture(of: engine(try withOutput(), try picture("room"), try picture("stream")))
        XCTAssertGreaterThan(reds(shown, in: area), 4000, "the pictures are in the screens zone")
        XCTAssertEqual(reds(shown, in: CGRect(x: 0, y: 0, width: 1280 - zones.screens - 1, height: 800)), 0, "and nowhere else")
        // The app draws no screen of its own (LAY-10): without an output there is no picture, and no text in its place.
        let none = try CMVERSETests.picture(of: engine(running, try picture("room")))
        XCTAssertEqual(reds(none, in: area), 0)
        let white = { (c: UInt32) in near(c, 0xFFFFFF) }
        var lit = 0
        for y in stride(from: area.minY, to: area.maxY, by: 2) { for x in stride(from: area.minX, to: area.maxX, by: 2) where white(none[x, y]) { lit += 1 } }
        XCTAssertLessThan(lit, 40, "no slide text drawn by the app")
    }

    func test_ui_11_each_screen_says_its_output_and_what_covers_it() throws {
        XCTAssertEqual(try decoded(running).outputSays("room").word, Words.noOutput)
        // An engine older than OUT-09 says only that there is an output.
        XCTAssertEqual(try decoded(try withOutput()).outputSays("room").word, Words.onOutput)
        XCTAssertNil(try decoded(running).covers("room"))
        XCTAssertEqual(try decoded(try changed(["black": true])).covers("room"), Words.black)
    }

    func test_ui_11_a_screen_opens_large_in_a_window_of_its_own() throws {
        let engine = engine(try withOutput(), try picture("room"))
        let frame = CGRect(x: 0, y: 0, width: 960, height: 600)
        let view = NSHostingView(rootView: ScreenWindow(screen: "room").environmentObject(engine))
        view.frame = frame
        let window = NSWindow(contentRect: frame, styleMask: .borderless, backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.colorSpace = .sRGB
        window.contentView = view
        defer { window.close() }
        view.layoutSubtreeIfNeeded()
        RunLoop.main.run(until: Date().addingTimeInterval(0.2))
        let rep = try XCTUnwrap(view.bitmapImageRepForCachingDisplay(in: view.bounds))
        view.cacheDisplay(in: view.bounds, to: rep)
        let seen = Picture(rep: rep)
        XCTAssertGreaterThan(reds(seen, in: CGRect(x: 0, y: 0, width: 960, height: 600)), 960 * 600 / 4 * 7 / 10, "the picture fills most of it")
    }

    func test_ui_11_a_new_connection_brings_its_own_pictures() async throws {
        let fake = try FakeEngine(greeting: try withOutput())
        defer { fake.stop() }
        let engine = EngineClient(port: fake.port, retry: 0.05, timeout: 2)
        tasks.append(Task { await engine.run() })
        await eventually("online") { engine.link == .online }
        fake.say(try picture("room"))
        await eventually("the picture") { engine.picture(of: "room") != nil }
        fake.stop()
        await eventually("offline") { engine.link != .online }
        let again = try FakeEngine(port: fake.port, greeting: try withOutput())
        defer { again.stop() }
        await eventually("online again") { engine.link == .online }
        XCTAssertNil(engine.picture(of: "room"), "a picture of the last connection is not this one's")
    }
}
