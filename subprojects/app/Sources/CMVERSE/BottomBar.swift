import SwiftUI

/// UI-05: search, the messages of the engine, *Update live* (LIV-09), and the keys for the clears, *Restore*, Logo, Black and Back (LIV-04, 06..08).
/// The keys of layers that do not exist yet, and Logo, are off until their build.
struct BottomBar: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    var launcherNote: String?

    var body: some View {
        VStack(spacing: 10) {
            HStack(spacing: 10) {
                find
                // The launcher's line says why, so it is the one in view.
                MessageZone(lines: engine.problems + (launcherNote.map { [$0] } ?? []))
                // LIV-09: only there while a screen would look different.
                if engine.state?.isChanged == true { updateLive }
            }
            .frame(height: 36)
            HStack(spacing: 4) {
                KeyButton(name: Words.clearAll, spec: Words.clearAllKey, off: engine.commandsOff) { engine.send(.clearAll) }
                KeyButton(name: Words.clearSlide, spec: Words.clearSlideKey, armed: engine.state?.isCleared == true,
                          off: engine.commandsOff) { engine.send(.clearSlide) }
                KeyButton(name: Words.background, spec: Words.backgroundKey, off: Words.notBuilt)
                KeyButton(name: Words.overlay, spec: Words.overlayKey, off: Words.notBuilt)
                KeyButton(name: Words.message, spec: Words.messageKey, off: Words.notBuilt)
                Color.clear.frame(width: 10)
                KeyButton(name: Words.restore, spec: "", off: engine.restoreOff) { engine.send(.restore) }
                KeyButton(name: Words.logo, spec: Words.logoKey, off: Words.notBuilt)
                KeyButton(name: Words.black, spec: Words.blackKey, armed: engine.state?.isBlackOn == true,
                          off: engine.commandsOff) { engine.send(engine.state?.blackSwitch ?? .black(true)) }
                Color.clear.frame(width: 10)
                KeyButton(name: Words.back, spec: Words.backKey, off: engine.commandsOff) { engine.send(.back) }
            }
            .frame(maxHeight: .infinity)
        }
        .padding(10)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(t.bg)
        .clipped()
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.bottomBar)
    }

    /// SVC-02: the field that adds to the service; the list opens on it. ⌘F while a list is open leaves it.
    private var find: some View {
        Button { if ui.adding == nil { engine.send(ui.openAdding(.field)) } } label: {
            HStack(spacing: 8) {
                Text(Words.findPlaceholder).font(Typo.mono()).foregroundStyle(t.fg2).lineLimit(1)
                Spacer(minLength: 0)
                Text(Words.findKey).font(Typo.mono(Typo.small)).foregroundStyle(t.fg3)
            }
            .padding(.horizontal, 10).frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(t.field)
            .overlay(Rectangle().strokeBorder(t.line, lineWidth: 1))
            .contentShape(Rectangle())
        }
        .buttonStyle(FlatButton())
        .keyboardShortcut("f", modifiers: .command)
        .off(engine.commandsOff)
        .accessibilityLabel(Words.find)
        .transformAnchorPreference(key: AddAnchors.self, value: .bounds) { $0[AddAnchors.field] = $1 }
    }

    private var updateLive: some View {
        Button { engine.send(.updateLive) } label: {
            Text(Words.updateLive).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.amber).lineLimit(1)
                .frame(width: 110, height: 36)
                .overlay(Rectangle().strokeBorder(t.amber, lineWidth: 2))
                .contentShape(Rectangle())
        }
        .buttonStyle(FlatButton())
        .off(engine.updateOff)
    }
}

/// ENG-12: the last thing that is wrong, in amber, at most two lines; a click lists all of them.
private struct MessageZone: View {
    @Environment(\.theme) private var t
    let lines: [String]
    @State private var open = false

    var body: some View {
        Group {
            if let last = lines.last {
                Button { open = true } label: {
                    HStack(spacing: 6) {
                        Text(last).font(Typo.legend()).lineLimit(2).multilineTextAlignment(.leading)
                        if lines.count > 1 { Text(Words.more(lines.count - 1)).font(Typo.mono()).fixedSize() }
                    }
                    .foregroundStyle(t.amber)
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading).contentShape(Rectangle())
                }
                .buttonStyle(FlatButton())
                .popover(isPresented: $open) {
                    VStack(alignment: .leading, spacing: 6) {
                        ForEach(Array(lines.enumerated()), id: \.offset) { _, line in
                            Text(line).font(Typo.legend()).foregroundStyle(t.amber).textSelection(.enabled)
                                .fixedSize(horizontal: false, vertical: true)
                        }
                    }
                    .padding(12).frame(width: 420, alignment: .leading).environment(\.theme, t)
                }
                .accessibilityLabel(Words.messages)
                .accessibilityValue(last)
            } else {
                Color.clear
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

/// UI-10: what was on, what is on and what Go brings, and the GO button (LIV-01).
struct GoBlock: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient

    var body: some View {
        let state = engine.state
        let go = engine.goOff == nil ? t.green : t.dim(t.green)
        VStack(alignment: .leading, spacing: 4) {
            HStack(spacing: 0) {
                Text(state?.nowPlace.title ?? "")
                Text(state?.nowPlace.rest ?? "").layoutPriority(1)
            }
            .font(Typo.mono(Typo.small)).foregroundStyle(t.fg2).lineLimit(1).frame(height: 14)
            .accessibilityElement(children: .combine)
            if let state, let now = state.now, !state.isBlack {
                let tint = state.isCleared ? t.red : t.green
                Text(state.isCleared ? Words.clearedLine(now.label, now.first) : Words.nowLine(now.label, now.first))
                    .font(Typo.legend(Typo.large, .semibold)).foregroundStyle(tint).lineLimit(1)
                    .padding(.leading, 8).frame(maxWidth: .infinity, minHeight: 28, alignment: .leading)
                    .overlay(alignment: .leading) { Rectangle().fill(tint).frame(width: 3) }
            } else {
                Text(state?.isBlack == true ? Words.allBlack : Words.nothingOn).font(Typo.legend(Typo.large)).foregroundStyle(t.fg2).lineLimit(1)
                    .padding(.leading, 8).frame(maxWidth: .infinity, minHeight: 28, alignment: .leading)
            }
            // Only the word GO and its border are off: what is under them stays readable.
            Button { engine.send(.go) } label: {
                VStack(alignment: .leading, spacing: 6) {
                    Text(Words.go).font(Typo.legend(Typo.go, .semibold)).tracking(2.9).foregroundStyle(go)
                    Text(state?.goLine ?? "").font(Typo.mono(Typo.small)).foregroundStyle(t.fg2).lineLimit(2)
                }
                .padding(.horizontal, 10).padding(.vertical, 8)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                .background(t.surf)
                .overlay(Rectangle().strokeBorder(go, lineWidth: 2))
                .contentShape(Rectangle())
            }
            .buttonStyle(FlatButton())
            .off(engine.goOff, dimmed: false)
            .accessibilityLabel(Words.go)
            .accessibilityValue(state?.goLine ?? "")
        }
        .padding(8)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(t.bg)
        .clipped()
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.goBlock)
    }
}
