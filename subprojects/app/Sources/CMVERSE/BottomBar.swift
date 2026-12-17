import SwiftUI

/// UI-05: search, the messages of the engine, and the keys for the layers, Logo, Black and Back. Back works (LIV-04); the other keys are off until their build.
struct BottomBar: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    var launcherNote: String?

    var body: some View {
        VStack(spacing: 10) {
            HStack(spacing: 10) {
                Text(Words.findPlaceholder).font(Typo.mono()).foregroundStyle(t.fg2).lineLimit(1)
                    .padding(.horizontal, 10).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
                    .background(t.field)
                    .overlay(Rectangle().strokeBorder(t.line, lineWidth: 1))
                    .off(Words.notBuilt)
                    .accessibilityLabel(Words.find)
                // The launcher's line says why, so it is the one in view.
                MessageZone(lines: engine.problems + (launcherNote.map { [$0] } ?? []))
            }
            .frame(height: 36)
            HStack(spacing: 4) {
                ForEach(Array(Words.keys.enumerated()), id: \.offset) { index, key in
                    // Gaps after the layers and after Black.
                    if index == 5 || index == 7 { Color.clear.frame(width: 10) }
                    if key.name == Words.back {
                        KeyButton(name: key.name, spec: key.spec, off: engine.commandsOff) { engine.send(.back) }
                    } else {
                        KeyButton(name: key.name, spec: key.spec, off: Words.notBuilt)
                    }
                }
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
            Text(state?.now?.place ?? "").font(Typo.mono(Typo.small)).foregroundStyle(t.fg2).lineLimit(1).truncationMode(.middle).frame(height: 14)
            if let state, let now = state.now, !state.isBlack {
                Text(Words.nowLine(now.label, now.first)).font(Typo.legend(Typo.large, .semibold)).foregroundStyle(t.green).lineLimit(1)
                    .padding(.leading, 8).frame(maxWidth: .infinity, minHeight: 28, alignment: .leading)
                    .overlay(alignment: .leading) { Rectangle().fill(t.green).frame(width: 3) }
            } else {
                Text(state?.isBlack == true ? Words.allBlack : Words.nothingOn).font(Typo.legend(Typo.large)).foregroundStyle(t.fg2).lineLimit(1)
                    .padding(.leading, 8).frame(maxWidth: .infinity, minHeight: 28, alignment: .leading)
            }
            // Only the word GO and its border are off: what is under them stays readable.
            Button { engine.send(.go) } label: {
                VStack(alignment: .leading, spacing: 6) {
                    Text(Words.go).font(Typo.legend(Typo.go, .semibold)).tracking(2.9).foregroundStyle(go)
                    Text(under(state)).font(Typo.mono(Typo.small)).foregroundStyle(t.fg2).lineLimit(2)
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
            .accessibilityValue(under(state))
        }
        .padding(8)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(t.bg)
        .clipped()
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.goBlock)
    }

    /// What Go brings, or why it brings nothing.
    private func under(_ state: EngineState?) -> String {
        state?.coming.map { Words.nextLine($0.label, $0.first) } ?? state?.why ?? ""
    }
}
