import AppKit
import SwiftUI

/// Closing the window, ⌘Q and the menu are one *Quit* (UI-18): it asks while an output is on (UI-14), tells the
/// engine to stop (ENG-05) and starts none again.
private final class AppDelegate: NSObject, NSApplicationDelegate {
    var engine: EngineClient?
    var launcher: DaemonLauncher?

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        MainActor.assumeIsolated {
            // With no engine to reach there is nothing to stop or to ask about (UI-18).
            guard let engine, engine.link == .online else { return .terminateNow }
            if Quitting.asks(engine), Quitting.question().runModal() != .alertFirstButtonReturn { return .terminateCancel }
            launcher?.quit()
            var replied = false
            let reply = { if !replied { replied = true; NSApp.reply(toApplicationShouldTerminate: true) } }
            engine.quit(then: reply)
            DispatchQueue.main.asyncAfter(deadline: .now() + 1) { reply() }   // the send may never complete
            return .terminateLater
        }
    }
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
            Root(launcher: launcher, delegate: delegate)
                .environmentObject(engine)
                .environmentObject(ui)
                .frame(minWidth: 1280, minHeight: 740)
        }
        .defaultSize(width: 1440, height: 900)
        // A screen large (UI-11); closing it closes only it.
        WindowGroup(Words.onScreen, id: "screen", for: String.self) { $screen in
            ScreenWindow(screen: screen ?? "")
                .environmentObject(engine)
                .environmentObject(ui)
        }
        .defaultSize(width: 960, height: 540)
    }
}

private struct Root: View {
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    @ObservedObject var launcher: DaemonLauncher
    fileprivate let delegate: AppDelegate
    @State private var monitor: Any?
    @State private var onClose: QuitOnClose?

    var body: some View {
        MainScreen(launcherNote: engine.link == .online ? nil : launcher.note)
            .task { await engine.run() }
            .onAppear {
                delegate.engine = engine
                delegate.launcher = launcher
                // The main window's close is *Quit*; the window exists once the first run loop turn is over.
                DispatchQueue.main.async {
                    guard let window = NSApp.windows.first(where: { $0.identifier?.rawValue.hasPrefix("main") == true }) ?? NSApp.windows.first else { return }
                    onClose = QuitOnClose(original: window.delegate) { NSApp.terminate(nil) }
                    window.delegate = onClose
                }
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
