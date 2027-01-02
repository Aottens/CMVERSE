import SwiftUI

/// UI-05: where the zones are. Flush; only the middle grows.
struct Zones {
    let status: CGFloat = 26, rail: CGFloat = 78, bottom: CGFloat = 168
    let service: CGFloat, screens: CGFloat, columns: Int

    init(width: CGFloat) {
        let wide = width >= 1440
        service = wide ? 268 : 234
        screens = wide ? 372 : 320
        // The middle is what is left after the three lines between the zones.
        let middle = width - rail - service - screens - 3
        columns = Int(min(8, max(3, (middle / 210).rounded(.down))))
    }
}

/// The main window (UI-05): status bar, rail, service, slides, screens, bottom bar and GO block.
struct MainScreen: View {
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    @AppStorage("dayTheme") private var day = false
    /// What is wrong with starting the engine, from the launcher.
    var launcherNote: String?

    var body: some View {
        let theme = day ? Theme.day : Theme.dark
        GeometryReader { geometry in
            let zones = Zones(width: geometry.size.width)
            VStack(spacing: 0) {
                StatusBar().frame(height: zones.status).clipped()
                HLine()
                HStack(spacing: 0) {
                    Rail().frame(width: zones.rail)
                    VLine()
                    ServiceZone().frame(width: zones.service)
                    VLine()
                    Group {
                        switch ui.page {
                        case .screens: ScreensPage()
                        case .layouts: LayoutsPage()
                        case .songs: if ui.importing == nil { SongsPage() } else { ImportPage() }
                        case .service: SlidesZone(columns: zones.columns)
                        }
                    }
                    .frame(maxWidth: .infinity)
                    VLine()
                    ScreensZone().frame(width: zones.screens)
                }
                .frame(maxHeight: .infinity)
                HLine()
                HStack(spacing: 0) {
                    BottomBar(launcherNote: launcherNote).frame(maxWidth: .infinity)
                    VLine()
                    GoBlock().frame(width: zones.screens)
                }
                .frame(height: zones.bottom)
            }
        }
        // SVC-02, 13: the list that adds lies over the window, at the place it was opened from.
        .overlayPreferenceValue(AddAnchors.self) { AddOverlay(anchors: $0) }
        .background(theme.bg)
        .environment(\.theme, theme)
        .environmentObject(engine.slidePictures)
        .preferredColorScheme(day ? .light : .dark)
        // SNG-10: heard on every page, and the engine that goes away is noticed there too.
        .onReceive(engine.importHeard) { ui.heard($0) }
        .onChange(of: engine.link) { _, link in if link != .online { ui.importLost() } }
        .onReceive(engine.songsFound) { found in
            if let state = engine.state { engine.send(ui.heard(found, state, off: engine.commandsOff)) }
        }
        .onChange(of: engine.link) { _, link in if link == .online { engine.send(ui.askAgain()) } else { ui.addingLost() } }
        .onChange(of: engine.state) { old, new in if let new { ui.follow(from: old, to: new) } }
    }
}

private struct StatusBar: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    @AppStorage("dayTheme") private var day = false

    private static let clock: DateFormatter = {
        let f = DateFormatter()
        f.dateFormat = "HH:mm:ss"
        return f
    }()

    var body: some View {
        let online = engine.link == .online
        let name = engine.state?.service.name ?? ""
        HStack(spacing: 14) {
            Text(name.isEmpty ? Words.noService : name).font(Typo.legend(Typo.body, .semibold))
                .foregroundStyle(online && !name.isEmpty ? t.fg : t.fg2).lineLimit(1)
            // UI-05: whether the service is on disk.
            if online, !name.isEmpty, let saved = engine.state?.saved, let word = Words.saved(saved) {
                HStack(spacing: 5) {
                    if !saved { Circle().fill(t.amber).frame(width: 6, height: 6) }
                    Text(word).font(Typo.legend(Typo.body, saved ? .regular : .semibold)).foregroundStyle(saved ? t.fg2 : t.amber).lineLimit(1)
                }
            }
            Dot(color: online ? t.green : t.fg3, label: online ? Words.engine : Words.noEngine).fixedSize().layoutPriority(1)
            // LAY-05: the live look is on; a click on another chooses it.
            if let state = engine.state, let looks = state.looks, !looks.isEmpty {
                HStack(spacing: 6) {
                    ForEach(looks, id: \.id) { look in
                        BarToggle(title: look.name, on: state.lookOn(look), tint: t.blue, off: engine.commandsOff) {
                            if let command = state.choosing(look) { engine.send(command) }
                        }
                        .lineLimit(1)
                    }
                }
                .accessibilityElement(children: .contain)
                .accessibilityLabel(Words.looks)
            }
            Spacer(minLength: 0)
            Group {
                BarToggle(title: Words.prepare, on: ui.prepare, tint: t.blue) { ui.prepare.toggle() }
                BarToggle(title: Words.rehearse, off: Words.notBuilt)
                BarToggle(title: Words.signals, off: Words.notBuilt)
                BarToggle(title: Words.lock, on: engine.state?.isLocked == true, off: engine.commandsOff) {
                    if let state = engine.state { engine.send(state.lockSwitch) }
                }
                BarToggle(title: day ? Words.night : Words.day) { day.toggle() }
                LayerClock(text: { Self.clock.string(from: $0) }, font: Typo.nsMono(Typo.body), color: NSColor(t.fg))
            }
            .fixedSize().layoutPriority(1)
        }
        .font(Typo.legend(Typo.body, .regular))
        .foregroundStyle(t.fg2)
        .padding(.horizontal, 10)
        .frame(maxWidth: .infinity)
        .background(t.bg)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.statusBar)
    }
}

private struct Rail: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var ui: UIState

    var body: some View {
        VStack(spacing: 1) {
            ForEach(Array(Words.railItems.enumerated()), id: \.offset) { index, title in
                // Service, Songs, Layouts and Screens are there; the rest come with their windows.
                let page: UIState.Page? = index == 0 ? .service : index == 1 ? .songs : index == 3 ? .layouts : index == 4 ? .screens : nil
                RailItem(title: title, key: Words.railKey(index + 1), shortcut: KeyEquivalent(Character(String(index + 1))),
                         on: page != nil && page == ui.page, off: page == nil ? Words.notBuilt : nil) { if let page { ui.go(.page(page)) } }
            }
            Spacer(minLength: 0)
        }
        .padding(4)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(t.bg)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.rail)
    }
}
