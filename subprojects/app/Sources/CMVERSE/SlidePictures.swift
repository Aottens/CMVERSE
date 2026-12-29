import SwiftUI

/// The pictures of slides that are not on (UI-08, SNG-05): tells the daemon which slides are in sight, has their pictures drawn and keeps them.
/// An object of its own, so that a picture that comes redraws the cells and not the window.
@MainActor final class SlidePictures: ObservableObject {
    /// Whose slides: an item of the open service, or the song being typed.
    enum Of: Equatable { case item(String), song(String) }

    private struct Slide: Decodable, Equatable { let index: Int; let text: String; let id: String? }
    private struct Mapping: Equatable { let of: Of; let slides: [Slide] }
    private struct Message: Decodable { let type: String; let v: Int }
    private struct IDs: Decodable { let item, song: String?; let slides: [Slide] }
    private struct Drawn: Decodable { let id: String; let png: String? }

    /// Of the last `slide_ids`.
    @Published private var mapping: Mapping?
    /// By id: an id always means the same picture.
    @Published private var images: [String: NSImage] = [:]
    private var ages: [String] = []
    private var failed: Set<String> = [], waiting: Set<String> = []
    private var of: Of?, sight: Set<Int> = [], telling = false
    private var resting: Timer?
    private let pause: TimeInterval
    private let send: @MainActor (Command) -> Void

    init(pause: TimeInterval = 0.3, send: @escaping @MainActor (Command) -> Void) {
        self.pause = pause
        self.send = send
    }

    var kept: Int { images.count }

    /// Only while its slide still has these words.
    func picture(_ of: Of, _ index: Int, _ text: String) -> NSImage? {
        guard let mapping, mapping.of == of, let id = mapping.slides.first(where: { $0.index == index && $0.text == text })?.id else { return nil }
        return images[id]
    }

    /// A cell that comes or goes. All of one turn of the main loop are told in one; a late word of a page that went is ignored.
    func see(_ of: Of, _ index: Int, _ inSight: Bool) {
        if inSight {
            if of != self.of { self.of = of; sight = [] }
            sight.insert(index)
        } else {
            guard of == self.of else { return }
            sight.remove(index)
        }
        guard !telling else { return }
        telling = true
        // The run loop, not the main queue (see `KeysInText`).
        RunLoop.main.perform(inModes: [.common]) { [weak self] in MainActor.assumeIsolated { self?.tell() } }
    }

    private func tell() {
        telling = false
        if let of { send(.watchSlides(of, sight.sorted())) }
    }

    /// The engine may be new and knows nothing of this app (ENG-07).
    func connected() {
        waiting = []
        if !sight.isEmpty { tell() }
    }

    /// `slide_ids` and `slide_picture`; what it does not know changes nothing.
    func receive(_ text: String) {
        let data = Data(text.utf8), json = JSONDecoder()
        guard let head = try? json.decode(Message.self, from: data), head.v == 1 else { return }
        if head.type == "slide_ids", let m = try? json.decode(IDs.self, from: data), let of = m.item.map(Of.item) ?? m.song.map(Of.song) {
            let new = Mapping(of: of, slides: m.slides)
            if new != mapping { mapping = new }
            waiting.formIntersection(m.slides.compactMap(\.id))
            resting?.invalidate()
            resting = nil
            if case .item = of { ask() } else { rest() }
        } else if head.type == "slide_picture", let m = try? json.decode(Drawn.self, from: data) {
            if let image = m.png.flatMap({ Data(base64Encoded: $0) }).flatMap(NSImage.init(data:)) { keep(m.id, image) } else { failed.insert(m.id) }
            if waiting.remove(m.id) != nil, waiting.isEmpty, resting == nil { ask() }
        }
    }

    /// SNG-05: asked when the keys rest, so that fast typing asks only for the last.
    private func rest() {
        let timer = Timer(timeInterval: pause, repeats: false) { [weak self] _ in
            MainActor.assumeIsolated { self?.resting = nil; self?.ask() }
        }
        RunLoop.main.add(timer, forMode: .common)
        resting = timer
    }

    /// The first 16 that are not there (INTERFACE.md).
    private func ask() {
        var named = Set<String>()
        let ids = (mapping?.slides ?? []).compactMap(\.id).filter { images[$0] == nil && !failed.contains($0) && named.insert($0).inserted }.prefix(16)
        guard !ids.isEmpty, Set(ids) != waiting else { return }
        waiting = Set(ids)
        send(.drawSlides(Array(ids)))
    }

    /// At most 100: the oldest go, never one of the slides in sight.
    private func keep(_ id: String, _ image: NSImage) {
        if images[id] == nil { ages.append(id) }
        images[id] = image
        let used = Set((mapping?.slides ?? []).compactMap(\.id))
        while images.count > 100, let old = ages.firstIndex(where: { !used.contains($0) }) { images[ages.remove(at: old)] = nil }
    }
}

/// A slide's picture, fitted on the black of a screen.
struct SlidePicture: View {
    let image: NSImage
    var body: some View { Theme.pictureBlack.overlay { Image(nsImage: image).resizable().scaledToFit() } }
}
