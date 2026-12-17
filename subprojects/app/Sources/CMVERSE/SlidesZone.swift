import SwiftUI

/// UI-08: the slides of what the middle shows, as cells. The live one has a 2 pt green edge, the next a 1 pt one.
struct SlidesZone: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    let columns: Int

    var body: some View {
        VStack(spacing: 0) {
            if let state = engine.state, let item = state.shown {
                TitleRow(title: item.title.isEmpty ? Words.missingSong : item.title, right: Words.slides(item.slides.count))
                HLine()
                ScrollView {
                    LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 2), count: columns), spacing: 2) {
                        ForEach(Array(item.slides.enumerated()), id: \.offset) { index, slide in
                            Button { engine.send(.slide(item: item.id, index: index)) } label: {
                                Cell(number: index + 1, slide: slide, mark: state.mark(item, index))
                            }
                            .buttonStyle(FlatButton())
                            .off(engine.commandsOff, dimmed: false)
                        }
                    }
                    .padding(3)
                }
            } else {
                TitleRow(title: Words.slidesZone, right: nil)
                HLine()
                Text(Words.nothingToShow).font(Typo.legend()).foregroundStyle(t.fg2).padding(10)
                    .frame(maxWidth: .infinity, alignment: .leading)
                Spacer(minLength: 0)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(t.bg)
        .clipped()
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.slidesZone)
    }

    private struct Cell: View {
        @Environment(\.theme) private var t
        let number: Int
        let slide: EngineState.Slide
        let mark: EngineState.Mark?

        var body: some View {
            VStack(alignment: .leading, spacing: 4) {
                HStack(spacing: 6) {
                    Text(String(number)).font(Typo.mono(Typo.small)).foregroundStyle(t.fg3)
                    if let label = slide.label { Text(label).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.fg) }
                    if let mark { Text(mark == .live ? Words.live : Words.next).font(Typo.mono(Typo.small, .semibold)).foregroundStyle(mark == .live ? t.green : t.fg) }
                    Spacer(minLength: 0)
                }
                .lineLimit(1)
                Text(slide.text).font(Typo.legend(Typo.body, .regular)).foregroundStyle(t.fg2).lineLimit(4)
                    .frame(maxWidth: .infinity, alignment: .topLeading)
                Spacer(minLength: 0)
            }
            .padding(.horizontal, 8).padding(.top, 6).padding(.bottom, 9)
            .frame(height: 96)
            .background(t.surf)
            .overlay(alignment: .bottom) { Rectangle().fill(mark == .live ? t.green : t.line2).frame(height: 3) }
            .overlay(Rectangle().strokeBorder(mark == nil ? t.line : t.green, lineWidth: mark == .live ? 2 : 1))
            .clipped()
            .accessibilityElement(children: .combine)
            .accessibilityLabel(Words.slideLabel(number, slide.label, slide.text))
            .accessibilityValue(mark == .live ? Words.live : mark == .next ? Words.next : "")
        }
    }
}
