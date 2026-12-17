import AppKit
import SwiftUI
import XCTest
@testable import CMVERSE

/// UI-01..04 and UI-13: CMDMX's look.
final class LookTests: XCTestCase {
    private func hex(_ color: Color) throws -> UInt32 {
        let c = try XCTUnwrap(NSColor(color).usingColorSpace(.sRGB))
        let byte = { (v: CGFloat) in UInt32((v * 255).rounded()) }
        return byte(c.redComponent) << 16 | byte(c.greenComponent) << 8 | byte(c.blueComponent)
    }

    /// The values are CMDMX's `Theme.swift` of 2026-12-16, written out here so that a change in ours is seen.
    func test_ui_01_both_themes_have_cmdmx_colours() throws {
        let tokens: [(String, KeyPath<Theme, Color>, UInt32, UInt32)] = [
            ("chassis", \.chassis, 0x08090A, 0xC4C7CB), ("panel", \.panel, 0x16181A, 0xDFE1E3), ("bg", \.bg, 0x121314, 0xE9EAEB),
            ("surf", \.surf, 0x1A1C1E, 0xF7F7F8), ("surf2", \.surf2, 0x222427, 0xFFFFFF),
            ("line", \.line, 0x2A2C2F, 0xC9CBCE), ("line2", \.line2, 0x3A3D41, 0xA9ACB0),
            ("fg", \.fg, 0xD8DADC, 0x111213), ("fg2", \.fg2, 0x8A8E93, 0x4D5156), ("fg3", \.fg3, 0x55595E, 0x9A9EA3),
            ("field", \.field, 0x0B0C0D, 0xFFFFFF),
            ("red", \.red, 0xE5484D, 0xD1242F), ("blue", \.blue, 0x3E8EF7, 0x0B63D6), ("green", \.green, 0x46A758, 0x1F7A35),
            ("amber", \.amber, 0xF5A524, 0xB36B00), ("cyan", \.cyan, 0x3FB7D9, 0x0A7EA4), ("violet", \.violet, 0x8E4EC6, 0x8E4EC6),
        ]
        for (name, token, dark, day) in tokens {
            XCTAssertEqual(try hex(Theme.dark[keyPath: token]), dark, "\(name), dark")
            XCTAssertEqual(try hex(Theme.day[keyPath: token]), day, "\(name), day")
        }
    }

    @MainActor func test_ui_01_the_window_does_not_follow_the_macs_appearance() throws {
        let engine = EngineClient(port: 0)
        engine.receive(running)
        for day in [false, true] {
            let dark = try picture(of: engine, day: day, mac: .darkAqua), light = try picture(of: engine, day: day, mac: .aqua)
            for (x, y) in [(40, 600), (160, 600), (500, 600), (1200, 600), (5, 780)] as [(CGFloat, CGFloat)] {
                XCTAssertTrue(near(dark[x, y], light[x, y]), "day \(day) at \(x), \(y)")
                XCTAssertTrue(near(dark[x, y], day ? 0xE9EAEB : 0x121314), "the theme's background at \(x), \(y), day \(day)")
            }
        }
    }

    /// The sizes that exist, read from the sources: 24 is there for the word GO and for nothing else.
    func test_ui_02_three_sizes_and_24_only_for_the_word_go() throws {
        XCTAssertEqual([Typo.small, Typo.body, Typo.large, Typo.go], [10, 12, 16, 24])
        let folder = repo.appendingPathComponent("subprojects/app/Sources/CMVERSE")
        let lines = try FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil).filter { $0.pathExtension == "swift" }
            .flatMap { try String(contentsOf: $0, encoding: .utf8).components(separatedBy: "\n") }
        XCTAssertEqual(lines.filter { $0.contains(": CGFloat = ") && $0.contains("static let") }.count, 4, "a size more or less")
        let go = lines.filter { $0.contains("Typo.go") }
        XCTAssertEqual(go.count, 1)
        XCTAssertTrue(go.allSatisfy { $0.contains("Text(Words.go)") }, "\(go)")
        for line in lines where line.range(of: #"(legend|mono)\([0-9]"#, options: .regularExpression) != nil { XCTFail("a size of its own: \(line)") }
    }

    func test_ui_13_off_is_one_dim_level_cmdmxs() {
        XCTAssertEqual(Theme.dark.disabled, 0.3)
        XCTAssertEqual(Theme.day.disabled, 0.3)
    }

    /// What no picture can show for every window to come: one file makes colours, type and *off*, and nothing has a
    /// shadow, a gradient or an animation. Words are in one file too, so that Dutch can be added (UI-16).
    func test_ui_02_03_04_13_the_rules_hold_in_every_source_file() throws {
        let folder = repo.appendingPathComponent("subprojects/app/Sources/CMVERSE")
        let files = try FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil).filter { $0.pathExtension == "swift" }
        XCTAssertGreaterThan(files.count, 5)
        let everywhere = ["shadow(", "Gradient", ".animation(", "withAnimation", "fatalError", "try!", "as!", ".bouncy", ".spring", ".buttonStyle(.plain)"]
        let themeOnly = ["Color(hex", "Color(red", ".system(size", ".font(.", "Color.red", "Color.green", "Color.blue", "Color.white", "Color.black",
                         "Color.accentColor", ".opacity(", ".disabled("]
        let wordsOnly = ["Text(\"", "Button(\"", ".help(\"", "accessibilityLabel(\""]
        for file in files {
            let name = file.lastPathComponent
            for (n, line) in try String(contentsOf: file, encoding: .utf8).components(separatedBy: "\n").enumerated() {
                let code = line.components(separatedBy: "//").first ?? ""
                let banned = everywhere + (name == "Theme.swift" ? [] : themeOnly) + (name == "Words.swift" ? [] : wordsOnly)
                for word in banned where code.contains(word) { XCTFail("\(name):\(n + 1) has \(word)") }
            }
        }
    }
}
