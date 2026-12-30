import AppKit
import Combine

/// UI-14, UI-18: what *Quit* asks and does: for an output that would go dark, and for what is not saved.
enum Quitting {
    @MainActor static func asks(_ engine: EngineClient, _ ui: UIState) -> Bool {
        dark(engine) || ui.unsaved != nil
    }

    @MainActor private static func dark(_ engine: EngineClient) -> Bool {
        engine.link == .online && engine.state?.output != nil
    }

    /// Return is Cancel: it never quits by accident during a service. After CMDMX's quit question.
    @MainActor static func question(_ engine: EngineClient, _ ui: UIState) -> NSAlert {
        let alert = NSAlert()
        alert.messageText = Words.quitQuestion
        guard let unsaved = ui.unsaved else {
            alert.informativeText = Words.screensGoDark
            alert.addButton(withTitle: Words.quit).keyEquivalent = ""
            alert.addButton(withTitle: Words.cancel).keyEquivalent = "\r"
            return alert
        }
        let why: String?
        switch unsaved {
        case .song: why = ui.songDraft.flatMap { engine.saveOff($0) }
        case .layout: why = ui.draft.flatMap { engine.saveOff($0) }
        }
        var lines = [unsaved == .song ? Words.songNotSaved : Words.layoutNotSaved]
        if dark(engine) { lines.append(Words.screensGoDark) }
        if let why { lines.append(Words.cannotSave(why)) }
        alert.informativeText = lines.joined(separator: "\n")
        let save = alert.addButton(withTitle: Words.save)
        save.keyEquivalent = ""
        save.isEnabled = why == nil
        alert.addButton(withTitle: Words.dontSave)
        alert.addButton(withTitle: Words.cancel).keyEquivalent = "\r"
        return alert
    }

    /// Asks, saves when that is chosen, and quits. `reply` is for `.terminateLater` and is called once.
    @MainActor static func begin(_ engine: EngineClient, _ ui: UIState, launcher: DaemonLauncher?, within: TimeInterval = 3,
                                 importWithin: TimeInterval = 60,
                                 ask: @escaping (NSAlert) -> NSApplication.ModalResponse = { $0.runModal() },
                                 reply: @escaping (Bool) -> Void) -> NSApplication.TerminateReply {
        // With no engine to reach there is nothing to stop, and only what is not saved to ask about (UI-18).
        if engine.link != .online, ui.unsaved == nil { return .terminateNow }
        var saves = false
        if asks(engine, ui) {
            let unsaved = ui.unsaved != nil
            let answer = ask(question(engine, ui))
            saves = unsaved && answer == .alertFirstButtonReturn
            // Quit, or with something unsaved: Save or Don't Save. Anything else is Cancel.
            guard answer == (unsaved ? .alertSecondButtonReturn : .alertFirstButtonReturn) || saves else { return .terminateCancel }
        }
        let stop = {
            launcher?.quit()
            var replied = false
            let once = { if !replied { replied = true; reply(true) } }
            engine.quit(then: once)
            DispatchQueue.main.asyncAfter(deadline: .now() + 1) { once() }   // the send may never complete
        }
        // SNG-18: a saving of an import is waited for, without a question of its own.
        if saves || ui.importIsSaving {
            if ui.importIsSaving {
                // The sheet says why the app is still there.
                ui.showUnsavedImport()
                ui.page = .songs; ui.quitWaits = true
            }
            Task { @MainActor in
                var why: String?
                if saves { why = await save(ui, engine, within: within) }
                if why == nil, let kept = await imported(ui, engine, within: importWithin) {
                    // A disk that stays full may not keep the app for ever: it says why, and the operator chooses.
                    ui.quitWaits = false
                    if ask(notImported(kept)) == .alertFirstButtonReturn { stop() } else { reply(false) }
                    return
                }
                ui.quitWaits = false
                guard let why else { stop(); return }
                reply(false)
                let alert = NSAlert()
                alert.messageText = Words.notSavedStays
                alert.informativeText = why
                _ = ask(alert)
            }
            return .terminateLater
        }
        guard engine.link == .online else { launcher?.quit(); return .terminateNow }
        stop()
        return .terminateLater
    }

    /// SNG-18: the songs of an import are not on the disk. Return is Cancel, as in the other question.
    @MainActor static func notImported(_ why: String) -> NSAlert {
        let alert = NSAlert()
        alert.messageText = Words.importNotSaved
        alert.informativeText = why + "\n" + Words.importNotSavedLine
        alert.addButton(withTitle: Words.quit).keyEquivalent = ""
        alert.addButton(withTitle: Words.cancel).keyEquivalent = "\r"
        return alert
    }

    /// Waits until the songs of an import are on the disk; nil then, or when there is none, else why they are not.
    @MainActor static func imported(_ ui: UIState, _ engine: EngineClient, within: TimeInterval) async -> String? {
        guard ui.importIsSaving else { return nil }
        let end = Date().addingTimeInterval(within)
        while true {
            if engine.link != .online { return Words.engineLost }
            for it in [ui.importing, ui.unsavedImport] {
                if case .imported(_, false, let why?)? = it?.stage { return why }
            }
            if !ui.importIsSaving { return nil }
            if Date() >= end { return Words.stillSaving }
            try? await Task.sleep(nanoseconds: 20_000_000)
        }
    }

    /// Sends the open draft's own Save and waits for the engine's word; nil once it is saved, else why it is not.
    @MainActor static func save(_ ui: UIState, _ engine: EngineClient, within: TimeInterval) async -> String? {
        let lines = { engine.state?.messages.map(\.text) ?? [] }
        let before = lines()
        var answered = false
        var heard: AnyCancellable?
        defer { heard?.cancel() }
        let saved: () -> Bool
        switch ui.unsaved {
        case nil: return nil
        case .song:
            let id = ui.songDraft?.id
            heard = engine.songOpened.sink { if $0.id == id { answered = true } }   // before the send
            if let command = ui.songDraft?.save() { engine.send(command) }
            saved = { answered }
        case .layout:
            let id = ui.draft?.layout.id
            let theirs = { engine.state?.layouts.first { $0.id == id } }
            let old = theirs()
            if let command = ui.draft?.save() { engine.send(command) }
            saved = { theirs().map { $0 != old } ?? false }
        }
        let end = Date().addingTimeInterval(within)
        while true {
            if saved() { return nil }
            if engine.link != .online { return engine.problems.isEmpty ? Words.engineLost : engine.problems.joined(separator: " ") }
            let new = lines().filter { !before.contains($0) }
            if !new.isEmpty { return new.joined(separator: " ") }
            if Date() >= end { return ([Words.noAnswer] + engine.problems).joined(separator: "\n") }
            try? await Task.sleep(nanoseconds: 20_000_000)
        }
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
