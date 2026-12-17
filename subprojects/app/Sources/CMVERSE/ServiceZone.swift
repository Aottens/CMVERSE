import SwiftUI

/// UI-05, UI-07: the service, item by item. Headings are small rows; the live item has a green edge and its progress.
struct ServiceZone: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient

    var body: some View {
        VStack(spacing: 0) {
            TitleRow(title: Words.service, right: engine.state.map { Words.items($0.itemCount) })
            HLine()
            ScrollView {
                LazyVStack(spacing: 0) {
                    if let state = engine.state {
                        ForEach(Array(state.service.items.enumerated()), id: \.offset) { _, item in
                            if item.kind == "heading" {
                                Heading(title: item.title)
                            } else {
                                Row(item: item, progress: state.progress(item), live: state.isLive(item))
                                HLine()
                            }
                        }
                    }
                }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(t.bg)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.service)
    }

    private struct Heading: View {
        @Environment(\.theme) private var t
        let title: String
        var body: some View {
            Text(title).font(Typo.legend(Typo.small, .semibold)).foregroundStyle(t.fg2).textCase(.uppercase).lineLimit(1)
                .padding(.horizontal, 8).frame(maxWidth: .infinity, minHeight: 22, alignment: .leading)
                .background(t.panel)
                .accessibilityAddTraits(.isHeader)
        }
    }

    private struct Row: View {
        @Environment(\.theme) private var t
        let item: EngineState.Item
        let progress: String?
        let live: Bool

        var body: some View {
            let missing = item.title.isEmpty
            HStack(spacing: 8) {
                Text(Words.kindTag(item.kind)).font(Typo.mono(Typo.small)).foregroundStyle(t.fg3).frame(width: 28, alignment: .leading)
                VStack(alignment: .leading, spacing: 2) {
                    Text(missing ? Words.missingSong : item.title).font(Typo.legend(Typo.body, .semibold))
                        .foregroundStyle(missing ? t.amber : t.fg).lineLimit(1)
                    Text(Words.slides(item.slides.count)).font(Typo.mono(Typo.small)).foregroundStyle(t.fg2).lineLimit(1)
                }
                Spacer(minLength: 0)
                if live, let progress {
                    Text(progress).font(Typo.mono(Typo.small)).foregroundStyle(t.green).lineLimit(1).layoutPriority(1)
                }
            }
            .padding(.leading, 8).padding(.trailing, 8)
            .frame(height: 48)
            .background(t.surf)
            .overlay(alignment: .leading) { if live { Rectangle().fill(t.green).frame(width: 3) } }
            .accessibilityElement(children: .combine)
            .accessibilityLabel(Words.itemLabel(missing ? Words.missingSong : item.title, item.kind, item.slides.count))
            .accessibilityValue(live ? (progress ?? Words.live) : "")
        }
    }
}
