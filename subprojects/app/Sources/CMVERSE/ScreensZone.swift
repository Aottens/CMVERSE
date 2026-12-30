import SwiftUI

/// UI-05, UI-11: what each screen shows now, as the output drew it. The room first and largest.
struct ScreensZone: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient

    var body: some View {
        let screens = engine.state?.orderedScreens ?? []
        VStack(spacing: 0) {
            TitleRow(title: Words.onScreen, right: engine.state?.isBlack == true ? Words.allBlack : "")
            HLine()
            if let first = screens.first {
                ScrollView {
                    VStack(spacing: 10) {
                        Screen(screen: first)
                        ForEach(Array(stride(from: 1, to: screens.count, by: 2)), id: \.self) { left in
                            HStack(alignment: .top, spacing: 10) {
                                ForEach([left, left + 1], id: \.self) { index in
                                    if let screen = screens[safe: index] { Screen(screen: screen) } else { Color.clear.frame(maxWidth: .infinity) }
                                }
                            }
                        }
                    }
                    .padding(10)
                }
            } else {
                Text(Words.noScreens).font(Typo.legend()).foregroundStyle(t.fg2).padding(10)
                    .frame(maxWidth: .infinity, alignment: .leading)
                Spacer(minLength: 0)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(t.bg)
        .clipped()
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.screensZone)
    }

    private struct Screen: View {
        @Environment(\.theme) private var t
        @Environment(\.openWindow) private var openWindow
        let screen: EngineState.Screen

        var body: some View {
            VStack(alignment: .leading, spacing: 4) {
                ScreenCaption(name: screen.name)
                ScreenPicture(name: screen.name)
                    .overlay(Rectangle().strokeBorder(t.line2, lineWidth: 1))
                    .onTapGesture { openWindow(id: "screen", value: screen.name) }
            }
            .accessibilityElement(children: .combine)
            .accessibilityAction(named: Words.openLarge) { openWindow(id: "screen", value: screen.name) }
        }
    }
}

/// The screen's name, then its output's state and what covers it.
private struct ScreenCaption: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    let name: String

    var body: some View {
        HStack(spacing: 6) {
            Text(name).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.fg).lineLimit(1)
            Spacer(minLength: 0)
            let says = engine.state?.outputSays(name)
            Text(says?.word ?? Words.noOutput).font(Typo.legend())
                .foregroundStyle(says?.standing == .on ? t.green : says?.standing == nil ? t.fg2 : t.amber).lineLimit(1)
            if let covers = engine.state?.covers(name) { Text(covers).font(Typo.legend()).foregroundStyle(t.red).lineLimit(1) }
        }
    }
}

/// What the output drew (LAY-10): black at 16:9 with the picture fitted in it; without one, black and a dim word.
private struct ScreenPicture: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    let name: String

    var body: some View {
        Theme.pictureBlack
            .aspectRatio(16.0 / 9.0, contentMode: .fit)
            .overlay {
                if let image = engine.picture(of: name) {
                    Image(nsImage: image).resizable().aspectRatio(contentMode: .fit)
                } else {
                    Text(Words.noPicture).font(Typo.legend(Typo.small)).foregroundStyle(t.fg3)
                }
            }
            .clipped()
    }
}

/// UI-11: one screen large, in a window of its own.
struct ScreenWindow: View {
    @EnvironmentObject private var engine: EngineClient
    let screen: String

    var body: some View {
        VStack(spacing: 0) {
            ScreenPicture(name: screen).frame(maxWidth: .infinity, maxHeight: .infinity)
            ScreenCaption(name: screen).padding(6)
        }
        .background(Theme.pictureBlack)
        .navigationTitle(screen)
    }
}
