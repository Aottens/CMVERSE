import AppKit
import SwiftUI

/// LAY-02, LAY-08: the type of the chosen box, under the canvas. Each control is one `editType`, one undo step.
struct TypePanel: View {
    typealias TypeStyle = LayoutDraft.TypeStyle
    @Environment(\.theme) private var t
    @EnvironmentObject private var ui: UIState
    let style: TypeStyle
    /// Which type of the box it edits; the chords' has a font, weight, colour and its size as a part of the text's.
    var which: LayoutDraft.Which = .first
    var chordPart: Double?

    /// Read once: the Mac's font families.
    static let fonts = LayoutDraft.fonts()

    private func edit(picking: Bool = false, _ change: @escaping (inout TypeStyle) -> Void) { ui.draft?.editType(which, picking: picking, change) }

    private func label(_ text: String) -> some View { Text(text).font(Typo.legend()).foregroundStyle(t.fg2).lineLimit(1) }

    private func colour(_ word: String, _ rgba: [Int], _ set: @escaping (inout TypeStyle, [Int]) -> Void) -> some View {
        ColorPicker(word, selection: Binding(
            get: { Color(nsColor: LayoutDraft.color(rgba)) },
            set: { new in let c = LayoutDraft.rgba(NSColor(new)); edit(picking: true) { set(&$0, c) } }), supportsOpacity: true)
            .labelsHidden().accessibilityLabel(word)
    }

    /// A part of the size, shown and typed in percent; `shown` is the short word, `word` the field's full name.
    private func percent(_ word: String, shown: String? = nil, _ part: Double, _ set: @escaping (inout TypeStyle, Double) -> Void) -> some View {
        HStack(spacing: 4) {
            label(shown ?? word)
            NumberField(label: word, value: part * 100) { v in edit { set(&$0, v / 100) } }
            label(Words.percent)
        }
        .help(Words.percentOfSize)
    }

    private func segmented(_ word: String, _ value: String, _ options: [String], _ set: @escaping (inout TypeStyle, String) -> Void) -> some View {
        HStack(spacing: 4) {
            label(word)
            Picker(word, selection: Binding(get: { value }, set: { new in edit { set(&$0, new) } })) {
                ForEach(options, id: \.self) { Text(Words.alignName($0)).tag($0) }
            }
            .pickerStyle(.segmented).labelsHidden().controlSize(.small).fixedSize().accessibilityLabel(word)
        }
    }

    private func toggle(_ word: String, _ on: Bool, _ set: @escaping (inout TypeStyle, Bool) -> Void) -> some View {
        Toggle(word, isOn: Binding(get: { on }, set: { new in edit { set(&$0, new) } })).toggleStyle(.checkbox).font(Typo.legend())
    }

    var body: some View {
        let s = style
        ScrollView(.vertical) {
            VStack(alignment: .leading, spacing: 6) {
                HStack(spacing: 8) {
                    label(Words.typeFont)
                    Menu(s.font.isEmpty ? Words.ownFont : s.font) {
                        Button(Words.ownFont) { edit { $0.font = "" } }
                        ForEach(Self.fonts, id: \.self) { family in Button(family) { edit { $0.font = family } } }
                    }
                    .menuStyle(.borderlessButton).menuIndicator(.visible).frame(maxWidth: 220, alignment: .leading).fixedSize().accessibilityLabel(Words.typeFont)
                    label(Words.typeWeight)
                    Menu(Words.weightName(s.weight)) {
                        ForEach(Array(stride(from: 100, through: 900, by: 100)), id: \.self) { w in Button(Words.weightName(w)) { edit { $0.weight = w } } }
                    }
                    .menuStyle(.borderlessButton).menuIndicator(.visible).fixedSize().accessibilityLabel(Words.typeWeight)
                    label(Words.typeColour)
                    colour(Words.typeColour, s.color) { $0.color = $1 }
                }
                if which == .chords {
                    HStack(spacing: 6) {
                        label(Words.typeSize)
                        NumberField(label: Words.typeSize, value: (chordPart ?? 0) * 100) { v in ui.draft?.setChordPart(v / 100) }
                        label(Words.percentOfText)
                    }
                } else {
                    rest(s)
                }
            }
            .padding(.horizontal, 10).padding(.vertical, 4).frame(maxWidth: .infinity, alignment: .leading)
        }
        .frame(height: 120)
    }

    @ViewBuilder private func rest(_ s: TypeStyle) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack(spacing: 6) {
                label(Words.typeSize)
                NumberField(label: Words.typeSize, value: s.size) { v in edit { $0.size = v } }
                label(Words.typeSmallest)
                NumberField(label: Words.typeSmallest, value: s.smallest) { v in edit { $0.smallest = v } }
                toggle(Words.capitals, s.capitals) { $0.capitals = $1 }
            }
            HStack(spacing: 6) {
                label(Words.lineSpacing)
                NumberField(label: Words.lineSpacing, value: s.lineSpacing) { v in edit { $0.lineSpacing = v } }
                percent(Words.letterSpacing, s.letterSpacing) { $0.letterSpacing = $1 }
            }
            HStack(spacing: 10) {
                segmented(Words.across, s.align, ["left", "center", "right"]) { $0.align = $1 }
                segmented(Words.down, s.vertical, ["top", "middle", "bottom"]) { $0.vertical = $1 }
            }
            HStack(spacing: 8) {
                toggle(Words.outline, s.outline != nil) { $0.outline = $1 ? .init(width: 0.04, color: [0, 0, 0, 255]) : nil }
                if let o = s.outline {
                    percent(Words.outlineWidth, shown: Words.widthShort, o.width) { $0.outline?.width = $1 }
                    colour(Words.outline, o.color) { $0.outline?.color = $1 }
                }
            }
            HStack(spacing: 8) {
                toggle(Words.shadow, s.shadow != nil) { $0.shadow = $1 ? .init(x: 0.03, y: 0.05, blur: 0.08, color: [0, 0, 0, 200]) : nil }
                if let o = s.shadow {
                    percent(Words.shadowAcross, shown: Words.acrossShort, o.x) { $0.shadow?.x = $1 }
                    percent(Words.shadowDown, shown: Words.downShort, o.y) { $0.shadow?.y = $1 }
                    percent(Words.shadowBlur, o.blur) { $0.shadow?.blur = $1 }
                    colour(Words.shadow, o.color) { $0.shadow?.color = $1 }
                }
            }
            HStack(spacing: 8) {
                toggle(Words.plate, s.plate != nil) { $0.plate = $1 ? .init(perLine: false, margin: 0.2, color: [0, 0, 0, 128]) : nil }
                if let o = s.plate {
                    toggle(Words.plateLine, o.perLine) { $0.plate?.perLine = $1 }
                    percent(Words.plateMargin, o.margin) { $0.plate?.margin = $1 }
                    colour(Words.plate, o.color) { $0.plate?.color = $1 }
                }
            }
        }
    }
}
