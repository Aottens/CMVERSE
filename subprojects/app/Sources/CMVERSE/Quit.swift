import AppKit

/// UI-14, UI-18: what *Quit* asks. The question is only for an output that would go dark.
enum Quitting {
    @MainActor static func asks(_ engine: EngineClient) -> Bool {
        engine.link == .online && engine.state?.output != nil
    }

    /// Return is Cancel: it never quits by accident during a service. After CMDMX's quit question.
    @MainActor static func question() -> NSAlert {
        let alert = NSAlert()
        alert.messageText = Words.quitQuestion
        alert.informativeText = Words.screensGoDark
        alert.addButton(withTitle: Words.quit).keyEquivalent = ""
        alert.addButton(withTitle: Words.cancel).keyEquivalent = "\r"
        return alert
    }
}

/// Sits in front of SwiftUI's window delegate: closing the window is *Quit*; everything else is forwarded.
final class QuitOnClose: NSObject, NSWindowDelegate {
    private weak var original: NSWindowDelegate?
    private let quit: () -> Void

    init(original: NSWindowDelegate?, quit: @escaping () -> Void) {
        self.original = original
        self.quit = quit
    }

    override func responds(to selector: Selector!) -> Bool {
        super.responds(to: selector) || (original?.responds(to: selector) ?? false)
    }

    override func forwardingTarget(for selector: Selector!) -> Any? {
        original?.responds(to: selector) == true ? original : nil
    }

    func windowShouldClose(_ sender: NSWindow) -> Bool {
        quit()
        return false
    }
}
