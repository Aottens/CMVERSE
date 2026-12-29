import SwiftUI

/// UI-08: the slides of what the middle shows, as cells. The live one has a 2 pt green edge (red when cleared, LIV-06), the next a 1 pt one.
struct SlidesZone: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState
    let columns: Int

    var body: some View {
        VStack(spacing: 0) {
            if let state = engine.state, let item = ui.shown(state) {
                TitleRow(title: item.title.isEmpty ? Words.missingSong : item.title, right: Words.slides(item.slides.count),
                         note: state.isOffList(item) ? Words.notInService : nil,
                         goToLive: ui.isAway(state) ? { ui.goToLive() } : nil)
                HLine()
                if ui.prepare {
                    // UI-09: so nobody overlooks that a click only chooses.
                    Text(Words.prepareLine).font(Typo.legend(Typo.large, .bold)).foregroundStyle(t.blue).lineLimit(1)
                        .padding(.horizontal, 8)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .frame(height: 22)
                        .overlay(alignment: .leading) { Rectangle().fill(t.blue).frame(width: 3) }
                    HLine()
                }
                ScrollViewReader { proxy in
                    ScrollView {
                        LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 2), count: columns), spacing: 2) {
                            ForEach(Array(item.slides.enumerated()), id: \.offset) { index, slide in
                                Button { if let command = ui.click(item.id, index) { engine.send(command) } } label: {
                                    Cell(of: .item(item.id), number: index + 1, slide: slide, mark: state.mark(item, index), past: state.isPast(item, index),
                                         chosen: ui.chosen?.item == item.id && ui.chosen?.index == index)
                                }
                                .buttonStyle(FlatButton())
                                .off(engine.commandsOff, dimmed: false)
                                .id(index)
                            }
                        }
                        .padding(3)
                        // New cells for another item, so that each says which slide is in sight.
                        .id(item.id)
                    }
                    // UI-08: what comes into view; a hand that scrolls is left alone until this changes.
                    .onAppear { proxy.scrollTo(target(state, item), anchor: .center) }
                    .onChange(of: "\(item.id)/\(target(state, item))") { proxy.scrollTo(target(state, item), anchor: .center) }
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

    /// The live slide; in an item that is not live the next one, else the first.
    private func target(_ state: EngineState, _ item: EngineState.Item) -> Int {
        if let live = state.live, live.item == item.id { return live.index }
        if let next = state.next, next.item == item.id { return next.index }
        return 0
    }

    private struct Cell: View {
        @Environment(\.theme) private var t
        @EnvironmentObject private var pictures: SlidePictures
        let of: SlidePictures.Of
        let number: Int
        let slide: EngineState.Slide
        let mark: EngineState.Mark?
        /// UI-08: darker, not gone: the words stay readable.
        let past: Bool
        let chosen: Bool

        private var word: String? {
            switch mark {
            case .live: return Words.live
            case .cleared: return Words.cleared
            case .next: return Words.next
            case nil: return nil
            }
        }
        /// Green is on, red is the live place cleared; `nil` for the others.
        private var onTint: Color? { mark == .live ? t.green : mark == .cleared ? t.red : nil }

        var body: some View {
            VStack(alignment: .leading, spacing: 0) {
                HStack(spacing: 6) {
                    Text(String(number)).font(Typo.mono(Typo.small)).foregroundStyle(t.fg3)
                    if let label = slide.label { Text(label).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(past ? t.fg2 : t.fg) }
                    if let word { Text(word).font(Typo.mono(Typo.small, .semibold)).foregroundStyle(onTint ?? t.fg) }
                    if chosen { Text(Words.chosen).font(Typo.mono(Typo.small, .semibold)).foregroundStyle(t.blue) }
                    Spacer(minLength: 0)
                    if let key = Words.partKey(slide.label) { Text(key).font(Typo.mono(Typo.small)).foregroundStyle(t.fg3) }
                }
                .lineLimit(1)
                .padding(.horizontal, 8)
                .frame(height: 24)
                // The slide's picture inside the edge, its words until that comes.
                Color.clear.aspectRatio(16 / 9, contentMode: .fit)
                    .overlay {
                        if let picture = pictures.picture(of, number - 1, slide.text) {
                            SlidePicture(image: picture).overlay { if past { Theme.pictureVeil } }
                        } else {
                            Text(slide.text).font(Typo.legend(Typo.body, .regular)).foregroundStyle(t.fg2).lineLimit(4)
                                .padding(.horizontal, 6).padding(.top, 4)
                                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                        }
                    }
                    .clipped()
                    .padding(.horizontal, 2)
            }
            .padding(.bottom, 4)
            .background(past ? t.bg : t.surf)
            .overlay(alignment: .bottom) { Rectangle().fill(onTint ?? t.line2).frame(height: 3) }
            .overlay(Rectangle().strokeBorder(onTint ?? (mark == .next ? t.green : t.line), lineWidth: onTint == nil ? 1 : 2))
            .overlay { if chosen { Rectangle().strokeBorder(t.blue, lineWidth: 2) } }
            .clipped()
            .onAppear { pictures.see(of, number - 1, true) }
            .onDisappear { pictures.see(of, number - 1, false) }
            .accessibilityElement(children: .combine)
            .accessibilityLabel(Words.slideLabel(number, slide.label, slide.text))
            .accessibilityValue([word, chosen ? Words.chosen : nil].compactMap { $0 }.joined(separator: ", "))
        }
    }
}
