import Foundation

/// What the operator has open in this window and nobody else knows (UI-09). Never what is live: that is the engine's.
@MainActor final class UIState: ObservableObject {
    /// With Prepare on a click only chooses; off at every start.
    @Published var prepare = false { didSet { if !prepare { chosen = nil } } }
    @Published private(set) var chosen: EngineState.Place?

    nonisolated init() {}

    /// A click: the slide command, or with Prepare on only the choice.
    func click(_ item: String, _ index: Int) -> Command? {
        guard prepare else { return .slide(item: item, index: index) }
        chosen = EngineState.Place(item: item, index: index, aside: nil)
        return nil
    }

    /// Enter makes the choice live. It stays chosen until the engine says so: a command can get lost.
    func enter() -> Command? {
        guard prepare, let chosen else { return nil }
        return .slide(item: chosen.item, index: chosen.index)
    }

    /// The choice goes when it is live, when the service changed or when the middle shows another item.
    func follow(from old: EngineState?, to new: EngineState) {
        guard let chosen else { return }
        let live = new.live == chosen && !new.isBlack
        let changed = old.map { $0.service != new.service } ?? false
        if live || changed || new.shown?.id != chosen.item { self.chosen = nil }
    }
}
