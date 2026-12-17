import AppKit
import SwiftUI

/// Closing the window quits the app; the daemon keeps running (ENG-05).
private final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

@main struct CMVERSEApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @StateObject private var engine: EngineClient
    @StateObject private var launcher: DaemonLauncher
    @StateObject private var ui = UIState()

    init() {
        let arguments = CommandLine.arguments
        let port = DaemonLauncher.value("--port", in: arguments).flatMap { UInt16($0) } ?? 7330
        let home = FileManager.default.homeDirectoryForCurrentUser
        let launcher = DaemonLauncher(
            program: Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/cmverse-daemon"),
            arguments: DaemonLauncher.arguments(port: port, from: arguments),
            log: home.appendingPathComponent("Library/Logs/CMVERSE/daemon.log"))
        _launcher = StateObject(wrappedValue: launcher)
        _engine = StateObject(wrappedValue: EngineClient(port: port, nobodyListens: { launcher.start() }))
    }

    var body: some Scene {
        // The content is at least 1280 × 740: with the title bar and the menu bar that fits a 1280 × 800 display.
        Window(Words.appName, id: "main") {
            Root(launcher: launcher)
                .environmentObject(engine)
                .environmentObject(ui)
                .frame(minWidth: 1280, minHeight: 740)
        }
        .defaultSize(width: 1440, height: 900)
    }
}

private struct Root: View {
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    @ObservedObject var launcher: DaemonLauncher
    @State private var monitor: Any?

    var body: some View {
        MainScreen(launcherNote: engine.link == .online ? nil : launcher.note)
            .task { await engine.run() }
            .onAppear {
                let keys = LiveKeys(ui: ui) { [engine] in engine.send($0) }
                monitor = NSEvent.addLocalMonitorForEvents(matching: [.keyDown, .leftMouseDown]) { [engine] event in
                    if event.type == .leftMouseDown { MainActor.assumeIsolated { keys.settle() }; return event }
                    return MainActor.assumeIsolated { keys.handle(event, in: event.window, state: engine.state) } ? nil : event
                }
            }
            .onDisappear { monitor.map(NSEvent.removeMonitor); monitor = nil }
            .onChange(of: engine.link) { _, link in if link == .online { launcher.connected() } }
    }
}
