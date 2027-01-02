import AppKit

/// What is typed of a part (LIV-02): a letter, then perhaps digits. Pure; time comes in as a parameter.
struct PartKeys {
    enum Result: Equatable { case send(String), wait, nothing }

    private(set) var typed = ""
    private var last: TimeInterval = 0
    /// What is typed is a part by itself, and goes after a moment unless a key comes.
    private(set) var waiting = false

    static let letters: Set<Character> = ["V", "C", "B", "P", "T"], digits = Set<Character>("0123456789")

    /// A letter replaces what was typed; a digit is added when the one before was at most 3 s ago.
    mutating func key(_ c: Character, labels: [String], now: TimeInterval) -> Result {
        waiting = false
        if Self.digits.contains(c) {
            guard !typed.isEmpty, now - last <= 3 else { typed = ""; return .nothing }
            typed.append(c)
        } else {
            typed = String(c)
        }
        last = now
        return judge(labels)
    }

    /// A part that waits goes before the next command; anything unfinished is forgotten.
    mutating func take() -> String? {
        defer { typed = ""; waiting = false }
        return waiting ? typed : nil
    }

    private mutating func judge(_ labels: [String]) -> Result {
        guard let letter = typed.first else { return .nothing }
        let digits = String(typed.dropFirst())
        // "C" is C number 1; a bare letter has a longer label only when a label of it is written with a number.
        let mine = labels.filter { $0.first == letter }.map { String($0.dropFirst()) }
        let longer = digits.isEmpty ? mine.contains { !$0.isEmpty } : mine.contains { ($0.isEmpty ? "1" : $0).hasPrefix(digits) && max($0.count, 1) > digits.count }
        if !longer { let part = typed; typed = ""; return .send(part) }
        waiting = labels.contains(typed) || (digits == "1" && mine.contains(""))
        return .wait
    }
}

/// The keys of a service (LIV-01, 02, 04..08): Go, Back, parts, the clears and Black. Which slide they bring is the engine's.
@MainActor final class LiveKeys {
    private let send: (Command) -> Void
    private let ui: UIState
    private var parts = PartKeys()
    private var timer: Task<Void, Never>?

    /// Why nothing can be added now.
    private let off: @MainActor () -> String?

    init(ui: UIState = UIState(), off: @escaping @MainActor () -> String? = { nil }, send: @escaping (Command) -> Void) {
        self.ui = ui; self.off = off; self.send = send
    }

    /// `true`: the key was ours and the Mac gets nothing.
    func handle(_ event: NSEvent, in window: NSWindow?, state: EngineState?) -> Bool {
        guard let window, NSApplication.shared.modalWindow == nil, !window.isSheet, window.attachedSheet == nil else { return false }
        let flags = event.modifierFlags
        if ui.adding != nil { return adding(event, in: window, state: state) }
        // LIV-03, SVC-17: ⌘Return adds and ⇧⌘Return shows, also from a text field; the key itself is the button's.
        let mods = flags.intersection([.command, .option, .control, .shift])
        if mods == .command || mods == [.command, .shift], event.keyCode == 36 || event.keyCode == 76 {
            // A held key counts once.
            if event.isARepeat { return true }
            // A part that waits goes before a song that is shown; adding changes no screen, so it goes by itself.
            if mods.contains(.shift) { settle() }
            return false
        }
        // LIV-06: the clears work while a text is typed too.
        let clear = flags.intersection([.command, .option, .control, .shift]).isEmpty ? Self.clears[event.keyCode] : nil
        if clear == nil, let text = window.firstResponder as? NSText, text.isEditable { return false }
        let character = event.characters?.uppercased().first
        let part = flags.intersection([.command, .option, .control]).isEmpty ? character.flatMap { PartKeys.digits.contains($0) || PartKeys.letters.contains($0) ? $0 : nil } : nil
        // LAY-08: with a box chosen on the Layouts page the arrows are the box's, never Go or Back.
        if ui.page == .layouts, (ui.draft?.chosen != nil || ui.draft?.chosenZone != nil), flags.intersection([.command, .option, .control]).isEmpty, let step = Self.steps[event.keyCode] {
            let size = flags.contains(.shift) ? 10.0 : 1.0
            ui.draft?.nudge(step.0 * size, step.1 * size)
            return true
        }
        let command: Command?
        if let clear {
            command = clear
        } else if flags.intersection([.command, .option, .control]).isEmpty, event.characters == "." {
            // By its character: with Shift on a French keyboard, and the one of the numeric pad.
            command = state?.blackSwitch ?? .black(true)
        } else if flags.intersection([.command, .option, .control, .shift]).isEmpty, let go = Self.navigation[event.keyCode] {
            command = go
        } else if ui.prepare, flags.intersection([.command, .option, .control, .shift]).isEmpty, event.keyCode == 36 || event.keyCode == 76 {
            // Enter makes the chosen slide live (UI-09); nothing chosen is nothing, but still ours.
            command = ui.enter()
        } else if part != nil {
            command = nil
        } else {
            return false
        }
        if event.isARepeat { return true }
        if let command {
            settle()
            send(command)
        } else if let part {
            timer?.cancel()
            switch parts.key(part, labels: state?.liveParts ?? [], now: event.timestamp) {
            case .send(let label): send(.part(label))
            case .wait where parts.waiting:
                timer = Task { [weak self] in
                    try? await Task.sleep(nanoseconds: 500_000_000)
                    guard !Task.isCancelled, let self, let label = parts.take() else { return }
                    send(.part(label))
                }
            case .wait, .nothing: break
            }
        }
        return true
    }

    /// SVC-16: while the list is open no letter, space or arrow is a live command.
    private func adding(_ event: NSEvent, in window: NSWindow, state: EngineState?) -> Bool {
        let field = window.firstResponder as? NSText
        // An input method has its keys.
        if let view = field as? NSTextView, view.isEditable, view.hasMarkedText() { return false }
        let mods = event.modifierFlags.intersection([.command, .option, .control, .shift]), code = event.keyCode
        let enter = code == 36 || code == 76
        if enter, mods.isEmpty || mods == .command {
            if !event.isARepeat, let state { ui.enter(state, off: off()).forEach(send) }
            return true
        }
        if enter, mods == [.command, .shift] { return true }
        ui.takeBack()
        if mods.isEmpty {
            // The speaker's clicker and the clears work as always.
            if let command = code == 121 || code == 116 ? Self.navigation[code] : Self.clears[code] {
                if !event.isARepeat { settle(); send(command) }
                return true
            }
            if code == 53 {
                if !event.isARepeat {
                    ui.escape().forEach(send)
                    if ui.adding == nil { window.makeFirstResponder(nil) }
                }
                return true
            }
            // Tab would take the keys out of the field while the list is open.
            if code == 48 { return true }
            if code == 125 || code == 126 { ui.choose(code == 125 ? 1 : -1).forEach(send); return true }
        }
        if mods == .shift, code == 48 { return true }
        if !mods.isDisjoint(with: [.command, .option, .control]) { return false }
        return field?.isEditable != true
    }

    /// What comes next, by key or by mouse: a part that still waits goes first, never after it.
    func settle() {
        timer?.cancel()
        if let waiting = parts.take() { send(.part(waiting)) }
    }

    private static let steps: [UInt16: (Double, Double)] = [123: (-1, 0), 124: (1, 0), 125: (0, 1), 126: (0, -1)]
    /// F1 and F2; F3 to F5 are the Mac's until their layers exist.
    private static let clears: [UInt16: Command] = [122: .clearAll, 120: .clearSlide]
    private static let navigation: [UInt16: Command] = [49: .go, 124: .go, 121: .go, 123: .back, 116: .back]
}
