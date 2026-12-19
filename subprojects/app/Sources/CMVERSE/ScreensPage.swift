import SwiftUI

/// OUT-02, OUT-09: every display and the state of each output, in the middle (UI-06).
struct ScreensPage: View {
    @Environment(\.theme) private var t
    @EnvironmentObject private var engine: EngineClient

    var body: some View {
        let displays = engine.state?.displayRows ?? [], outputs = engine.state?.outputRows ?? []
        let off = engine.commandsOff ?? engine.state?.routesOff
        VStack(spacing: 0) {
            TitleRow(title: Words.displaysTitle, right: nil)
            HLine()
            if displays.isEmpty { Empty(text: Words.noDisplays) }
            ForEach(displays, id: \.number) { d in
                HStack(spacing: 10) {
                    Text(String(d.number)).font(Typo.mono(Typo.body)).foregroundStyle(t.fg3).frame(width: 18, alignment: .leading)
                    Text(d.name).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.fg).lineLimit(1)
                    Text(d.size).font(Typo.mono(Typo.body)).foregroundStyle(t.fg2).lineLimit(1)
                    if let note = d.note { Text(note).font(Typo.legend()).foregroundStyle(d.isProblem ? t.amber : t.fg2).lineLimit(1) }
                    Spacer(minLength: 0)
                    if let output = d.output { Text(output).font(Typo.legend()).foregroundStyle(t.fg2).lineLimit(1) }
                    if let state = engine.state, let display = state.displays?[safe: d.number - 1] {
                        Button(Words.identify) { engine.send(.identify(display.display)) }
                            .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(engine.commandsOff ?? state.identifyOff(display))
                    }
                    if let state = engine.state, let display = state.displays?[safe: d.number - 1],
                       state.freeDisplays.contains(display) {
                        Button(Words.makeOutput) { engine.send(state.making(on: display)) }
                            .buttonStyle(FlatButton()).foregroundStyle(t.fg).off(off)
                    }
                }
                .padding(.horizontal, 10).frame(height: 28)
                .accessibilityElement(children: .combine)
                .accessibilityLabel(Words.displayLabel(d.number, d.name, d.size))
                HLine()
            }
            TitleRow(title: Words.outputsTitle, right: nil)
            HLine()
            if outputs.isEmpty { Empty(text: Words.noOutputs) }
            ForEach(Array(outputs.enumerated()), id: \.offset) { i, o in
                HStack(spacing: 10) {
                    Dot(color: o.standing == .on ? t.green : t.amber, label: o.word).fixedSize()
                        .foregroundStyle(o.standing == .on ? t.green : t.amber)
                    Text(o.name).font(Typo.legend(Typo.body, .semibold)).foregroundStyle(t.fg).lineLimit(1)
                    Text(o.display).font(Typo.legend()).foregroundStyle(t.fg2).lineLimit(1)
                    Spacer(minLength: 0)
                    Text(o.screens.joined(separator: ", ")).font(Typo.legend()).foregroundStyle(t.fg2).lineLimit(1)
                    if let state = engine.state, let info = state.outputs?[safe: i] {
                        Button(Words.testPicture) { engine.send(state.testSwitch(info.name)) }
                            .buttonStyle(FlatButton()).foregroundStyle(info.test == true ? t.amber : t.fg)
                            .off(engine.commandsOff ?? state.testOff)
                    }
                }
                .padding(.horizontal, 10).frame(height: 28)
                .help(o.why ?? "")
                .accessibilityElement(children: .combine)
                .accessibilityHint(o.why ?? "")
                HLine()
                if let state = engine.state, let r = state.routes?.first(where: { $0.name == o.name }) {
                    Editor(state: state, output: r, off: off)
                }
            }
            Spacer(minLength: 0)
        }
        .font(Typo.legend(Typo.body, .regular))
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(t.bg)
        .clipped()
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Words.screensPage)
    }

    /// OUT-13: one output's name, its routes and what is added; every change goes as the whole list (`Command.routes`).
    private struct Editor: View {
        @Environment(\.theme) private var t
        @EnvironmentObject private var engine: EngineClient
        let state: EngineState
        let output: EngineState.RouteOutput
        let off: String?
        @State private var name = ""

        var body: some View {
            VStack(spacing: 0) {
                HStack(spacing: 10) {
                    TextField(Words.outputName, text: $name)
                        .textFieldStyle(.roundedBorder).frame(width: 160)
                        .onSubmit {
                            if let c = state.renaming(output.name, to: name) { engine.send(c) } else { name = output.name }
                        }
                    Spacer(minLength: 0)
                    Button(Words.removeOutput) { engine.send(state.removing(output.name)) }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg)
                }
                .padding(.horizontal, 10).frame(height: 28)
                ForEach(Array(output.routes.enumerated()), id: \.offset) { i, r in
                    RouteRow(state: state, output: output, index: i, route: r)
                }
                HStack {
                    Button(Words.addRoute) { if let c = state.addingRoute(to: output.name) { engine.send(c) } }
                        .buttonStyle(FlatButton()).foregroundStyle(t.fg)
                    Spacer(minLength: 0)
                }
                .padding(.horizontal, 10).frame(height: 28)
                HLine()
            }
            .font(Typo.legend()).off(off)
            .onAppear { name = output.name }
            .onChange(of: output.name) { name = $0 }
        }
    }

    private struct RouteRow: View {
        @Environment(\.theme) private var t
        @EnvironmentObject private var engine: EngineClient
        let state: EngineState
        let output: EngineState.RouteOutput
        let index: Int
        let route: EngineState.Route

        private func send(_ r: EngineState.Route) { if let c = state.changing(output.name, route: index, to: r) { engine.send(c) } }
        private func with(part: EngineState.Rect?? = nil, place: EngineState.Rect?? = nil, screen: String? = nil) -> EngineState.Route {
            EngineState.Route(screen: screen ?? route.screen, part: part ?? route.part, place: place ?? route.place)
        }
        @ViewBuilder private func fields(_ r: EngineState.Rect, _ set: @escaping (EngineState.Rect) -> Void) -> some View {
            NumberField(label: Words.x, value: r.x) { set(EngineState.Rect(x: $0, y: r.y, w: r.w, h: r.h)) }
            NumberField(label: Words.y, value: r.y) { set(EngineState.Rect(x: r.x, y: $0, w: r.w, h: r.h)) }
            NumberField(label: Words.w, value: r.w) { set(EngineState.Rect(x: r.x, y: r.y, w: $0, h: r.h)) }
            NumberField(label: Words.h, value: r.h) { set(EngineState.Rect(x: r.x, y: r.y, w: r.w, h: $0)) }
        }

        var body: some View {
            VStack(spacing: 0) {
                menus.padding(.horizontal, 10).frame(height: 28)
                // The numbers of a part (fractions) and a place (pixels) on a row of their own, so the menus keep their room.
                if route.part != nil || route.place != nil {
                    HStack(spacing: 6) {
                        if let p = route.part { fields(p) { send(with(part: .some($0))) } }
                        if route.part != nil, route.place != nil { Spacer().frame(width: 10) }
                        if let p = route.place { fields(p) { send(with(place: .some($0))) } }
                        Spacer(minLength: 0)
                    }
                    .padding(.leading, 24).padding(.trailing, 10).frame(height: 28)
                }
            }
        }

        private var menus: some View {
            HStack(spacing: 10) {
                Menu(route.screen) {
                    ForEach(state.screenNames, id: \.self) { n in Button(n) { send(with(screen: n)) } }
                }.fixedSize()
                Menu(route.part == nil ? Words.wholeScreen : Words.part) {
                    Button(Words.wholeScreen) { send(with(part: .some(nil))) }
                    Button(Words.part) { send(with(part: .some(EngineState.Rect(x: 0, y: 0, w: 1, h: 1)))) }
                }.fixedSize()
                Menu(route.place == nil ? Words.wholeOutput : Words.place) {
                    Button(Words.wholeOutput) { send(with(place: .some(nil))) }
                    Button(Words.place) {
                        send(with(place: .some(EngineState.Rect(x: 0, y: 0, w: Double(output.width), h: Double(output.height)))))
                    }
                }.fixedSize()
                Spacer(minLength: 0)
                Button(Words.removeRoute) { if let c = state.removingRoute(output.name, at: index) { engine.send(c) } }
                    .buttonStyle(FlatButton()).foregroundStyle(t.fg).accessibilityLabel(Words.removeRouteLabel)
            }
            .menuStyle(.borderlessButton).menuIndicator(.visible)
        }
    }

    /// A number that commits on Return; a value `changing` refuses is not sent and the field shows the old one again.
    private struct NumberField: View {
        let label: String
        let value: Double
        let commit: (Double) -> Void
        @State private var text = ""
        private var shown: String { value.formatted(.number.precision(.fractionLength(0...3)).grouping(.never)) }

        var body: some View {
            TextField(label, text: $text)
                .textFieldStyle(.roundedBorder).frame(width: 56).multilineTextAlignment(.trailing)
                .onSubmit {
                    if let n = Double(text.replacingOccurrences(of: ",", with: ".")), n != value { commit(n) }
                    text = shown
                }
                .onAppear { text = shown }
                .onChange(of: value) { _ in text = shown }
                .accessibilityLabel(label)
        }
    }

    private struct Empty: View {
        @Environment(\.theme) private var t
        let text: String
        var body: some View {
            Text(text).font(Typo.legend()).foregroundStyle(t.fg2).padding(10).frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}
