import AppKit
import SwiftUI

/// SNG-10: the sheet of an import. It takes the middle only (UI-06), so GO, the keys and the screens stay at hand. It shows
/// `UIState.importing` and sends what is asked; the engine reads the files, compares and saves.
struct ImportPage: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState

    var body: some View {
        VStack(spacing: 0) {
            if let it = ui.importing {
                TitleRow(title: Words.importTitle, right: it.stage == .listed ? Words.importFound(it.groups.reduce(0) { $0 + $1.rows.count }) : nil)
                HLine()
                switch it.stage {
                case .choosing: choosing(it)
                case .reading(let done, let of): waiting(Words.reading(done, of), cancel: true)
                case .listed: list(it)
                case .saving: waiting(Words.saving, cancel: false)
                case .imported(let added, let saved, let why): finished(added, saved, why, saved ? [] : it.chosen)
                case .lost: lost
                }
            }
        }
        .font(Typo.legend(Typo.body, .regular))
        .foregroundStyle(t.fg)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(t.bg)
        .clipped()
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.importPage)
    }

    // MARK: What is done

    private func start(_ source: SongImport.Source) {
        if let command = ui.importing?.begin(source) { engine.send(command) }
    }

    private func cancel() {
        if let it = ui.importing { engine.send(it.cancel) }
        ui.importing = nil
    }

    /// Not modal: GO stays at hand while the files are looked for. Only the paths are taken; the engine reads.
    private func choose() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = true
        panel.canChooseDirectories = true
        panel.allowsMultipleSelection = true
        panel.prompt = Words.read
        let id = ui.importing?.id
        panel.begin { response in
            MainActor.assumeIsolated {
                guard response == .OK, ui.importing?.id == id, ui.importing?.stage == .choosing, !panel.urls.isEmpty else { return }
                start(.files(panel.urls.map(\.path)))
            }
        }
    }

    // MARK: Choosing

    private func choosing(_ it: SongImport) -> some View {
        let pasted = it.pasted
        let empty = pasted.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        let off = engine.commandsOff ?? (empty ? Words.nothingPasted : it.pasteTooLong ? Words.pasteTooLong : nil)
        return VStack(spacing: 0) {
            VStack(alignment: .leading, spacing: 10) {
                Text(Words.importLine).foregroundStyle(t.fg2).fixedSize(horizontal: false, vertical: true)
                HStack(spacing: 10) {
                    key(Words.chooseFiles, off: engine.commandsOff) { choose() }
                    if it.tooManyChosen { Text(Words.tooManyChosen).foregroundStyle(t.amber).fixedSize(horizontal: false, vertical: true) }
                }
                Text(Words.orPaste).foregroundStyle(t.fg2).padding(.top, 8)
                TextEditor(text: Binding(get: { ui.importing?.pasted ?? "" }, set: { ui.importing?.pasted = $0 }))
                    .scrollContentBackground(.hidden).autocorrectionDisabled().focusEffectDisabled()
                    .font(Typo.mono()).padding(6).background(t.field)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .accessibilityLabel(Words.pasteField)
                HStack(spacing: 10) {
                    key(Words.read, off: off) { start(.text(ui.importing?.pasted ?? "")) }
                    if it.pasteTooLong { Text(Words.pasteTooLong).foregroundStyle(t.amber) }
                }
            }
            .padding(10)
            bar { key(Words.cancel) { cancel() }; Spacer(minLength: 0) }
        }
    }

    // MARK: Reading and saving

    private func waiting(_ line: String, cancel canCancel: Bool) -> some View {
        VStack(spacing: 0) {
            VStack(spacing: 10) {
                Text(line).font(Typo.legend(Typo.large)).monospacedDigit()
                if ui.quitWaits { Text(Words.savingBeforeQuit).foregroundStyle(t.amber) }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            if canCancel { bar { key(Words.cancel) { cancel() }; Spacer(minLength: 0) } }
        }
    }

    private func finished(_ added: Int, _ saved: Bool, _ why: String?, _ titles: [String]) -> some View {
        VStack(spacing: 0) {
            VStack(spacing: 10) {
                Text(saved ? Words.imported(added) : Words.notOnDisk(added)).font(Typo.legend(Typo.large))
                    .foregroundStyle(saved ? t.fg : t.amber).multilineTextAlignment(.center)
                if !saved {
                    if let why { Text(why).foregroundStyle(t.amber).multilineTextAlignment(.center) }
                    named(titles)
                    Text(Words.keepsTrying).foregroundStyle(t.fg2)
                    if ui.quitWaits { Text(Words.savingBeforeQuit).foregroundStyle(t.amber) }
                }
            }
            .padding(20)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            // Also when they are not saved: the songs are in the library, the engine tries on and says so in its own line.
            bar { Spacer(minLength: 0); key(Words.done) { ui.importDone() } }
        }
    }

    /// The songs that are not on the disk (SNG-18). No taller than its rows, so that the block stays in the middle.
    private func named(_ titles: [String]) -> some View {
        let height: CGFloat = 20
        return ScrollView {
            LazyVStack(spacing: 0) {
                ForEach(Array(titles.enumerated()), id: \.offset) { _, title in
                    Text(title).lineLimit(1).frame(height: height)
                }
            }
            .frame(maxWidth: .infinity)
        }
        .frame(maxHeight: CGFloat(titles.count) * height)
    }

    private var lost: some View {
        VStack(spacing: 0) {
            VStack(spacing: 10) {
                Text(Words.importLost).font(Typo.legend(Typo.large)).foregroundStyle(t.amber).multilineTextAlignment(.center)
                Text(Words.importLostLine).foregroundStyle(t.fg2).multilineTextAlignment(.center)
            }
            .padding(20)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            bar {
                key(Words.cancel) { cancel() }
                Spacer(minLength: 0)
                key(Words.readAgain, off: engine.commandsOff) { if let source = ui.importing?.source { start(source) } }
            }
        }
    }

    // MARK: The list

    /// One line of the list each, so that a thousand songs and a long text are drawn only where they are seen.
    private enum Item: Identifiable {
        case heading(SongImport.Kind, Int), all, row(SongImport.Row), texts(Int), pair(Int, SongImport.Pair), end(Int), note(String)
        var id: String {
            switch self {
            case .heading(let kind, _): return "h-\(kind.rawValue)"
            case .all: return "all"
            case .row(let row): return "r-\(row.row)"
            case .texts(let row): return "t-\(row)"
            case .pair(let n, _): return "p-\(n)"
            case .end(let row): return "e-\(row)"
            case .note(let text): return "n-\(text)"
            }
        }
    }

    private func items(_ it: SongImport) -> [Item] {
        var items: [Item] = []
        for group in it.groups {
            items.append(.heading(group.kind, group.rows.count))
            if group.kind == .same && !it.sameIsOpen { continue }
            if group.kind == .changed && group.rows.count > 1 { items.append(.all) }
            for row in group.rows {
                items.append(.row(row))
                if it.looking == row.row {
                    items.append(.texts(row.row))
                    items += it.pairs.enumerated().map { .pair($0.offset, $0.element) }
                    items.append(.end(row.row))
                }
            }
        }
        if it.groups.isEmpty { items.append(.note(Words.noSongsFound)) }
        if it.passed > 0 { items.append(.note(Words.passedBy(it.passed))) }
        if it.more > 0 { items.append(.note(Words.notLookedAt(it.more))) }
        if it.deeper > 0 { items.append(.note(Words.tooDeep(it.deeper))) }
        return items
    }

    private func list(_ it: SongImport) -> some View {
        VStack(spacing: 0) {
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 0) {
                    ForEach(items(it)) { item in
                        switch item {
                        case .heading(let kind, let n): heading(it, kind, n)
                        case .all: all(it)
                        case .row(let row): line(it, row)
                        case .texts: columns(it)
                        case .pair(_, let pair): compared(pair)
                        case .end: HLine()
                        case .note(let text):
                            Text(text).foregroundStyle(t.fg2).padding(10)
                        }
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .frame(maxHeight: .infinity)
            bar {
                key(Words.cancel) { cancel() }
                Spacer(minLength: 0)
                key(it.button, off: engine.commandsOff ?? (it.count == 0 ? Words.nothingToImport : nil)) {
                    if let command = ui.importing?.save() { engine.send(command) }
                }
            }
        }
    }

    @ViewBuilder private func heading(_ it: SongImport, _ kind: SongImport.Kind, _ n: Int) -> some View {
        let label = HStack(spacing: 8) {
            if kind == .same { Image(systemName: it.sameIsOpen ? "chevron.down" : "chevron.right").foregroundStyle(t.fg2) }
            Text(Words.group(kind)).font(Typo.legend(Typo.body, .semibold)).textCase(.uppercase)
            Text(String(n)).font(Typo.mono()).foregroundStyle(t.fg2)
            Spacer(minLength: 0)
        }
        .padding(.horizontal, 10).frame(height: 26).background(t.surf).contentShape(Rectangle())
        if kind == .same {
            Button { ui.importing?.sameOpen = !it.sameIsOpen } label: { label }
                .buttonStyle(FlatButton())
                .accessibilityLabel(Words.groupLabel(kind, n))
                .accessibilityHint(it.sameIsOpen ? Words.hideRows : Words.showRows)
        } else {
            label.accessibilityElement(children: .ignore).accessibilityLabel(Words.groupLabel(kind, n)).accessibilityAddTraits(.isHeader)
        }
        HLine()
    }

    private func all(_ it: SongImport) -> some View {
        VStack(spacing: 0) {
            HStack(spacing: 6) {
                Text(Words.forAll).foregroundStyle(t.fg2)
                Spacer(minLength: 0)
                choice(Words.keepYours, Words.allSongs, on: it.allAre(both: false)) { ui.importing?.keepAllBoth(false) }
                choice(Words.keepBoth, Words.allSongs, on: it.allAre(both: true)) { ui.importing?.keepAllBoth(true) }
            }
            .padding(.horizontal, 10).frame(height: 28)
            HLine()
        }
    }

    private func line(_ it: SongImport, _ row: SongImport.Row) -> some View {
        let changed = row.kind == .changed, open = it.looking == row.row
        let about = VStack(alignment: .leading, spacing: 2) {
            HStack(spacing: 6) {
                if changed { Image(systemName: open ? "chevron.down" : "chevron.right").foregroundStyle(t.fg2) }
                Text(row.title).font(Typo.legend(Typo.body, .semibold)).lineLimit(1)
            }
            let source = [row.file.isEmpty ? Words.pastedText : row.file, row.format].compactMap { $0 }.joined(separator: " · ")
            Text(source).font(Typo.mono(Typo.small)).foregroundStyle(t.fg2).lineLimit(1).truncationMode(.middle)
            if !row.differs.isEmpty { Text(Words.differsLine(row.differs)).foregroundStyle(t.fg) }
            // Amber is what asks to be looked at; on a row that is the same nothing does.
            ForEach(Array((row.look + [row.why].compactMap { $0 }).enumerated()), id: \.offset) { _, text in
                Text(text).foregroundStyle(row.kind == .same ? t.fg2 : t.amber).fixedSize(horizontal: false, vertical: true)
            }
            if !row.says.isEmpty {
                Text(row.says.joined(separator: " ")).foregroundStyle(t.fg2).fixedSize(horizontal: false, vertical: true)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .contentShape(Rectangle())
        return VStack(spacing: 0) {
            HStack(alignment: .top, spacing: 8) {
                if changed {
                    Button { if let command = ui.importing?.look(at: row.row) { engine.send(command) } } label: { about }
                        .buttonStyle(FlatButton())
                        .accessibilityHint(open ? Words.hideTexts : Words.showTexts)
                    HStack(spacing: 4) {
                        choice(Words.keepYours, row.title, on: !it.isBoth(row.row)) { ui.importing?.keepBoth(row.row, false) }
                        choice(Words.keepBoth, row.title, on: it.isBoth(row.row)) { ui.importing?.keepBoth(row.row, true) }
                    }
                } else {
                    about.accessibilityElement(children: .combine)
                    if row.kind == .new {
                        HStack(spacing: 4) {
                            choice(Words.importWord, row.title, on: !it.isLeft(row.row)) { ui.importing?.leave(row.row, false) }
                            choice(Words.leaveOut, row.title, on: it.isLeft(row.row)) { ui.importing?.leave(row.row, true) }
                        }
                    }
                }
            }
            .padding(.horizontal, 10).padding(.vertical, 5)
            HLine()
        }
    }

    /// One of two that exclude each other: blue and a thicker edge is the chosen one (UI-03).
    private func choice(_ title: String, _ of: String, on: Bool, _ action: @escaping () -> Void) -> some View {
        BarToggle(title: title, on: on, tint: t.blue, action: action)
            .fixedSize()
            .accessibilityLabel(Words.choiceLabel(title, of))
            .accessibilityAddTraits(on ? .isSelected : [])
    }

    private func columns(_ it: SongImport) -> some View {
        HStack(spacing: 0) {
            side(Words.yours, it.yours == nil ? nil : it.yours?.title)
            VLine()
            side(Words.theirs, it.theirs?.title)
        }
        .frame(height: 24)
        .background(t.surf)
    }

    private func side(_ name: String, _ title: String?) -> some View {
        Text(title.map { "\(name): \($0)" } ?? Words.fetching).font(Typo.legend(Typo.body, .semibold)).lineLimit(1)
            .padding(.horizontal, 10).frame(maxWidth: .infinity, alignment: .leading)
    }

    /// A line of both texts. What differs has a sign and a ground of its own, not only a colour (UI-03).
    private func compared(_ pair: SongImport.Pair) -> some View {
        HStack(alignment: .top, spacing: 0) {
            half(pair.yours, pair, Words.yours)
            VLine()
            half(pair.theirs, pair, Words.theirs)
        }
        .fixedSize(horizontal: false, vertical: true)
    }

    private func half(_ text: String?, _ pair: SongImport.Pair, _ name: String) -> some View {
        let marked = pair.differs && text != nil
        let sign = !marked ? "" : pair.yours != nil && pair.theirs != nil ? Words.otherSign : Words.onlySign
        return HStack(alignment: .top, spacing: 4) {
            Text(sign).font(Typo.mono()).foregroundStyle(t.amber).frame(width: 10, alignment: .leading)
            Text(text ?? "").font(Typo.mono()).foregroundStyle(marked ? t.amber : t.fg).fixedSize(horizontal: false, vertical: true)
        }
        .padding(.horizontal, 6).padding(.vertical, 1)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .background(marked ? t.surf2 : t.bg)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Words.comparedLine(name, text ?? "", differs: marked))
        .accessibilityHidden(text == nil)
    }

    // MARK: Parts

    private func bar<Content: View>(@ViewBuilder _ content: () -> Content) -> some View {
        VStack(spacing: 0) {
            HLine()
            HStack(spacing: 10) { content() }.padding(.horizontal, 10).frame(height: 40)
        }
    }

    private func key(_ title: String, off: String? = nil, _ action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(title).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.fg).lineLimit(1)
                .padding(.horizontal, 12).padding(.vertical, 5)
                .background(RoundedRectangle(cornerRadius: radius).fill(t.surf2))
                .overlay(RoundedRectangle(cornerRadius: radius).strokeBorder(t.line2, lineWidth: 1))
                .contentShape(Rectangle())
        }
        .buttonStyle(FlatButton())
        .off(off)
    }
}
