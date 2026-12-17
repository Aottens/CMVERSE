import XCTest
@testable import CMVERSE

/// UI-05: the zones, measured in pictures of the window.
@MainActor final class WindowTests: XCTestCase {
    private let sizes: [(CGFloat, CGFloat)] = [(1280, 740), (1280, 800), (1600, 1000), (2560, 1300)]

    private func engine(_ text: String = running) -> EngineClient {
        let engine = EngineClient(port: 0)
        engine.receive(text)
        return engine
    }

    /// Hairlines between the zones are where `Zones` says, in both themes and at every size, and no zone pushes another away.
    func test_ui_05_the_zones_touch_with_one_pixel_lines() throws {
        let many = (0..<60).map { ["id": "s\($0)", "kind": "song", "title": "A song with a rather long name to see what gives way \($0)",
                                   "slides": (0..<40).map { ["label": "V\($0)", "text": "One line\nand another that is a good deal longer than the first"] }] as [String: Any] }
        let full = try changed(["service": ["id": "s", "name": "A service with a long name for an ordinary Sunday in winter", "look": "service", "items": many] as [String: Any],
                                "live": ["item": "s3", "index": 5, "aside": NSNull()] as [String: Any], "next": ["item": "s3", "index": 6, "aside": NSNull()] as [String: Any],
                                "messages": (0..<4).map { ["text": "The screen number \($0) has no layout: “notes” does not exist any more, and this line goes on for a while to see what gives way."] }])
        for text in [running, full] {
            for (width, height) in sizes {
                for day in [false, true] {
                    let seen = try picture(of: engine(text), day: day, width: width, height: height)
                    let zones = Zones(width: width), line: UInt32 = day ? 0xC9CBCE : 0x2A2C2F
                    let at = "\(width) × \(height), day \(day), \(text == full ? "a full service" : "the test service")"
                    let bottom = height - zones.bottom - 1
                    for x in stride(from: CGFloat(1), to: width, by: 97) {
                        XCTAssertTrue(near(seen[x, zones.status], line), "under the status bar at \(x), \(at)")
                        XCTAssertTrue(near(seen[x, bottom], line), "above the bottom bar at \(x), \(at)")
                    }
                    for y in stride(from: zones.status + 2, to: bottom, by: 41) {
                        XCTAssertTrue(near(seen[zones.rail, y], line), "right of the rail at \(y), \(at)")
                        XCTAssertTrue(near(seen[zones.rail + 1 + zones.service, y], line), "right of the service at \(y), \(at)")
                        XCTAssertTrue(near(seen[width - zones.screens - 1, y], line), "left of the screens at \(y), \(at)")
                    }
                    XCTAssertTrue(near(seen[width - zones.screens - 1, height - 20], line), "left of the GO block, \(at)")
                }
            }
        }
    }

    /// The smallest window leaves the slides the most room, three cells in a row (UI-08) and a GO block of 210 × 120 or more (UI-10).
    func test_ui_05_the_slides_have_the_most_room() {
        for (width, _) in sizes {
            let zones = Zones(width: width), middle = width - zones.rail - zones.service - zones.screens - 3
            XCTAssertGreaterThan(middle, zones.screens + zones.service)
            XCTAssertTrue((3...8).contains(zones.columns), "\(zones.columns) in a row at \(width)")
            XCTAssertGreaterThanOrEqual(zones.screens, 210)
        }
        XCTAssertGreaterThanOrEqual(Zones(width: 1280).bottom, 120)
    }

    /// UI-03: green is on. Nothing is green but the engine's dot and the GO block while nothing is on.
    func test_ui_03_green_is_only_for_what_is_on() throws {
        let off = try changed(["live": NSNull(), "next": ["item": "welcome", "index": 0, "aside": NSNull()] as [String: Any], "screens": [:] as [String: Any]])
        for (day, green) in [(false, 0x46A758), (true, 0x1F7A35)] as [(Bool, UInt32)] {
            let zones = Zones(width: 1280)
            let service = CGRect(x: zones.rail + 1, y: zones.status + 1, width: zones.service, height: 500)
            let go = CGRect(x: 1280 - zones.screens, y: 800 - zones.bottom, width: zones.screens, height: zones.bottom)
            let on = try picture(of: engine(), day: day)
            XCTAssertGreaterThan(on.count(green, in: service), 50, "the live item's edge, day \(day)")
            XCTAssertGreaterThan(on.count(green, in: go), 50, "what is on now, day \(day)")
            XCTAssertEqual(try picture(of: engine(off), day: day).count(green, in: service), 0, "day \(day)")
        }
    }

    /// After a start with a live slide the screens are black until a live command: only what Go brings
    /// keeps its thin green edge (UI-03, UI-08).
    func test_eng_08_with_the_screens_black_nothing_is_green_but_what_comes() throws {
        let black = try changed(["black": true, "screens": ["room": ["slide": NSNull()]] as [String: Any]])
        for (day, green) in [(false, 0x46A758), (true, 0x1F7A35)] as [(Bool, UInt32)] {
            let seen = try picture(of: engine(black), day: day), zones = Zones(width: 1280)
            let service = CGRect(x: zones.rail + 1, y: zones.status + 1, width: zones.service, height: 500)
            // Down to the GO button, which is green whenever it works.
            let screensAndNow = CGRect(x: 1280 - zones.screens, y: zones.status + 1, width: zones.screens, height: 800 - zones.bottom + 54 - zones.status)
            XCTAssertEqual(seen.count(green, in: service), 0, "day \(day)")
            XCTAssertEqual(seen.count(green, in: screensAndNow), 0, "day \(day)")
        }
    }

    /// UI-13: what is off is at 30 %, measured, not at SwiftUI's own dimming on top of it. CMDMX's picture measures the same.
    func test_ui_13_off_measures_30_percent_and_what_go_says_stays_readable() throws {
        func mix(_ over: UInt32, _ under: UInt32) -> UInt32 {
            [16, 8, 0].reduce(0) { sum, shift in
                let a = Double(over >> shift & 0xFF), b = Double(under >> shift & 0xFF)
                return sum | UInt32((b + 0.3 * (a - b)).rounded()) << shift
            }
        }
        for (day, bg, surf, surf2, green, fg2) in [(false, 0x121314, 0x1A1C1E, 0x222427, 0x46A758, 0x8A8E93),
                                                   (true, 0xE9EAEB, 0xF7F7F8, 0xFFFFFF, 0x1F7A35, 0x4D5156)] as [(Bool, UInt32, UInt32, UInt32, UInt32, UInt32)] {
            let end = try changed(["next": NSNull(), "why": "This is the last slide of the service."])
            let seen = try picture(of: engine(end), day: day), zones = Zones(width: 1280)
            let go = CGRect(x: 1280 - zones.screens, y: 800 - zones.bottom, width: zones.screens, height: zones.bottom)
            XCTAssertGreaterThan(try picture(of: engine(), day: day).count(green, in: go), 1_500, "GO is on, day \(day)")
            let keys = CGRect(x: 0, y: 800 - 100, width: 1280 - zones.screens - 1, height: 90)
            XCTAssertGreaterThan(seen.count(mix(surf2, bg), in: keys), 20_000, "the fill of the keys, day \(day)")
            XCTAssertGreaterThan(seen.count(mix(green, surf), in: go), 400, "the border of GO, day \(day)")
            let under = CGRect(x: go.minX + 12, y: go.minY + 90, width: go.width - 24, height: 24)
            let darkest = stride(from: under.minY, to: under.maxY, by: 1).flatMap { y in
                stride(from: under.minX, to: under.maxX, by: 1).map { x in abs(Int(seen[x, y] >> 8 & 0xFF) - Int(surf >> 8 & 0xFF)) }
            }.max() ?? 0
            XCTAssertGreaterThan(darkest, abs(Int(fg2 >> 8 & 0xFF) - Int(surf >> 8 & 0xFF)) * 7 / 10, "why Go brings nothing, day \(day)")
        }
    }

    /// No state yet: the zones are there, and empty.
    func test_ui_05_without_an_engine_the_zones_are_there_and_empty() throws {
        let seen = try picture(of: EngineClient(port: 0)), zones = Zones(width: 1280)
        XCTAssertTrue(near(seen[zones.rail + 1 + zones.service, 500], 0x2A2C2F))
        XCTAssertEqual(seen.count(0x46A758, in: CGRect(x: 0, y: 0, width: 1280, height: 800)), 0)
    }
}
