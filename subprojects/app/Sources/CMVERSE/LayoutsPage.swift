import SwiftUI

/// LAY-08, UI-06: the layouts of this computer, and the one open: its picture, its boxes and their places.
struct LayoutsPage: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient
    @EnvironmentObject private var ui: UIState

    private var ready: Bool { engine.link == .online && engine.state?.output != nil }

    private func openFirst() {
        if ui.draft == nil, let first = engine.state?.layouts.first { ui.draft = LayoutDraft(first) }
    }
    private func ask() { if let draft = ui.draft { engine.send(draft.drawing) } }

    var body: some View {
        VStack(spacing: 0) {
            TitleRow(title: Words.layoutsTitle, right: nil)
            HLine()
            HStack(spacing: 0) {
                LayoutList().frame(width: 150)
                VLine()
                if let draft = ui.draft {
                    Editor(draft: draft)
                } else {
                    Text(Words.noLayoutOpen).font(Typo.legend()).foregroundStyle(t.fg2).padding(10)
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                }
            }
            .frame(maxHeight: .infinity)
        }
        .font(Typo.legend(Typo.body, .regular))
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(t.bg)
        .clipped()
        .onAppear { openFirst(); ask() }
        .onChange(of: engine.state?.layouts.first?.id) { _, _ in openFirst() }
        .onChange(of: ui.draft?.drawing) { _, new in if let new { engine.send(new) } }
        .onChange(of: ready) { _, now in if now { ask() } }
        .alert(Words.leaveQuestion, isPresented: $ui.askingShown) {
            Button(Words.stay, role: .cancel) { ui.stay() }
            Button(Words.leave, role: .destructive) { ui.leave() }
        } message: { Text(Words.leaveLine) }
        .alert(Words.removeQuestion(ui.draft?.layout.name ?? ""), isPresented: $ui.removingShown) {
            Button(Words.cancel, role: .cancel) { ui.keep() }
            Button(Words.removeLayout, role: .destructive) { if let c = ui.confirmRemove() { engine.send(c) } }
        } message: { Text(Words.removeLine) }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.layoutsPage)
    }

    /// The layouts of the state and a new one not yet in it; a click opens one; New and Remove.
    private struct LayoutList: View {
        @Environment(\.theme) private var t
        @EnvironmentObject private var engine: EngineClient
        @EnvironmentObject private var ui: UIState

        private func row(_ name: String, stage: Bool, open: Bool, _ action: @escaping () -> Void) -> some View {
            Button(action: action) {
                HStack(spacing: 6) {
                    Text(name).font(Typo.legend(Typo.body, open ? .semibold : .regular)).foregroundStyle(open ? t.blue : t.fg).lineLimit(1)
                    Spacer(minLength: 0)
                    if stage { Text(Words.stageTag).font(Typo.legend(Typo.small)).foregroundStyle(t.fg2) }
                }
                .padding(.horizontal, 8).frame(maxWidth: .infinity, minHeight: 24, alignment: .leading)
                .background(open ? t.surf2 : t.bg)
                .contentShape(Rectangle())
            }
            .buttonStyle(FlatButton())
            .accessibilityAddTraits(open ? .isSelected : [])
        }

        var body: some View {
            let state = engine.state
            let layouts = state?.layouts ?? []
            let draft = ui.draft
            let removeOff = draft == nil ? Words.noLayoutOpen : draft?.base == nil ? nil : engine.commandsOff ?? state?.layoutsOff
            VStack(spacing: 0) {
                ScrollView {
                    VStack(spacing: 0) {
                        if let draft, !layouts.contains(where: { $0.id == draft.layout.id }) {
                            row(draft.layout.name, stage: draft.layout.stage, open: true) {}
                        }
                        ForEach(layouts, id: \.id) { l in
                            let open = draft?.layout.id == l.id
                            row(open ? draft?.layout.name ?? l.name : l.name, stage: l.stage, open: open) { if !open { ui.go(.draft(LayoutDraft(l))) } }
                        }
                        if layouts.isEmpty, draft == nil { Text(Words.noLayouts).font(Typo.legend()).foregroundStyle(t.fg2).padding(8) }
                    }
                }
                .frame(maxHeight: .infinity)
                HLine()
                VStack(alignment: .leading, spacing: 4) {
                    Button(Words.newLayout) { if let state { ui.go(.draft(.new(stage: false, in: state))) } }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(state == nil ? Words.noLayoutOpen : nil)
                    Button(Words.newStageLayout) { if let state { ui.go(.draft(.new(stage: true, in: state))) } }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(state == nil ? Words.noLayoutOpen : nil)
                    Button(Words.removeLayout) { if let c = ui.remove() { engine.send(c) } }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(removeOff)
                }
                .padding(8).frame(maxWidth: .infinity, alignment: .leading)
            }
            .accessibilityElement(children: .contain)
            .accessibilityLabel(Words.layoutList)
        }
    }

    /// The toolbar, the canvas and the typed places of the open draft.
    private struct Editor: View {
        @Environment(\.theme) private var t
        @EnvironmentObject private var engine: EngineClient
        @EnvironmentObject private var ui: UIState
        let draft: LayoutDraft
        @State private var name = ""

        private var slideTitle: String {
            guard let s = draft.slide, let item = engine.state?.service.items.first(where: { $0.id == s.item }) else { return Words.fullestSlide }
            return Words.slideChoice(item.title, item.slides.indices.contains(s.index) ? Words.slideName(item.slides[s.index], s.index + 1) : Words.slideNumber(s.index + 1))
        }

        var body: some View {
            let saveOff = engine.commandsOff ?? engine.state?.layoutsOff ?? (draft.changed ? nil : Words.nothingToSave)
            VStack(spacing: 0) {
                HStack(spacing: 10) {
                    Button(Words.undo) { ui.draft?.undo() }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg).keyboardShortcut("z", modifiers: .command).off(draft.canUndo ? nil : Words.nothingToUndo)
                    Button(Words.revert) { ui.draft?.revert() }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(draft.changed ? nil : Words.nothingToRevert)
                    Button(Words.save) { if let c = ui.draft?.save() { engine.send(c) } }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(saveOff)
                    Spacer(minLength: 0)
                    Menu(slideTitle) {
                        Button(Words.fullestSlide) { ui.draft?.slide = nil }
                        ForEach(engine.state?.service.items.filter { !$0.slides.isEmpty } ?? [], id: \.id) { item in
                            Menu(item.title) {
                                ForEach(item.slides.indices, id: \.self) { i in
                                    Button(Words.slideName(item.slides[i], i + 1)) { ui.draft?.slide = EngineState.Place(item: item.id, index: i, aside: nil) }
                                }
                            }
                        }
                    }
                    .menuStyle(.borderlessButton).menuIndicator(.visible).fixedSize().accessibilityLabel(Words.pictureSlide)
                }
                .padding(.horizontal, 10).frame(height: 28)
                HLine()
                HStack(spacing: 10) {
                    Menu(Words.addBox) {
                        ForEach(LayoutDraft.kinds, id: \.self) { kind in Button(Words.boxKind(kind)) { ui.draft?.add(kind) } }
                    }
                    .menuStyle(.borderlessButton).menuIndicator(.visible).fixedSize()
                    Button(Words.addZone) { ui.draft?.addZone() }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg)
                    Button(Words.inFront) { ui.draft?.toFront() }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(draft.chosen == nil ? Words.noBoxChosen : nil)
                    Button(Words.behind) { ui.draft?.toBack() }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(draft.chosen == nil ? Words.noBoxChosen : nil)
                    Button(draft.chosenZone == nil ? Words.removeBox : Words.removeZone) { removeChosen() }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(draft.chosen == nil && draft.chosenZone == nil ? Words.noBoxChosen : nil)
                    Spacer(minLength: 0)
                }
                .padding(.horizontal, 10).frame(height: 28)
                HLine()
                Board(draft: draft).padding(8).frame(maxWidth: .infinity, maxHeight: .infinity)
                HLine()
                fields.padding(.horizontal, 10).frame(height: 32)
                // Its height is kept with no type to show: choosing a box must not move the canvas under the mouse.
                VStack(spacing: 0) {
                    if let i = draft.chosen, let style = draft.type(i) {
                        HLine()
                        typeTabs(i)
                        let w = offered(i).contains(tab) ? tab : .first
                        if w == .first { TypePanel(style: style) }
                        else if let own = draft.type(i, w) { TypePanel(style: own, which: w, chordPart: draft.chordPart(i)) }
                        else if w == .second {
                            Text(draft.layout.boxes[safe: i]?.content == "arrangement" ? Words.placeInText : Words.secondInText)
                                .font(Typo.legend()).foregroundStyle(t.fg2).padding(.horizontal, 10).padding(.vertical, 4)
                                .frame(maxWidth: .infinity, alignment: .leading)
                        }
                        if let font = draft.missingFont(i, w, among: TypePanel.fonts) {
                            Text(Words.fontMissing(font)).font(Typo.legend()).lineLimit(1).foregroundStyle(t.amber).padding(.horizontal, 10).padding(.bottom, 4).frame(maxWidth: .infinity, alignment: .leading)
                        }
                    }
                }
                .frame(height: 175, alignment: .top)
                // The line of a refusal always has its row, so the canvas above never moves (LAY-08, FIX-48).
                Text(draft.note ?? " ").font(Typo.legend()).lineLimit(1).foregroundStyle(t.amber).padding(.horizontal, 10).padding(.bottom, 4).frame(maxWidth: .infinity, alignment: .leading)
                    .accessibilityHidden(draft.note == nil)
            }
            .onChange(of: draft.chosen) { _, _ in tab = .first }
            .onAppear { name = draft.layout.name; zoneText = chosenZoneName }
            .onChange(of: draft.layout.name) { _, new in name = new }
            .onChange(of: chosenZoneName) { _, new in zoneText = new }
        }

        @State private var zoneText = ""
        private var chosenZoneName: String { draft.chosenZone.flatMap { draft.layout.zones[safe: $0]?.name } ?? "" }

        private func removeChosen() {
            if let z = draft.chosenZone { ui.draft?.removeZone(z) } else { ui.draft?.removeChosen() }
        }

        @State private var tab = LayoutDraft.Which.first

        private func offered(_ box: Int) -> [LayoutDraft.Which] {
            let kind = draft.layout.boxes[safe: box]?.content ?? ""
            return [.first] + (LayoutDraft.hasSecond(kind) ? [.second] : []) + (LayoutDraft.hasChords(kind) ? [.chords] : [])
        }

        private func tabName(_ w: LayoutDraft.Which, _ box: Int) -> String {
            switch w {
            case .first: return Words.typeText
            case .second: return draft.layout.boxes[safe: box]?.content == "arrangement" ? Words.typeLivePlace : Words.typeSecond
            case .chords: return Words.typeChords
            }
        }

        /// What is edited (the text, the second, the chords), the languages, and the switch for a type of its own.
        private func typeTabs(_ box: Int) -> some View {
            let w = offered(box).contains(tab) ? tab : .first
            return HStack(spacing: 10) {
                Picker(Words.typeText, selection: Binding(get: { w }, set: { tab = $0 })) {
                    ForEach(offered(box), id: \.self) { Text(tabName($0, box)).tag($0) }
                }
                .pickerStyle(.segmented).labelsHidden().accessibilityLabel(Words.typeText)
                if let value = draft.languages(box) {
                    Picker(Words.languages, selection: Binding(get: { value }, set: { ui.draft?.setLanguages($0) })) {
                        ForEach(["first", "second", "line_by_line", "under_each_other"], id: \.self) { Text(Words.languagesName($0)).tag($0) }
                    }
                    .pickerStyle(.menu).labelsHidden().fixedSize().accessibilityLabel(Words.languages)
                }
                if w != .first {
                    Toggle(w == .second ? Words.ownType : Words.typeChords, isOn: Binding(get: { draft.type(box, w) != nil }, set: { ui.draft?.ownType(w, $0) }))
                        .toggleStyle(.checkbox).font(Typo.legend())
                }
                Spacer(minLength: 0)
            }
            .padding(.horizontal, 10).frame(height: 26)
        }

        private var fields: some View {
            HStack(spacing: 6) {
                if let z = draft.chosenZone, let zone = draft.layout.zones[safe: z] {
                    zoneFields(z, zone)
                } else if let i = draft.chosen, let r = draft.rect(i) {
                    boxFields(i, r)
                } else {
                    TextField(Words.layoutName, text: $name)
                        .textFieldStyle(.roundedBorder).frame(width: 110)
                        .onSubmit { if ui.draft?.rename(name) != true { name = draft.layout.name } }
                        .accessibilityLabel(Words.layoutName)
                    Spacer(minLength: 0)
                    Text(Words.size).foregroundStyle(t.fg2)
                    NumberField(label: Words.width, value: draft.layout.width) { ui.draft?.resize(width: $0, height: draft.layout.height) }
                    Text(Words.times).foregroundStyle(t.fg2)
                    NumberField(label: Words.height, value: draft.layout.height) { ui.draft?.resize(width: draft.layout.width, height: $0) }
                }
            }
        }

        /// LAY-08: the box's zone, then its place on the canvas.
        @ViewBuilder private func boxFields(_ i: Int, _ r: EngineState.Rect) -> some View {
            if !draft.layout.zones.isEmpty { zoneMenu(i) }
            Spacer(minLength: 0)
            Text(Words.x).foregroundStyle(t.fg2)
            NumberField(label: Words.x, value: r.x) { ui.draft?.place(i, at: EngineState.Rect(x: $0, y: r.y, w: r.w, h: r.h)) }
            Text(Words.y).foregroundStyle(t.fg2)
            NumberField(label: Words.y, value: r.y) { ui.draft?.place(i, at: EngineState.Rect(x: r.x, y: $0, w: r.w, h: r.h)) }
            Text(Words.w).foregroundStyle(t.fg2)
            NumberField(label: Words.w, value: r.w) { ui.draft?.place(i, at: EngineState.Rect(x: r.x, y: r.y, w: $0, h: r.h)) }
            Text(Words.h).foregroundStyle(t.fg2)
            NumberField(label: Words.h, value: r.h) { ui.draft?.place(i, at: EngineState.Rect(x: r.x, y: r.y, w: r.w, h: $0)) }
        }

        private func zoneMenu(_ box: Int) -> some View {
            Menu(draft.layout.boxes[safe: box]?.zone ?? Words.onCanvas) {
                Button(Words.onCanvas) { ui.draft?.setZone(box, nil) }
                ForEach(draft.layout.zones, id: \.name) { z in Button(z.name) { ui.draft?.setZone(box, z.name) } }
            }
            .menuStyle(.borderlessButton).menuIndicator(.visible).fixedSize().accessibilityLabel(Words.zoneMenu)
        }

        /// LAY-08: the zone's name and its place.
        @ViewBuilder private func zoneFields(_ z: Int, _ zone: EngineState.Zone) -> some View {
            TextField(Words.zoneName, text: $zoneText)
                .textFieldStyle(.roundedBorder).frame(width: 110)
                .onSubmit { if ui.draft?.renameZone(z, zoneText) != true { zoneText = zone.name } }
                .accessibilityLabel(Words.zoneName)
            Spacer(minLength: 0)
            Text(Words.x).foregroundStyle(t.fg2)
            NumberField(label: Words.x, value: zone.x) { ui.draft?.placeZone(z, at: EngineState.Rect(x: $0, y: zone.y, w: zone.w, h: zone.h)) }
            Text(Words.y).foregroundStyle(t.fg2)
            NumberField(label: Words.y, value: zone.y) { ui.draft?.placeZone(z, at: EngineState.Rect(x: zone.x, y: $0, w: zone.w, h: zone.h)) }
            Text(Words.w).foregroundStyle(t.fg2)
            NumberField(label: Words.w, value: zone.w) { ui.draft?.placeZone(z, at: EngineState.Rect(x: zone.x, y: zone.y, w: $0, h: zone.h)) }
            Text(Words.h).foregroundStyle(t.fg2)
            NumberField(label: Words.h, value: zone.h) { ui.draft?.placeZone(z, at: EngineState.Rect(x: zone.x, y: zone.y, w: zone.w, h: $0)) }
        }
    }

    /// The layout at its real proportion: the output's picture under, the outlines and handles over.
    private struct Board: View {
        @Environment(\.theme) private var t
        @EnvironmentObject private var engine: EngineClient
        @EnvironmentObject private var ui: UIState
        let draft: LayoutDraft
        /// The box being dragged and where it is now; only the drop is one `place`, one undo step.
        @State private var live: (box: Int, rect: EngineState.Rect, lines: [LayoutDraft.Guide])?
        /// The zone being dragged or sized and where it is now; only the drop is one `placeZone`.
        @State private var liveZone: (zone: Int, rect: EngineState.Rect)?

        /// The one place where the wanted rect becomes the rect that is shown and dropped (LAY-08): snapped, unless ⌘ is held, then stopped on a stage.
        private func settled(_ wanted: EngineState.Rect, box: Int, _ h: (Int, Int), scale: Double) -> (rect: EngineState.Rect, lines: [LayoutDraft.Guide]) {
            var edges: LayoutDraft.Edges = []
            if h == (0, 0) { edges = .all }
            if h.0 < 0 { edges.insert(.left) }
            if h.0 > 0 { edges.insert(.right) }
            if h.1 < 0 { edges.insert(.top) }
            if h.1 > 0 { edges.insert(.bottom) }
            let snap = NSEvent.modifierFlags.contains(.command)
                ? LayoutDraft.Snap(rect: wanted, lines: [])
                : draft.snapped(box, to: wanted, edges: edges, within: LayoutDraft.snapDistance(scale: scale))
            return (draft.stopped(box, at: snap.rect, keepsSize: h == (0, 0)), snap.lines)
        }

        /// A handle is a direction on each axis: -1 the low edge, 1 the high one, 0 neither; (0, 0) is the box itself.
        private func dragged(_ start: EngineState.Rect, _ h: (Int, Int), by d: CGSize, scale: Double) -> EngineState.Rect {
            let dx = Double(d.width) / scale, dy = Double(d.height) / scale
            var r = start
            if h.0 == 0 && h.1 == 0 { r = EngineState.Rect(x: start.x + dx, y: start.y + dy, w: start.w, h: start.h) }
            if h.0 < 0 { let w = max(1, start.w - dx); r = EngineState.Rect(x: start.x + start.w - w, y: r.y, w: w, h: r.h) }
            if h.0 > 0 { r = EngineState.Rect(x: r.x, y: r.y, w: max(1, start.w + dx), h: r.h) }
            if h.1 < 0 { let hh = max(1, start.h - dy); r = EngineState.Rect(x: r.x, y: start.y + start.h - hh, w: r.w, h: hh) }
            if h.1 > 0 { r = EngineState.Rect(x: r.x, y: r.y, w: r.w, h: max(1, start.h + dy)) }
            return r
        }

        /// FIX-41: a click on the canvas takes the keys from a typed field, so the arrows move the box.
        private func takeKeys() { for w in NSApp.windows where w.firstResponder is NSText { w.makeFirstResponder(nil) } }

        private func drag(_ box: Int, _ h: (Int, Int), scale: Double) -> some Gesture {
            DragGesture(minimumDistance: 0)
                .onChanged { v in
                    takeKeys()
                    guard let start = draft.rect(box) else { return }
                    if ui.draft?.chosen != box { ui.draft?.chosen = box }
                    if v.translation == .zero { live = (box, start, []); return }
                    let s = settled(dragged(start, h, by: v.translation, scale: scale), box: box, h, scale: scale)
                    live = (box, s.rect, s.lines)
                }
                .onEnded { v in
                    if v.translation != .zero, let start = draft.rect(box) { ui.draft?.place(box, at: settled(dragged(start, h, by: v.translation, scale: scale), box: box, h, scale: scale).rect) }
                    live = nil
                }
        }

        private func zoneRect(_ z: EngineState.Zone) -> EngineState.Rect { EngineState.Rect(x: z.x, y: z.y, w: z.w, h: z.h) }

        private func shownZone(_ z: Int) -> EngineState.Rect? {
            if let l = liveZone, l.zone == z { return l.rect }
            return draft.layout.zones[safe: z].map(zoneRect)
        }

        /// A box against the zone that is dragged goes along.
        private func shown(_ box: Int) -> EngineState.Rect? {
            if live?.box == box { return live?.rect }
            guard let r = draft.rect(box) else { return nil }
            guard let l = liveZone, let zone = draft.layout.zones[safe: l.zone], draft.layout.boxes[safe: box]?.zone == zone.name else { return r }
            return EngineState.Rect(x: r.x + l.rect.x - zone.x, y: r.y + l.rect.y - zone.y, w: r.w, h: r.h)
        }

        private func dragZone(_ z: Int, _ h: (Int, Int), scale: Double) -> some Gesture {
            DragGesture(minimumDistance: 0)
                .onChanged { v in
                    takeKeys()
                    guard let zone = draft.layout.zones[safe: z] else { return }
                    if ui.draft?.chosenZone != z { ui.draft?.chosenZone = z }
                    let start = zoneRect(zone)
                    liveZone = (z, v.translation == .zero ? start : draft.inside(dragged(start, h, by: v.translation, scale: scale), keepsSize: h == (0, 0)))
                }
                .onEnded { v in
                    if v.translation != .zero, let zone = draft.layout.zones[safe: z] {
                        ui.draft?.placeZone(z, at: draft.inside(dragged(zoneRect(zone), h, by: v.translation, scale: scale), keepsSize: h == (0, 0)))
                    }
                    liveZone = nil
                }
        }

        /// The dashed outlines, under the boxes.
        private func outlines(_ scale: Double) -> some View {
            ForEach(draft.layout.zones.indices, id: \.self) { z in
                if let r = shownZone(z) {
                    Rectangle().strokeBorder(draft.chosenZone == z ? t.blue : t.fg3, style: StrokeStyle(lineWidth: 1, dash: [3, 3]))
                        .frame(width: r.w * scale, height: r.h * scale)
                        .offset(x: r.x * scale, y: r.y * scale).allowsHitTesting(false)
                }
            }
        }

        /// Where each name tag sits (FIX-47): right of the zone's top-left handle, and a tag row lower
        /// for every earlier tag it would lie on, so tags of zones that share a corner stay readable.
        private func tagSpots(_ scale: Double) -> [Int: CGPoint] {
            var spots: [Int: CGPoint] = [:]
            var placed: [CGRect] = []
            for z in draft.layout.zones.indices {
                guard let r = shownZone(z), let zone = draft.layout.zones[safe: z] else { continue }
                let text = NSAttributedString(string: zone.name, attributes: [.font: NSFont.systemFont(ofSize: Typo.small, weight: .medium, width: .condensed)]).size()
                let size = CGSize(width: text.width + 4, height: text.height + 4)
                var spot = CGPoint(x: r.x * scale + 10, y: r.y * scale)
                while placed.contains(where: { $0.intersects(CGRect(origin: spot, size: size)) }) { spot.y += size.height }
                placed.append(CGRect(origin: spot, size: size))
                spots[z] = spot
            }
            return spots
        }

        /// The name tags, over the boxes: a tap chooses a zone, a drag moves it.
        private func tags(_ scale: Double) -> some View {
            let spots = tagSpots(scale)
            return ForEach(draft.layout.zones.indices, id: \.self) { z in
                if let spot = spots[z], let zone = draft.layout.zones[safe: z] {
                    let on = draft.chosenZone == z
                    Text(zone.name).font(Typo.legend(Typo.small)).foregroundStyle(on ? t.blue : t.fg3).padding(2)
                        .contentShape(Rectangle())
                        .offset(x: spot.x, y: spot.y)
                        .gesture(dragZone(z, (0, 0), scale: scale))
                        .accessibilityLabel(Words.zoneLabel(zone.name))
                        .accessibilityAddTraits(on ? .isSelected : [])
                }
            }
        }

        private func handleViews<G: Gesture>(_ r: EngineState.Rect, scale: Double, _ gesture: @escaping (Int, Int) -> G) -> some View {
            ForEach(Self.handles, id: \.id) { hd in
                Rectangle().fill(t.blue).frame(width: 8, height: 8)
                    .frame(width: 16, height: 16).contentShape(Rectangle())
                    .offset(x: (r.x + r.w * Double(hd.x + 1) / 2) * scale - 8, y: (r.y + r.h * Double(hd.y + 1) / 2) * scale - 8)
                    .gesture(gesture(hd.x, hd.y))
                    .accessibilityLabel(Words.handle)
            }
        }

        var body: some View {
            GeometryReader { room in
                let l = draft.layout
                let scale = max(0.000_001, min(Double(room.size.width) / l.width, Double(room.size.height) / l.height))
                let w = l.width * scale, h = l.height * scale
                ZStack(alignment: .topLeading) {
                    if let image = engine.layoutPicture(of: l.id) {
                        Image(nsImage: image).resizable().frame(width: w, height: h)
                    } else {
                        Rectangle().fill(t.panel).frame(width: w, height: h)
                            .overlay(Text(Words.noLayoutPicture).font(Typo.legend()).foregroundStyle(t.fg2))
                    }
                    Color.clear.frame(width: w, height: h).contentShape(Rectangle()).onTapGesture { takeKeys(); ui.draft?.chosen = nil; ui.draft?.chosenZone = nil }
                    outlines(scale)
                    ForEach(l.boxes.indices, id: \.self) { i in
                        if let r = shown(i) {
                            let on = draft.chosen == i
                            Rectangle().strokeBorder(on ? t.blue : t.fg2, lineWidth: 1)
                                .contentShape(Rectangle())
                                .frame(width: r.w * scale, height: r.h * scale)
                                .offset(x: r.x * scale, y: r.y * scale)
                                .gesture(drag(i, (0, 0), scale: scale))
                                .accessibilityElement()
                                .accessibilityLabel(Words.boxLabel(i + 1, Words.boxKind(l.boxes[i].content)))
                                .accessibilityAddTraits(on ? .isSelected : [])
                        }
                    }
                    tags(scale)
                    ForEach(Array((live?.lines ?? []).enumerated()), id: \.offset) { _, g in
                        Path { p in
                            switch g {
                            case .vertical(let x): p.move(to: CGPoint(x: x * scale, y: 0)); p.addLine(to: CGPoint(x: x * scale, y: h))
                            case .horizontal(let y): p.move(to: CGPoint(x: 0, y: y * scale)); p.addLine(to: CGPoint(x: w, y: y * scale))
                            }
                        }
                        .stroke(t.amber, lineWidth: 1).allowsHitTesting(false)
                    }
                    if let i = draft.chosen, let r = shown(i) {
                        handleViews(r, scale: scale) { drag(i, ($0, $1), scale: scale) }
                    }
                    if let z = draft.chosenZone, let r = shownZone(z) {
                        handleViews(r, scale: scale) { dragZone(z, ($0, $1), scale: scale) }
                    }
                }
                .frame(width: w, height: h, alignment: .topLeading)
                .position(x: room.size.width / 2, y: room.size.height / 2)
                .accessibilityElement(children: .contain)
                .accessibilityLabel(Words.layoutCanvas)
            }
        }

        private struct Handle { let x, y: Int; var id: Int { (x + 1) * 3 + y + 1 } }
        private static let handles: [Handle] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)].map { Handle(x: $0.0, y: $0.1) }
    }
}
