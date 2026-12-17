import SwiftUI

/// UI-05: what each screen shows now, as text in boxes (the real pictures come with VSA-03d). The room first and largest.
struct ScreensZone: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient

    var body: some View {
        let screens = engine.state?.orderedScreens ?? []
        VStack(spacing: 0) {
            TitleRow(title: Words.onScreen, right: engine.state?.isBlack == true ? Words.allBlack : Words.textOnly)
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
        let screen: EngineState.Screen

        var body: some View {
            let picture = screen.scene?.slide
            VStack(alignment: .leading, spacing: 4) {
                HStack(spacing: 6) {
                    Text(screen.name).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.fg).lineLimit(1)
                    if let picture { Text(Words.size(picture.width, picture.height)).font(Typo.mono(Typo.small)).foregroundStyle(t.fg2).lineLimit(1) }
                    Spacer(minLength: 0)
                }
                if screen.scene == nil {
                    Text(Words.cannotDraw).font(Typo.legend()).foregroundStyle(t.amber)
                        .frame(maxWidth: .infinity, minHeight: 60).overlay(Rectangle().strokeBorder(t.amber, lineWidth: 1))
                } else {
                    Picture(picture: picture)
                }
            }
            .accessibilityElement(children: .combine)
        }
    }

    /// Black, with each box's text at its place: scaled to the width, centred, shrunk to fit.
    private struct Picture: View {
        @Environment(\.theme) private var t
        let picture: EngineState.Picture?

        /// About the largest type that fits the box without breaking a line; the layout's own type comes with the real pictures.
        private static func size(_ box: EngineState.Box) -> Double {
            let lines = box.text.components(separatedBy: "\n")
            return min(box.h / (Double(lines.count) * 1.3), box.w / (Double(max(lines.map(\.count).max() ?? 1, 1)) * 0.55))
        }

        var body: some View {
            let ratio = (picture.map { $0.width / max($0.height, 1) }) ?? 16.0 / 9.0
            Theme.pictureBlack
                .aspectRatio(ratio, contentMode: .fit)
                .overlay {
                    GeometryReader { geometry in
                        let scale = geometry.size.width / max(picture?.width ?? 1, 1)
                        ZStack(alignment: .topLeading) {
                            ForEach(Array((picture?.boxes ?? []).enumerated()), id: \.offset) { _, box in
                                Text(box.text).font(Typo.picture(Self.size(box) * scale)).foregroundStyle(Theme.pictureWhite)
                                    .multilineTextAlignment(.center).minimumScaleFactor(0.5)
                                    .frame(width: box.w * scale, height: box.h * scale)
                                    .offset(x: box.x * scale, y: box.y * scale)
                            }
                        }
                    }
                }
                .clipped()
                .overlay(Rectangle().strokeBorder(t.line2, lineWidth: 1))
        }
    }
}
