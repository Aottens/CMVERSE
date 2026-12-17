// swift-tools-version:5.9
// CMVERSE's Mac app: a thin SwiftUI client of cmverse-daemon, after CMDMX's `subprojects/app/Package.swift`.
// No .xcodeproj. The tests need Xcode (XCTest), which the owner's Mac and CI have.
import PackageDescription

let package = Package(
    name: "CMVERSE",
    platforms: [.macOS(.v14)],
    targets: [
        .executableTarget(name: "CMVERSE", path: "Sources/CMVERSE"),
        .testTarget(name: "CMVERSETests", dependencies: ["CMVERSE"], path: "Tests/CMVERSETests"),
    ]
)
