import Foundation

/// Every word the user sees (English; Dutch comes with VSA-13, UI-16).
enum Words {
    static let appName = "CMVERSE"
    // Quit (UI-14)
    static let quitQuestion = "Quit CMVERSE?"
    static let screensGoDark = "The screens go dark: the output and the engine stop."
    static let quit = "Quit"
    static let songNotSaved = "This song has changes that are not saved."
    static let layoutNotSaved = "This layout has changes that are not saved."
    static let dontSave = "Don’t Save"
    static func cannotSave(_ why: String) -> String { "It cannot be saved now: \(why)" }
    static let notSavedStays = "Not saved: CMVERSE stays open."
    static let noAnswer = "The engine did not say that it is saved."
    // Status bar
    static let noService = "No service"
    static let engine = "Engine"
    static let noEngine = "No engine"
    static let prepare = "Prepare"
    static let prepareLine = "Prepare: a click chooses, Enter makes live"
    static let chosen = "CHOSEN"
    static let rehearse = "Rehearse"
    static let signals = "Signals"
    static let lock = "Lock"
    static let looks = "Looks"
    static let day = "Day"
    static let night = "Night"
    static let notBuilt = "Not built yet"
    static let locked = "Lock screens is on: open it in the status bar to change the routes."
    static let makeOutput = "Make output"
    static let identify = "Identify"
    static let testPicture = "Test picture"
    static let lockedTest = "Lock screens is on: open it in the status bar to switch the test picture."
    static let lockedIdentify = "Lock screens is on: open it in the status bar to identify a display."
    static let identifyMirror = "This display shows another display's picture, so it cannot be identified alone."
    static let removeOutput = "Remove"
    static let addRoute = "Add route"
    static let wholeScreen = "Whole screen"
    static let part = "Part"
    static let wholeOutput = "Whole output"
    static let place = "Place"
    static let outputName = "Output name"
    static let removeRoute = "×"
    static let removeRouteLabel = "Remove route"
    static let x = "x", y = "y", w = "w", h = "h"
    static let width = "Width", height = "Height", size = "Size", times = "×"
    static let sizeRange = "A layout is 16 to 16384 units on a side."
    static func zoneOutside(_ name: String) -> String { "The zone “\(name)” must lie inside the canvas." }
    static let commandsOff = "No engine to give this to."
    static let goNothing = "Go brings nothing now."
    static let statusBar = "Status bar"
    // Rail
    static let railItems = ["Service", "Songs", "Media", "Layouts", "Screens", "Control"]
    static func railKey(_ n: Int) -> String { "⌘\(n)" }
    static let rail = "Sections"
    // Service
    static let service = "Service"
    static func items(_ n: Int) -> String { n == 1 ? "1 item" : "\(n) items" }
    static func slides(_ n: Int) -> String { n == 1 ? "1 slide" : "\(n) slides" }
    static let missingSong = "Song not in the library"
    static func kindTag(_ kind: String) -> String {
        switch kind {
        case "song": return "SNG"
        case "slides": return "SLD"
        case "media": return "MED"
        case "countdown": return "CNT"
        case "blank": return "BLK"
        default: return String(kind.prefix(3)).uppercased()
        }
    }
    static func itemLabel(_ title: String, _ kind: String, _ slides: Int) -> String { "\(title), \(kindTag(kind)), \(Words.slides(slides))" }
    static func itemLine(_ item: EngineState.Item) -> String {
        switch item.kind {
        case "media", "countdown": return notBuilt
        case "blank": return backgroundOnly
        default: return [item.key, slides(item.slides.count)].compactMap { $0 }.joined(separator: " · ")
        }
    }
    static let backgroundOnly = "Background only"
    static let blank = "Blank"
    /// The title a row shows: an empty one says what is missing.
    static func itemTitle(_ item: EngineState.Item) -> String {
        guard item.title.isEmpty else { return item.title }
        switch item.kind {
        case "blank": return blank
        case "song": return missingSong
        default: return untitled
        }
    }
    // Editing the service (SVC-13, SVC-14)
    static let liveItemStays = "This item is live, so it cannot be removed."
    static let addItem = "Add item"
    static let plus = "+"
    static let addBelow = "Add below"
    static let headingMenu = "Heading…"
    static let headingTitle = "Heading"
    static let add = "Add"
    static let cancel = "Cancel"
    static let moveUp = "Move up"
    static let moveDown = "Move down"
    static let remove = "Remove"
    static let isFirst = "This item is the first already."
    static let isLast = "This item is the last already."
    static func saved(_ saved: Bool?) -> String? { saved.map { $0 ? "Saved" : "Not saved" } }
    // Slides
    static let goToLive = "Go to live"
    /// LIV-02's key of a part, spaced as on the cell; Intro, Ending, Other and no label have none.
    static func partKey(_ label: String?) -> String? {
        guard let label, let letter = label.first, "VCBPT".contains(letter), label.dropFirst().allSatisfy(\.isNumber) else { return nil }
        return label.count == 1 ? label : "\(letter) \(label.dropFirst())"
    }
    static let live = "LIVE"
    static let next = "NEXT"
    static let slidesZone = "Slides"
    static let nothingToShow = "Nothing to show yet."
    static func slideLabel(_ n: Int, _ label: String?, _ text: String, _ second: String? = nil) -> String { "Slide \(n)\(label.map { ", " + $0 } ?? ""): \(text)\(second.map { ". " + $0 } ?? "")" }
    // Screens
    static let onScreen = "On screen"
    static let noScreens = "No screens."
    static let noOutput = "No output"
    static let onOutput = "Output"
    // The Screens page (OUT-02, OUT-09)
    static let on = "On"
    static let waiting = "Waiting"
    static let gone = "Gone"
    static let notThere = "Not there"
    static let operatorsDisplay = "Operator's display"
    static func mirrors(_ other: String) -> String { "Shows the same picture as “\(other)”. Switch mirroring off in the display settings." }
    static func size(_ w: Int, _ h: Int, _ rate: Double) -> String {
        let hz = rate == rate.rounded() ? String(Int(rate)) : String(format: "%g", (rate * 100).rounded() / 100)
        return "\(w) × \(h) · \(hz) Hz"
    }
    static func outputName(_ name: String) -> String { name.isEmpty ? "Leading screen" : name }
    static let displaysTitle = "Displays"
    static let outputsTitle = "Outputs"
    static let noDisplays = "No displays: the output lists them when it runs."
    static let noOutputs = "No outputs: the output lists them when it runs."
    static func displayLabel(_ n: Int, _ name: String, _ size: String) -> String { "Display \(n), \(name), \(size)" }
    static let screensPage = "Screens page"
    // The Songs page (SNG-04)
    static let findSong = "Find a song"
    static func noSong(_ text: String) -> String { "No song has “\(text)”." }
    static let noSongs = "The library has no songs."
    static let songsPage = "Songs page"
    static let newSong = "New song"
    static let showNow = "Show now", showNowKey = "⇧⌘↩"
    static let listOpen = "The list that adds is open."
    static let addToService = "Add to service", addKey = "⌘↩"
    static let notAmongFound = "The chosen song is not among the songs found."
    static let noSongChosen = "No song of the library is chosen."
    static let notInService = "not in the service"
    static let songList = "Songs of the library"

    // The song editor (SNG-05)
    static func songField(_ field: SongDraft.Field) -> String {
        switch field {
        case .title: return "Title"
        case .otherTitles: return "Other titles"
        case .authors: return "Authors"
        case .copyright: return "Copyright"
        case .ccli: return "CCLI"
        case .language: return "Language"
        case .key: return "Key"
        case .tempo: return "Tempo"
        case .tags: return "Tags"
        case .notes: return "Notes"
        }
    }
    static let separate = "Separate with ;"
    static let arrangement = "Arrangement"
    static let newArrangement = "New arrangement…"
    static let newArrangementTitle = "New arrangement"
    static let arrangementName = "Name"
    static let orderLine = "Order of the parts"
    static let orderPrompt = "As the text"
    static let order = "Order"
    static let songParts = "Parts of the song"
    static let takeOut = "Take out"
    static let addsToOrder = "Click to add at the end"
    static let standardStays = "Every song has Standard"
    static let songLayout = "Layout"
    static let noSongLayout = "None"
    static let songText = "Text of the song"
    static let textTab = "Text"
    static let addLanguage = "Add a language"
    static let addTab = "+"
    static let newLanguageTitle = "New language"
    static let languageName = "Name"
    static let songSlides = "Slides of the song"
    static let songLeaveLine = "The changes of this song are lost."
    static let black = "Black"
    static let noPicture = "No picture"
    static let openLarge = "Open large"
    static let screensZone = "Screens"
    // Bottom bar
    static let findPlaceholder = "Find a song to add", findKey = "⌘F"
    // Adding to the service (SVC-02, SVC-16)
    static let nothingAdded = "The engine did not answer: nothing was added."
    static let atTheEnd = "At the end", addAtEnd = "Add at the end", cross = "×"
    static func below(_ title: String) -> String { "Below “\(title)”" }
    static func songs(_ n: Int) -> String { n == 1 ? "1 song" : "\(n) songs" }
    static let find = "Search"
    static let back = "Back"
    static let clearAll = "Clear all", clearSlide = "Slide", background = "Background", overlay = "Overlay", message = "Message"
    static let restore = "Restore", logo = "Logo"
    static let clearAllKey = "F1", clearSlideKey = "F2", backgroundKey = "F3", overlayKey = "F4", messageKey = "F5"
    static let logoKey = "L", blackKey = ".", backKey = "←"
    static let cleared = "Cleared"
    static let nothingToRestore = "Nothing to restore."
    static let updateLive = "Update live"
    static let liveSlideGone = "The slide that is on is not in the song any more."
    static func more(_ n: Int) -> String { "+\(n)" }
    static let messages = "Messages"
    static let bottomBar = "Search, layers and keys"
    // GO block
    static let go = "GO"
    static let goBlock = "Now and next"
    static let nothingOn = "Nothing is on"
    static let allBlack = "All screens are black"
    static func nowLine(_ label: String?, _ first: String) -> String { [label, first].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: " ") }
    static func clearedLine(_ label: String?, _ first: String) -> String { "\(cleared): " + nowLine(label, first) }
    static func nextLine(_ label: String?, _ first: String) -> String { "Next: " + nowLine(label, first) }
    static func nextItemLine(_ title: String, _ label: String?, _ first: String) -> String { "Next: \(title) · " + nowLine(label, first) }
    static let untitled = "Untitled"
    static func place(_ title: String, _ index: Int, _ count: Int) -> String { "\(title) · \(index) of \(count)" }
    // The link with the engine (ENG-12)
    static let connecting = "Connecting to the engine…"
    static let engineLost = "No connection with the engine: what you see is the last it said. Trying again."
    static func stranger(_ port: UInt16) -> String { "Another program than CMVERSE's engine has port \(port), so the engine cannot be reached." }
    static func otherVersion(_ v: Int) -> String { "The engine speaks version \(v) and this app version 1. Install the app and the engine from the same release." }
    static let unreadable = "The engine said something this app cannot read: what you see is the last it could."
    // The daemon's launcher
    static let noDaemon = "There is no engine program next to this app."
    static func cannotStart(_ why: String) -> String { "The engine could not be started: \(why)" }
    static func stopped(_ code: Int32) -> String { "The engine stopped (code \(code)) and is started again. Log: ~/Library/Logs/CMVERSE/daemon.log" }
    // The Layouts page (LAY-08, UI-06)
    static let lockedLayouts = "Lock screens is on: open it in the status bar to save or remove a layout."
    static let layoutsPage = "Layouts page"
    static let layoutsTitle = "Layouts"
    static let newLayout = "New layout"
    static let newStageLayout = "New stage layout"
    static let stageOverlap = "The boxes of a stage layout may not overlap."
    static func numbered(_ name: String, _ n: Int) -> String { "\(name) \(n)" }
    static let removeLayout = "Remove"
    static func removeQuestion(_ name: String) -> String { "Remove “\(name)”?" }
    static let removeLine = "The layout is taken off this computer. This cannot be undone."
    static let stageTag = "Stage"
    static let noLayouts = "No layouts."
    static let noLayoutOpen = "No layout is open."
    static let undo = "Undo"
    static let revert = "Revert"
    static let save = "Save"
    static let nothingToUndo = "Nothing to undo."
    static let nothingToRevert = "Nothing has changed."
    static let nothingToSave = "Nothing has changed."
    static let fullestSlide = "Fullest slide"
    static let pictureSlide = "Slide of the picture"
    static func slideChoice(_ title: String, _ name: String) -> String { "\(title) · \(name)" }
    static func slideNumber(_ n: Int) -> String { "Slide \(n)" }
    /// A slide named by its label and its first words, so the builder can tell slides apart.
    static func slideName(_ slide: EngineState.Slide, _ n: Int) -> String {
        let words = slide.text.split(whereSeparator: \.isWhitespace)
        let head = words.prefix(5).joined(separator: " ") + (words.count > 5 ? " …" : "")
        guard let label = slide.label else { return words.isEmpty ? slideNumber(n) : head }
        return words.isEmpty ? label : "\(label) · \(head)"
    }
    static let noLayoutPicture = "No output: no picture"
    static let layoutName = "Layout name"
    static let layoutList = "Layouts of this computer"
    static let layoutCanvas = "The layout and its boxes"
    static let leaveQuestion = "Leave without saving?"
    static let leaveLine = "The changes of this layout are lost."
    static let leave = "Leave"
    static let stay = "Stay"
    static func boxLabel(_ n: Int, _ content: String) -> String { "Box \(n), \(content)" }
    static let handle = "Handle"
    static func boxKind(_ kind: String) -> String {
        switch kind {
        case "slide": return "Slide"
        case "title": return "Title"
        case "text": return "Text"
        case "shape": return "Shape"
        case "next_slide": return "Next slide"
        case "next_title": return "Next title"
        case "part": return "Part"
        case "arrangement": return "Arrangement"
        case "note": return "Note"
        default: return kind
        }
    }
    static let newText = "Text"
    static let noRoom = "No room for another box: make a box smaller or remove one first."
    static let addBox = "Add box"
    static let inFront = "In front"
    static let behind = "Behind"
    static let removeBox = "Remove box"
    static let noBoxChosen = "No box is chosen."
    static let newZone = "Zone"
    static let addZone = "Add zone"
    static let removeZone = "Remove zone"
    static let zoneName = "Zone name"
    static let zoneMenu = "Zone"
    static let onCanvas = "Canvas"
    static let zoneNameEmpty = "A zone needs a name."
    static func zoneNameTaken(_ name: String) -> String { "There is already a zone “\(name)”." }
    static func zoneLabel(_ name: String) -> String { "Zone \(name)" }
    // The type of a box (LAY-02)
    static let typeFont = "Font"
    static let ownFont = "The app's own (Inter)"
    static func fontMissing(_ name: String) -> String { "The screens show Inter: this Mac lacks “\(name)”." }
    static let typeWeight = "Weight"
    static func weightName(_ weight: Int) -> String {
        switch weight {
        case 100: return "100 Thin"
        case 200: return "200 Extra light"
        case 300: return "300 Light"
        case 400: return "400 Regular"
        case 500: return "500 Medium"
        case 600: return "600 Semibold"
        case 700: return "700 Bold"
        case 800: return "800 Extra bold"
        case 900: return "900 Black"
        default: return "\(weight)"
        }
    }
    static let typeSize = "Size"
    // Languages, the second's type and the chords (LAY-04, LAY-06)
    static let typeText = "Text"
    static let typeSecond = "Second"
    static let typeLivePlace = "Live place"
    static let typeChords = "Chords"
    static let languages = "Languages"
    static func languagesName(_ value: String) -> String {
        switch value {
        case "second": return "Second language"
        case "line_by_line": return "Line by line"
        case "under_each_other": return "Under each other"
        default: return "First language"
        }
    }
    static let ownType = "Own type"
    static let secondInText = "The second language is drawn in the text's type."
    static let placeInText = "The live place is drawn in the text's type, in yellow."
    static let percentOfText = "% of the text"
    static let typeSmallest = "Smallest size"
    static let lineSpacing = "Line spacing"
    static let letterSpacing = "Letter spacing"
    static let typeColour = "Colour"
    static let capitals = "Capitals"
    static let across = "Across"
    static let down = "Down"
    static func alignName(_ align: String) -> String {
        switch align {
        case "left": return "Left"
        case "right": return "Right"
        case "top": return "Top"
        case "bottom": return "Bottom"
        case "middle": return "Middle"
        default: return "Centre"
        }
    }
    static let outline = "Outline"
    static let outlineWidth = "Outline width"
    static let shadow = "Shadow"
    static let shadowAcross = "Shadow across"
    static let shadowDown = "Shadow down"
    static let shadowBlur = "Blur"
    static let plate = "Plate"
    static let plateLine = "Per line"
    static let plateMargin = "Margin"
    static let percentOfSize = "% of the size"
    static let percent = "%"
    static let widthShort = "Width"
    static let acrossShort = "x"
    static let downShort = "y"
    // Import (SNG-10, 16 to 18)
    static let importSomething = "Import…"
    static let importTitle = "Import songs"
    static let importPage = "Import of songs"
    static let importWord = "Import"
    static let importLine = "Plain text, ChordPro, OpenLyrics or OpenSong. Nothing is saved before you press Import in the list."
    static let chooseFiles = "Choose files or a folder…"
    static let orPaste = "Or paste the text of a song:"
    static let pasteField = "Pasted text of a song"
    static let read = "Read"
    static let readAgain = "Read again"
    static let nothingPasted = "Nothing is pasted yet."
    static let pasteTooLong = "That is over 500 kB, too much to paste. Save it as a file and choose that."
    static let tooManyChosen = "Those are too many files to choose one by one. Choose the folder they are in."
    static func reading(_ done: Int, _ of: Int?) -> String { of.map { "Reading \(done) of \($0) files…" } ?? "Looking for files…" }
    static let saving = "Saving the songs…"
    static let savingBeforeQuit = "Saving first: CMVERSE quits when that is done."
    static let stillSaving = "The songs are not saved yet."
    static let importNotSaved = "The imported songs are not saved"
    static let importNotSavedLine = "The engine keeps trying. When you quit now, they may be gone."
    static func imported(_ n: Int) -> String { n == 1 ? "1 song imported." : "\(n) songs imported." }
    static func notOnDisk(_ n: Int) -> String { n == 1 ? "1 song is not on the disk yet." : "\(n) songs are not on the disk yet." }
    static let keepsTrying = "The engine keeps trying. Leave CMVERSE open."
    static let done = "Done"
    static let importLost = "The connection with the engine was lost."
    static let importLostLine = "Read again: songs that were saved then show as the same."
    static func importSongs(_ n: Int) -> String { n == 1 ? "Import 1 song" : "Import \(n) songs" }
    static let nothingToImport = "No song is chosen to import."
    static func importFound(_ n: Int) -> String { n == 1 ? "1 found" : "\(n) found" }
    static func group(_ kind: SongImport.Kind) -> String {
        switch kind {
        case .changed: return "Changed against yours"
        case .unread: return "Not read"
        case .new: return "New"
        case .same: return "The same"
        }
    }
    static func groupLabel(_ kind: SongImport.Kind, _ n: Int) -> String { "\(group(kind)), \(n)" }
    static let showRows = "Shows the songs"
    static let hideRows = "Hides the songs"
    static let showTexts = "Shows both texts"
    static let hideTexts = "Hides both texts"
    static let pastedText = "Pasted text"
    static let leaveOut = "Leave out"
    static let keepYours = "Keep yours"
    static let keepBoth = "Keep both"
    static let forAll = "For all changed songs"
    static let allSongs = "all changed songs"
    static func choiceLabel(_ choice: String, _ of: String) -> String { "\(choice), \(of)" }
    static func differs(_ what: String) -> String {
        switch what {
        case "number": return "CCLI number"
        case "order": return "Order of the parts"
        default: return what.prefix(1).uppercased() + what.dropFirst()
        }
    }
    static func differsLine(_ what: [String]) -> String {
        "Differs: " + what.map { $0 == "number" ? "CCLI number" : $0 }.joined(separator: ", ")
    }
    static let importNothing = "none"
    static let yours = "Yours"
    static let theirs = "In the file"
    static let fetching = "…"
    static let otherSign = "≠"
    static let onlySign = "+"
    static func comparedLine(_ side: String, _ text: String, differs: Bool) -> String { "\(side)\(differs ? ", differs" : ""): \(text)" }
    static let noSongsFound = "No songs were found."
    static func passedBy(_ n: Int) -> String { n == 1 ? "1 file that is no song was passed by." : "\(n) files that are no songs were passed by." }
    static func tooDeep(_ n: Int) -> String {
        n == 1 ? "1 folder lies deeper than 8 folders and was not looked into." : "\(n) folders lie deeper than 8 folders and were not looked into."
    }
    static func notLookedAt(_ n: Int) -> String { n == 1 ? "1 file beyond the 10 000 was not looked at." : "\(n) files beyond the 10 000 were not looked at." }
}
