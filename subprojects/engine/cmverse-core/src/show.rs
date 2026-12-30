//! The show: live commands and the copy of everything the screens draw from (ENG-02, LIV-01, 02, 04, 05).
//!
//! `Show` holds the library and the service as they are edited. `Air` holds copies taken at the last live
//! command, with the look chosen live (LAY-05), and `scene` reads only those. Only live commands write `air`, so
//! an edit, a refused command or an ignored Go cannot change a screen.

use std::collections::{BTreeMap, BTreeSet};
use std::mem::discriminant;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::breaks::{break_song, mark};
use crate::search::{phrase, Entry, Query};
use crate::{
    scene, Content, CoreError, Item, Kind, Layer, LayerKind, Layout, Library, LiveSlide, LiveState,
    Look, Part, PartLabel, Scene, ScreenLook, Service, Slide, Song, Taken,
};

/// The id of the service a song off the list is in (LIV-03); no service that is opened has it.
const OFF: &str = "\u{0}off-list";

/// The text a layout is drawn with when the open service has no slide (LAY-08): neutral words, no song.
const MADE_UP: &str = "The morning comes slowly\nover the quiet street\nand light fills the window\nbefore anyone wakes";

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Go,
    Back,
    ToSlide {
        item: String,
        index: usize,
    },
    ToPart(PartLabel),
    /// A song of the library on the screens without being in the service (LIV-03).
    ShowSong(String),
    /// F2: the slide layer (LIV-06).
    ClearSlide,
    /// F1: all layers; a second one brings them back (LIV-06, LIV-07).
    ClearAll,
    /// Brings back what was taken away last (LIV-07).
    Restore,
    /// *Black* on or off (LIV-08).
    Black(bool),
    /// *Update live*: what was edited in the live slide is put on, in place (LIV-09).
    UpdateLive,
    SetSong(Song),
    RemoveSong(String),
    SetLayout(Layout),
    RemoveLayout(String),
    SetLook(Look),
    /// Another look for every screen, live: the place stays (LAY-05).
    ChooseLook(String),
    RemoveLook(String),
    /// An edit of the open service, or opening another one.
    SetService(Service),
    SetGoGuard(u64),
    /// Right after the item `after`; `None` is the first place.
    AddItem {
        item: Item,
        after: Option<String>,
    },
    MoveItem {
        item: String,
        after: Option<String>,
    },
    RemoveItem(String),
}

/// Where in `items` a new item goes: right after `after`.
fn place(items: &[Item], after: &Option<String>) -> Result<usize, CoreError> {
    match after {
        None => Ok(0),
        Some(id) => items
            .iter()
            .position(|i| &i.id == id)
            .map(|p| p.saturating_add(1))
            .ok_or(CoreError::NoItem),
    }
}

/// A second F1 or `.` within this many ms of the first is ignored (LIV-07).
const SECOND_PRESS: u64 = 500;

/// Whether `now` is within `time` ms of `last`. A clock that started again (now before `last`) is not.
fn within(last: Option<u64>, now: u64, time: u64) -> bool {
    last.and_then(|last| now.checked_sub(last))
        .is_some_and(|ms| ms < time)
}

/// What the screens draw from. Never edited, only replaced as a whole. It is saved with the service (ENG-08).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Air {
    library: Library,
    service: Service,
    look: Look,
    live: LiveState,
    /// The look chosen live, with the service it was chosen in (LAY-05); an older save has none.
    #[serde(default)]
    chosen: Option<Chosen>,
    /// The air a song off the list came over: the place in the service (LIV-03). Never nested, nothing taken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    off: Option<Box<Air>>,
}

/// A look chosen live and the ids of the services it belongs to (each once): the open one and, while a slide is
/// live, the live one. It stays until another service is opened.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "ChosenSaved")]
struct Chosen {
    services: Vec<String>,
    look: String,
}

/// How a save holds `Chosen`: the first build wrote one `service`, later ones write `services`.
#[derive(Deserialize)]
struct ChosenSaved {
    #[serde(default)]
    service: Option<String>,
    #[serde(default)]
    services: Vec<String>,
    look: String,
}

impl From<ChosenSaved> for Chosen {
    fn from(saved: ChosenSaved) -> Self {
        let mut services = saved.services;
        if let Some(service) = saved.service {
            if !services.contains(&service) {
                services.insert(0, service);
            }
        }
        Chosen {
            services,
            look: saved.look,
        }
    }
}

impl Air {
    /// The names of the screens of the look this was taken with.
    pub fn screens(&self) -> impl Iterator<Item = &str> {
        self.look.screens.keys().map(String::as_str)
    }

    /// The named leading screen when the look has it, else the first by name.
    pub fn leading(&self) -> Option<&str> {
        self.look.leading()
    }

    pub fn scene(&self, screen: &str) -> Result<Scene, CoreError> {
        scene(&self.library, &self.service, &self.look, &self.live, screen)
    }

    /// The screens *Black* covers now, by name; none when it is off (LIV-08).
    pub fn covered(&self) -> Vec<&str> {
        if !self.live.black() {
            return Vec::new();
        }
        self.screens()
            .filter(|s| self.look.covered(s, &self.library))
            .collect()
    }
}

/// A new song with its search entry made, so that the thread that made it took that time (SNG-18).
#[derive(Debug, Clone, PartialEq)]
pub struct Prepared {
    song: Song,
    entry: Entry,
}

impl Prepared {
    pub fn new(song: Song) -> Prepared {
        let entry = Entry::new(&song);
        Prepared { song, entry }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Show {
    library: Library,
    service: Service,
    go_guard: u64,
    last_go: Option<u64>,
    /// The last F1 and the last `.` that counted (LIV-07); not saved.
    last_clear_all: Option<u64>,
    last_black: Option<u64>,
    air: Air,
    /// The folded songs, by id, for `search` (SNG-04); shared, so a copy of the show stays cheap.
    index: Arc<BTreeMap<String, Entry>>,
    /// The layout and second language the breaks in the library were measured with (SNG-06).
    measured: Option<(Option<Layout>, String)>,
}

/// A slide that is asked for its picture (UI-08): its text as the operator sees it and what the leading screen would
/// show of it; no scene when it shows no slide there or cannot draw it.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub index: usize,
    pub text: String,
    pub scene: Option<Scene>,
}

/// The leading screen's scene of each slide `asked` for, with `item`'s slide of that index live in `air`. An index
/// that `texts` lacks is left out.
fn shown_of(
    air: Result<Air, CoreError>,
    item: &str,
    texts: &[String],
    asked: &[usize],
) -> Vec<Shown> {
    let mut air = air.ok();
    asked
        .iter()
        .filter_map(|&index| {
            let text = texts.get(index)?.clone();
            let scene = air.as_mut().and_then(|air| {
                air.live.slide = Some(LiveSlide::at(item, index));
                // This slide is not on: nothing covers or clears it.
                air.live.taken.clear();
                let leading = air.leading()?.to_string();
                air.scene(&leading).ok().filter(|s| s.slide.is_some())
            });
            Some(Shown { index, text, scene })
        })
        .collect()
}

/// Where the live slide is in its item as it is now (LIV-09).
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// `index` counts the item's slides as they are now; when `gone`, it is the gap Go goes on from.
    pub slide: LiveSlide,
    /// The slide on the screens is not in the item any more.
    pub gone: bool,
}

/// A sung word of a slide; a slide without words has one empty word, so that it has a place too.
struct Word {
    slide: usize,
    label: Option<PartLabel>,
    text: String,
}

impl Word {
    fn same(&self, other: &Word) -> bool {
        self.label == other.label && self.text == other.text
    }
}

fn words(slides: &[Slide]) -> Vec<Word> {
    let mut all = Vec::new();
    for (slide, s) in slides.iter().enumerate() {
        let text = crate::without_chords(s.text);
        let mut sung: Vec<&str> = (text.split('\n').filter(|l| !mark(l)))
            .flat_map(str::split_whitespace)
            .collect();
        if sung.is_empty() {
            sung.push("");
        }
        all.extend(sung.into_iter().map(|w| Word {
            slide,
            label: s.label,
            text: w.to_string(),
        }));
    }
    all
}

/// One row of the edit distance: takes the costs of turning some old words into the first n words of `new`, for
/// every n, to those of one old `word` more. A word of another part is never the same word or a corrected one.
fn step<'a>(row: &mut [usize], word: &Word, new: impl Iterator<Item = &'a Word>) {
    let mut cells = row.iter_mut();
    let Some(none) = cells.next() else {
        return;
    };
    let mut diagonal = *none;
    *none = diagonal.saturating_add(1);
    let mut left = *none;
    for (cell, new) in cells.zip(new) {
        let up = *cell;
        let mut cost = up.min(left).saturating_add(1);
        if word.label == new.label {
            cost = cost.min(diagonal.saturating_add(usize::from(word.text != new.text)));
        }
        *cell = cost;
        left = cost;
        diagonal = up;
    }
}

/// The slides of the item's parts that its arrangement leaves out.
fn aside_of<'a>(item: &'a Item, library: &'a Library) -> Vec<Slide<'a>> {
    let Some(song) = item.song(library) else {
        return Vec::new();
    };
    let mut seen: Vec<_> = item.slides(library).into_iter().map(|s| s.label).collect();
    let mut aside = Vec::new();
    for (at, p) in song.parts.iter().enumerate() {
        let label = Some(p.label);
        if !seen.contains(&label) {
            seen.push(label);
            aside.extend(library.part_slides(song, at, p));
        }
    }
    aside
}

/// Whether the slides are the same as they were, so that there is nothing to look for.
fn unchanged(before: &[Slide], now: &[Slide]) -> bool {
    before.len() == now.len()
        && (before.iter().zip(now))
            .all(|(a, b)| (a.label, a.piece, a.text) == (b.label, b.piece, b.text))
}

/// The words of part `label` the first time it is sung among `slides`.
fn part_words(slides: &[Slide], label: PartLabel) -> Vec<String> {
    let first: Vec<Slide> = (slides.iter().filter(|s| s.label == Some(label)))
        .enumerate()
        .take_while(|(n, s)| s.piece == *n)
        .map(|(_, s)| s.clone())
        .collect();
    words(&first).into_iter().map(|w| w.text).collect()
}

/// What the part called `label` before is called now: a part that got another label and kept all its words is the
/// same part (LIV-09). A label that had those words already is another part.
fn name_now(label: PartLabel, before: &[Slide], now: &[Slide]) -> PartLabel {
    if unchanged(before, now) {
        return label;
    }
    let old = part_words(before, label);
    if part_words(now, label) == old {
        return label;
    }
    (now.iter().filter_map(|s| s.label))
        .find(|&m| part_words(now, m) == old && part_words(before, m) != old)
        .unwrap_or(label)
}

/// The slides of `before` with their parts called as they are `now`. All are looked up among the old labels, so
/// that labels may swap or move up.
fn renamed<'a>(before: Vec<Slide<'a>>, now: &[Slide]) -> Vec<Slide<'a>> {
    let mut names: Vec<(PartLabel, PartLabel)> = Vec::new();
    for label in before.iter().filter_map(|s| s.label) {
        if names.iter().all(|(old, _)| *old != label) {
            names.push((label, name_now(label, &before, now)));
        }
    }
    let mut all = before;
    for s in &mut all {
        if let Some((_, new)) = names.iter().find(|(old, _)| s.label == Some(*old)) {
            s.label = Some(*new);
        }
    }
    all
}

/// Slide `index` of `before` among the slides `now`, found by aligning all their words. `Err` when it is gone,
/// or holds words not sung yet: the slide Go brings, `now.len()` when none.
// ponytail: the time is old words times new words, for a song that changed; narrow to a window if that is felt.
fn found(before: &[Slide], index: usize, now: &[Slide]) -> Result<usize, usize> {
    if unchanged(before, now) {
        return Ok(index);
    }
    let (old, new) = (words(before), words(now));
    let first = old.iter().take_while(|w| w.slide < index).count();
    let end = old.iter().take_while(|w| w.slide <= index).count();
    let live = old.get(first..end).unwrap_or_default();
    if live.is_empty() {
        return Err(0);
    }
    let mut earlier: Vec<usize> = (0..=new.len()).collect();
    for word in old.iter().take(first) {
        step(&mut earlier, word, new.iter());
    }
    let mut sung = earlier.clone();
    for word in live {
        step(&mut sung, word, new.iter());
    }
    let mut rest: Vec<usize> = (0..=new.len()).collect();
    for word in old.iter().skip(end).rev() {
        step(&mut rest, word, new.iter().rev());
    }
    rest.reverse();

    let whole = |n: usize| {
        n.checked_sub(live.len())
            .and_then(|from| new.get(from..n))
            .is_some_and(|there| there.iter().zip(live).all(|(a, b)| a.same(b)))
    };
    let costs: Vec<usize> = (sung.iter().zip(&rest))
        .map(|(a, b)| a.saturating_add(*b))
        .collect();
    let least = costs.iter().copied().min().unwrap_or_default();
    let places = || (0..costs.len()).filter(|n| costs.get(*n) == Some(&least));
    let n = places()
        .find(|n| whole(*n))
        .or_else(|| places().next())
        .unwrap_or_default();

    let cost = |row: &[usize], n: usize| row.get(n).copied().unwrap_or_default();
    let taken_out = cost(&sung, n) == cost(&earlier, n).saturating_add(live.len());
    let at = n.checked_sub(1).and_then(|last| new.get(last));
    match at {
        Some(at) if whole(n) || !taken_out => {
            let q = at.slide;
            let e = new.iter().take_while(|w| w.slide <= q).count();
            if cost(&rest, n) < cost(&rest, e).saturating_add(e.saturating_sub(n)) {
                Err(q)
            } else {
                Ok(q)
            }
        }
        _ => Err(new.get(n).map_or(now.len(), |w| w.slide)),
    }
}

/// The live slide found again in the live service as it is now.
struct Here<'a> {
    service: &'a Service,
    pos: usize,
    item: &'a Item,
    slides: Vec<Slide<'a>>,
    /// Like `binary_search`: the slide itself, or the gap where it was.
    place: Result<usize, usize>,
    /// The item's slides when the live one went on the air, their parts called as they are now.
    before: Vec<Slide<'a>>,
    /// The part from aside that is live, and which of its slides, likewise.
    aside: Option<(PartLabel, Result<usize, usize>)>,
}

impl Here<'_> {
    /// Slide `piece` of a part from aside, at this place.
    fn aside_at(&self, label: PartLabel, piece: usize) -> LiveSlide {
        let (Ok(at) | Err(at)) = self.place;
        LiveSlide {
            aside: Some(label),
            piece,
            ..LiveSlide::at(&self.item.id, at.min(self.slides.len().saturating_sub(1)))
        }
    }
}

/// The limit of Go's guard in ms, CMDMX's (CUE-68).
const MAX_GUARD: u64 = 2000;

fn no_doubles(service: &Service) -> Result<(), CoreError> {
    // Go would find the first of two items with one id again and again.
    let mut seen = BTreeSet::new();
    match service.items.iter().find(|i| !seen.insert(&i.id)) {
        Some(item) => Err(CoreError::DoubleItem(item.id.clone())),
        None => Ok(()),
    }
}

impl Show {
    pub fn new(mut library: Library, service: Service) -> Result<Show, CoreError> {
        library.breaks.clear();
        no_doubles(&service)?;
        let index = library
            .songs
            .iter()
            .map(|(id, song)| (id.clone(), Entry::new(song)))
            .collect();
        Ok(Show {
            library,
            service,
            go_guard: 150,
            last_go: None,
            last_clear_all: None,
            last_black: None,
            air: Air::default(),
            index: Arc::new(index),
            measured: None,
        })
    }

    /// A show after a start (ENG-08): what was saved, with the screens black until a live command. An error
    /// when the saved place is not in the saved service.
    pub fn restore(library: Library, service: Service, mut air: Air) -> Result<Show, CoreError> {
        let mut show = Show::new(library, service)?;
        let live = air.live.slide.is_some();
        // The black of a start goes on top, once.
        air.live.taken.retain(|t| *t != Taken::Start);
        if live {
            air.live.taken.push(Taken::Start);
        }
        show.air = air;
        show.here(&show.air)?;
        if let Some(off) = &show.air.off {
            show.here(off)?;
        }
        Ok(show)
    }

    /// Takes the black of a start away and changes nothing else: an output still shows the saved place (ENG-06).
    pub fn keep(&mut self) {
        self.air.live.taken.retain(|t| *t != Taken::Start);
    }

    /// Whether *Restore* has something to bring back (LIV-07).
    pub fn can_restore(&self) -> bool {
        !self.air.live.taken.is_empty()
    }

    fn clear(&mut self, all: bool) {
        let live = &self.air.live;
        if live.slide.is_none() || live.after_start() {
            return;
        }
        match live.taken.last() {
            // F1 after F1 is *Restore*.
            Some(Taken::All) if all => self.bring_back(),
            _ if all && !live.taken.contains(&Taken::All) => {
                // F2 before it and F1 are one clear.
                self.air.live.taken.retain(|t| *t != Taken::Slide);
                self.air.live.taken.push(Taken::All);
            }
            _ if !all && !live.cleared() => self.air.live.taken.push(Taken::Slide),
            _ => {}
        }
    }

    /// The last thing taken away comes back, and the black of a start goes with it (LIV-07).
    fn bring_back(&mut self) {
        self.air.live.taken.pop();
        self.keep();
    }

    /// What the screens draw from, for saving.
    pub fn air(&self) -> &Air {
        &self.air
    }

    /// The open service, as it is edited.
    pub fn service(&self) -> &Service {
        &self.service
    }

    /// The title of an item of the open service.
    pub fn title<'a>(&'a self, item: &'a Item) -> &'a str {
        item.title(self.song_of(item))
    }

    /// The names of the screens of the live look: empty before the first live command.
    pub fn screens(&self) -> impl Iterator<Item = &str> {
        self.air.screens()
    }

    /// OUT-13: every screen name of every look of the library, each once, by name.
    pub fn screen_names(&self) -> Vec<&str> {
        let names: BTreeSet<&str> = self
            .library
            .looks
            .values()
            .flat_map(|look| look.screens.keys().map(String::as_str))
            .collect();
        names.into_iter().collect()
    }

    /// The id of the look on the screens while a slide is live; else the one the next live command brings.
    pub fn look(&self) -> &str {
        if self.air.live.slide.is_some() {
            &self.air.look.id
        } else {
            self.look_for(&self.service)
        }
    }

    /// The look chosen for `service` when the library still has it, else the service's own.
    fn look_for<'a>(&'a self, service: &'a Service) -> &'a str {
        match &self.air.chosen {
            Some(c)
                if c.services.contains(&service.id) && self.library.looks.contains_key(&c.look) =>
            {
                &c.look
            }
            _ if self.library.looks.contains_key(&service.look) => &service.look,
            // LAY-09: no look, or one the library lacks, starts with Service.
            _ if self.library.looks.contains_key("service") => "service",
            _ => &service.look,
        }
    }

    /// The library as it is edited.
    pub fn library(&self) -> &Library {
        &self.library
    }

    /// Every layout of the library, by id.
    pub fn layouts(&self) -> impl Iterator<Item = &Layout> {
        self.library.layouts.values()
    }

    /// Whether the editor's *Save* would take this song (SNG-01): it has a title and was not removed. An id the
    /// library never had is a new song's (SNG-15).
    pub fn check_song(&self, song: &Song) -> Result<(), CoreError> {
        if song.title.trim().is_empty() {
            return Err(CoreError::NoTitle);
        }
        if self.library.gone.contains(&song.id) {
            return Err(CoreError::SongGone);
        }
        Ok(())
    }

    /// The title of a library song that a new song's title is already (SNG-15), by its title or another one, as
    /// the search folds them. `None` for a song of the library. Only the title is folded: this runs at every key.
    pub fn same_title(&self, song: &Song) -> Option<&str> {
        if self.library.songs.contains_key(&song.id) {
            return None;
        }
        let title = phrase(&song.title);
        if title.is_empty() {
            return None;
        }
        let (id, _) = self.index.iter().find(|(_, e)| e.has_title(&title))?;
        self.library.songs.get(id).map(|s| s.title.as_str())
    }

    /// Saves a song from the editor, in place of the one with its id or as a new one; the air stays (LIV-09).
    pub fn save_song(&mut self, song: Song) -> Result<(), CoreError> {
        self.check_song(&song)?;
        self.apply(0, Command::SetSong(song))
    }

    /// Takes many new songs into the library at once (SNG-18); how many. One whose id is there or was used before
    /// is left out: no song is replaced.
    pub fn add_songs(&mut self, songs: Vec<Prepared>) -> usize {
        let index = Arc::make_mut(&mut self.index);
        let mut added = 0;
        for Prepared { song, entry } in songs {
            if self.library.songs.contains_key(&song.id) || self.library.gone.contains(&song.id) {
                continue;
            }
            index.insert(song.id.clone(), entry);
            self.library.songs.insert(song.id.clone(), song);
            added += 1;
        }
        added
    }

    /// Saves a layout from the editor (LAY-08) when it is whole; the air stays, so the screens change at the next
    /// live command (ENG-02).
    pub fn save_layout(&mut self, layout: Layout) -> Result<(), CoreError> {
        layout.check()?;
        self.library.gone.remove(&layout.id);
        self.library.layouts.insert(layout.id.clone(), layout);
        Ok(())
    }

    /// Removes a layout from the editor (LAY-08) unless a look uses it; an id that is not there changes nothing.
    pub fn delete_layout(&mut self, id: &str) -> Result<(), CoreError> {
        let Some(layout) = self.library.layouts.get(id) else {
            return Ok(());
        };
        let used = self
            .library
            .looks
            .values()
            .find(|look| look.screens.values().any(|s| s.layouts().any(|l| l == id)));
        if let Some(look) = used {
            return Err(CoreError::LayoutInUse {
                layout: layout.name.clone(),
                look: look.name.clone(),
            });
        }
        self.library.layouts.remove(id);
        self.library.gone.insert(id.to_string());
        Ok(())
    }

    /// The looks of the library, by id.
    pub fn looks(&self) -> impl Iterator<Item = &Look> {
        self.library.looks.values()
    }

    pub fn live(&self) -> &LiveState {
        &self.air.live
    }

    pub fn scene(&self, screen: &str) -> Result<Scene, CoreError> {
        self.air.scene(screen)
    }

    /// The slides of an item of the open service as a click on each would put them on the leading screen (UI-08,
    /// LAY-10). Changes nothing.
    pub fn item_scenes(&self, item: &str, slides: &[usize]) -> Vec<Shown> {
        let off = self.off_list().filter(|i| i.id == item);
        let service = match off {
            Some(_) => &self.air.service,
            None => &self.service,
        };
        let Some(it) = off.or_else(|| self.service.item(item)) else {
            return Vec::new();
        };
        let texts: Vec<String> = self
            .slides(it)
            .iter()
            .map(|s| self.shown(it, s.text))
            .collect();
        let air = self.air_for(service.clone(), LiveSlide::at(item, 0));
        shown_of(air, item, &texts, slides)
    }

    /// The same for a song as it is typed, with its `broken` parts, in the order of its text and the look of the open
    /// service (SNG-05, SNG-15). Changes nothing.
    pub fn typed_scenes(&self, song: &Song, parts: &[Vec<Part>], slides: &[usize]) -> Vec<Shown> {
        const ITEM: &str = "typed";
        let mut song = song.clone();
        song.arrangements.clear();
        let item = Item {
            id: ITEM.into(),
            content: Content::Song {
                song: song.id.clone(),
                key: None,
                arrangement: None,
            },
            note: String::new(),
        };
        let service = Service {
            id: ITEM.into(),
            name: String::new(),
            look: String::new(),
            items: vec![item.clone()],
        };
        let mut texts = Vec::new();
        let air = self
            .air_with(
                service,
                LiveSlide::at(ITEM, 0),
                self.look_for(&self.service),
            )
            .map(|mut air| {
                air.library.breaks.insert(song.id.clone(), parts.to_vec());
                air.library.songs.insert(song.id.clone(), song);
                texts = (item.slides(&air.library).iter())
                    .map(|s| crate::without_chords(s.text))
                    .collect();
                air
            });
        shown_of(air, ITEM, &texts, slides)
    }

    /// What the screens will draw from after the next Go (ENG-04), as Go would make it: the guard of LIV-05
    /// does not count. Changes nothing.
    pub fn ahead(&self) -> Result<Air, CoreError> {
        let (service, slide) = self.go(&self.air)?;
        self.air_for(service.clone(), slide)
    }

    /// What Go will bring.
    pub fn next(&self) -> Result<LiveSlide, CoreError> {
        self.go(&self.air).map(|(_, slide)| slide)
    }

    pub fn apply(&mut self, now: u64, command: Command) -> Result<(), CoreError> {
        let is_go = matches!(command, Command::Go);
        let (service, slide) = match command {
            Command::SetSong(song) => {
                Arc::make_mut(&mut self.index).insert(song.id.clone(), Entry::new(&song));
                self.library.breaks.remove(&song.id);
                self.library.songs.insert(song.id.clone(), song);
                return Ok(());
            }
            Command::RemoveSong(id) => {
                Arc::make_mut(&mut self.index).remove(&id);
                self.library.remove_song(&id);
                self.library.breaks.remove(&id);
                return Ok(());
            }
            // The library as it comes (a file, later a sync); the editor's *Save* goes through `save_layout`.
            Command::SetLayout(layout) => {
                self.library.layouts.insert(layout.id.clone(), layout);
                return Ok(());
            }
            Command::RemoveLayout(id) => {
                self.library.layouts.remove(&id);
                return Ok(());
            }
            Command::SetLook(look) => {
                self.library.looks.insert(look.id.clone(), look);
                return Ok(());
            }
            Command::RemoveLook(id) => {
                self.library.looks.remove(&id);
                return Ok(());
            }
            Command::SetService(service) => return self.set_service(service),
            Command::ChooseLook(id) => {
                self.library
                    .looks
                    .get(&id)
                    .ok_or_else(|| CoreError::NoLook(id.clone()))?
                    .check_zones()?;
                let mut services = vec![self.service.id.clone()];
                if self.air.live.slide.is_some() && self.air.service.id != self.service.id {
                    services.push(self.air.service.id.clone());
                }
                // LIV-03: Back from a song off the list may bring a service that is not open any more.
                if let Some(off) = &self.air.off {
                    if off.live.slide.is_some() && !services.contains(&off.service.id) {
                        services.push(off.service.id.clone());
                    }
                }
                let chosen = Chosen { services, look: id };
                let mut air = if let Some(slide) = self.air.live.slide.clone() {
                    // The air keeps its own service and songs: an edit of what is live waits (LIV-09).
                    let service = self.air.service.clone();
                    let mut air = self.air_with(service, slide, &chosen.look)?;
                    air.service = self.air.service.clone();
                    air.live.after = self.air.live.after.clone();
                    for (id, song) in &self.air.library.songs {
                        air.library.songs.insert(id.clone(), song.clone());
                        // Its breaks too, also when it had none.
                        match self.air.library.breaks.get(id) {
                            Some(b) => air.library.breaks.insert(id.clone(), b.clone()),
                            None => air.library.breaks.remove(id),
                        };
                    }
                    air
                } else {
                    self.air.clone()
                };
                // Another look takes away the black of a start and nothing else.
                air.live.taken = self.air.live.taken.clone();
                air.live.taken.retain(|t| *t != Taken::Start);
                air.chosen = Some(chosen);
                self.air = air;
                return Ok(());
            }
            Command::ClearSlide => {
                self.clear(false);
                return Ok(());
            }
            Command::ClearAll => {
                if !within(self.last_clear_all, now, SECOND_PRESS) {
                    self.last_clear_all = Some(now);
                    self.clear(true);
                }
                return Ok(());
            }
            Command::Restore => {
                self.bring_back();
                return Ok(());
            }
            Command::Black(on) => {
                if !within(self.last_black, now, SECOND_PRESS) {
                    self.last_black = Some(now);
                    if !on {
                        self.air.live.taken.retain(|t| *t != Taken::Black);
                    } else if !self.air.live.black() {
                        self.air.live.taken.push(Taken::Black);
                    }
                }
                return Ok(());
            }
            Command::UpdateLive => {
                if let Some(air) = self.updated()? {
                    self.air = air;
                }
                return Ok(());
            }
            Command::AddItem { item, after } => {
                let mut service = self.service.clone();
                let at = place(&service.items, &after)?;
                service.items.insert(at, item);
                return self.set_service(service);
            }
            Command::MoveItem { item, after } => {
                let mut service = self.service.clone();
                let from = service
                    .items
                    .iter()
                    .position(|i| i.id == item)
                    .ok_or(CoreError::NoItem)?;
                if after.as_deref() == Some(item.as_str()) {
                    return Ok(());
                }
                let moved = service.items.remove(from);
                let at = place(&service.items, &after)?;
                service.items.insert(at, moved);
                return self.set_service(service);
            }
            Command::RemoveItem(id) => {
                let mut service = self.service.clone();
                let from = service
                    .items
                    .iter()
                    .position(|i| i.id == id)
                    .ok_or(CoreError::NoItem)?;
                service.items.remove(from);
                return self.set_service(service);
            }
            Command::SetGoGuard(ms) if ms > MAX_GUARD => return Err(CoreError::GoGuard),
            Command::SetGoGuard(ms) => {
                self.go_guard = ms;
                return Ok(());
            }
            Command::Go => {
                if within(self.last_go, now, self.go_guard) {
                    return Ok(());
                }
                self.go(&self.air)?
            }
            Command::Back => self.back(&self.air)?,
            Command::ToPart(label) => self.part(label)?,
            Command::ShowSong(song) => return self.show_song(song),
            Command::ToSlide { item, index } => {
                let (service, item) = match self.off_list().filter(|i| i.id == item) {
                    Some(off) => (&self.air.service, off),
                    None => {
                        let item = self.service.item(&item).ok_or(CoreError::NoItem)?;
                        (&self.service, item)
                    }
                };
                if index >= self.slides(item).len() {
                    return Err(CoreError::NoSlide);
                }
                (service, LiveSlide::at(&item.id, index))
            }
        };
        let service = service.clone();
        self.put_on_air(service, slide)?;
        if is_go {
            self.last_go = Some(now);
        }
        Ok(())
    }

    fn set_service(&mut self, service: Service) -> Result<(), CoreError> {
        no_doubles(&service)?;
        // SVC-03: the live item stays, as the same song or the same kind (what is on may be edited). So does the
        // item of the place a song off the list came over.
        for air in [Some(&self.air), self.air.off.as_deref()]
            .into_iter()
            .flatten()
        {
            let (Some(live), true) = (&air.live.slide, service.id == air.service.id) else {
                continue;
            };
            let same = match (
                air.service.item(&live.item).map(|i| &i.content),
                service.item(&live.item).map(|i| &i.content),
            ) {
                (Some(Content::Song { song: a, .. }), Some(Content::Song { song: b, .. })) => {
                    a == b
                }
                (Some(a), Some(b)) => discriminant(a) == discriminant(b),
                _ => false,
            };
            if !same {
                return Err(CoreError::LiveItem);
            }
        }
        self.service = service;
        Ok(())
    }

    /// The only writer of `air`: only after everything that can fail has gone well.
    fn put_on_air(&mut self, service: Service, slide: LiveSlide) -> Result<(), CoreError> {
        self.air = self.air_for(service, slide)?;
        Ok(())
    }

    /// LIV-03: the first slide of a song of the library, over the place in the service.
    fn show_song(&mut self, song: String) -> Result<(), CoreError> {
        if !self.library.songs.contains_key(&song) {
            return Err(CoreError::NoItem);
        }
        let item = Item {
            id: format!("off-list:{song}"),
            content: Content::Song {
                song,
                key: None,
                arrangement: None,
            },
            note: String::new(),
        };
        if self.slides(&item).is_empty() {
            return Err(CoreError::NoSlides);
        }
        // A second song off the list keeps the place the first came over.
        let off = match &self.air.off {
            Some(off) => off.clone(),
            None if self.air.live.slide.is_some() => {
                let mut air = self.air.clone();
                air.live.taken.clear();
                Box::new(air)
            }
            None => Box::default(),
        };
        let slide = LiveSlide::at(&item.id, 0);
        let service = Service {
            id: OFF.into(),
            name: String::new(),
            look: String::new(),
            items: vec![item],
        };
        let look = self.look().to_string();
        self.air = self.air_over(service, slide, &look, Some(off))?;
        Ok(())
    }

    /// Gives the service of a song off the list the item Go returns to as its second, for the stage's next box, and
    /// says which of its slides that is (LIV-03).
    fn follow(&self, service: &mut Service, off: &Air) -> Option<LiveSlide> {
        service.items.truncate(1);
        let (from, slide) = self.go(off).ok()?;
        service.items.push(from.item(&slide.item)?.clone());
        Some(slide)
    }

    /// The copy the screens would draw from with `slide` live, made without changing anything. A song off the list
    /// keeps the live look.
    fn air_for(&self, service: Service, slide: LiveSlide) -> Result<Air, CoreError> {
        let live = self.look();
        let id = if service.id == OFF && self.library.looks.contains_key(live) {
            live
        } else {
            self.look_for(&service)
        };
        let id = id.to_string();
        self.air_with(service, slide, &id)
    }

    /// Like `air_for`, with the look named.
    fn air_with(&self, service: Service, slide: LiveSlide, id: &str) -> Result<Air, CoreError> {
        let off = self.air.off.clone().filter(|_| service.id == OFF);
        self.air_over(service, slide, id, off)
    }

    /// Like `air_with`, over the air `off`. The choice goes along only when it belongs to this service, or the song
    /// is off the list.
    fn air_over(
        &self,
        mut service: Service,
        slide: LiveSlide,
        id: &str,
        off: Option<Box<Air>>,
    ) -> Result<Air, CoreError> {
        let after = off.as_ref().and_then(|off| self.follow(&mut service, off));
        let chosen = self
            .air
            .chosen
            .clone()
            .filter(|c| off.is_some() || c.services.contains(&service.id));
        let look = self
            .library
            .looks
            .get(id)
            .ok_or_else(|| CoreError::NoLook(id.to_string()))?;
        // Only what the screens need: a library may have 10 000 songs. A layout that is missing stays missing.
        let mut library = Library::default();
        for id in look.screens.values().flat_map(ScreenLook::layouts) {
            if let Some(layout) = self.library.layouts.get(id) {
                library.layouts.insert(id.to_string(), layout.clone());
            }
        }
        self.take_songs(&service, &slide.item, &mut library);
        let look = look.clone();
        // A slide that is brought ends the clears and the black of a start; *Black* stays on (LIV-08).
        let mut taken = self.air.live.taken.clone();
        taken.retain(|t| *t == Taken::Black);
        Ok(Air {
            library,
            service,
            look,
            live: LiveState {
                slide: Some(slide),
                taken,
                after,
            },
            chosen,
            off,
        })
    }

    /// Copies into `library` the songs, with their breaks, that the screens need with a slide of `item` live.
    fn take_songs(&self, service: &Service, item: &str, library: &mut Library) {
        let mut take = |item: &Item| {
            let from = self.library_of(item);
            if let (Content::Song { song: id, .. }, Some(song)) = (&item.content, item.song(from)) {
                library.songs.insert(id.clone(), song.clone());
                if let Some(breaks) = from.breaks.get(id) {
                    library.breaks.insert(id.clone(), breaks.clone());
                }
            }
        };
        if let Some(it) = service.item(item) {
            take(it);
        }
        // The song of the next slide too: the stage shows it, and it outlives a deletion.
        let after = service
            .items
            .iter()
            .skip_while(|i| i.id != item)
            .skip(1)
            .find(|i| !self.slides(i).is_empty());
        if let Some(it) = after {
            take(it);
        }
    }

    /// What *Update live* would put on (LIV-09): the live service and songs as they are now, with the look, its
    /// layouts, what was taken away and the chosen look as they are on. `None` when nothing is live.
    fn updated(&self) -> Result<Option<Air>, CoreError> {
        let Some(mut place) = self.place() else {
            return Ok(None);
        };
        let mut service = self.live_service(&self.air).clone();
        let off = self.air.off.clone();
        let mut after = off.as_ref().and_then(|off| self.follow(&mut service, off));
        let mut library = Library {
            layouts: self.air.library.layouts.clone(),
            ..Library::default()
        };
        self.take_songs(&service, &place.slide.item, &mut library);
        // A song that was not edited keeps its breaks: another layout or language breaks it anew, and waits for Go.
        for (id, song) in &self.air.library.songs {
            if library.songs.get(id) == Some(song) {
                match self.air.library.breaks.get(id) {
                    Some(b) => library.breaks.insert(id.clone(), b.clone()),
                    None => library.breaks.remove(id),
                };
            }
        }
        // What Go returns to is counted in the breaks as they are now: here in those that go on.
        if let Some((slide, item)) = after.as_mut().zip(service.items.get(1)) {
            if let (Content::Song { .. }, None) = (&item.content, slide.aside) {
                let (Ok(at) | Err(at)) =
                    found(&self.slides(item), slide.index, &item.slides(&library));
                slide.index = at;
            }
        }
        let content = |s: &Service, l: &Library| {
            let item = s.item(&place.slide.item)?;
            Some((item.content.clone(), item.song(l).cloned()))
        };
        if content(&service, &library) == content(&self.air.service, &self.air.library) {
            if let Some(slide) = &self.air.live.slide {
                place = Place {
                    slide: slide.clone(),
                    gone: false,
                };
            }
        }
        if place.gone {
            return Err(CoreError::LiveSlideGone);
        }
        Ok(Some(Air {
            library,
            service,
            look: self.air.look.clone(),
            live: LiveState {
                slide: Some(place.slide),
                taken: self.air.live.taken.clone(),
                after,
            },
            chosen: self.air.chosen.clone(),
            off,
        }))
    }

    /// Whether *Update live* has something to say (LIV-09): the live slide is gone, or a screen would look
    /// different with nothing cleared or covered.
    pub fn changed(&self) -> bool {
        let mut new = match self.updated() {
            Ok(Some(air)) => air,
            Ok(None) => return false,
            Err(e) => return e == CoreError::LiveSlideGone,
        };
        let mut old = self.air.clone();
        old.live.taken.clear();
        new.live.taken.clear();
        let differs =
            |screen| matches!((old.scene(screen), new.scene(screen)), (Ok(a), Ok(b)) if a != b);
        let changed = old.screens().any(differs);
        changed
    }

    /// The library with the item's song, and when it is gone there the air: a live song that is deleted is sung to
    /// its end. The song and its breaks come from the same one.
    fn library_of(&self, item: &Item) -> &Library {
        let kept = [
            Some(&self.library),
            Some(&self.air.library),
            self.air.off.as_ref().map(|off| &off.library),
        ];
        (kept.into_iter().flatten())
            .find(|library| item.song(library).is_some())
            .unwrap_or(&self.library)
    }

    fn song_of(&self, item: &Item) -> Option<&Song> {
        item.song(self.library_of(item))
    }

    /// The look and the layout that set the breaks: those of the leading screen, for a song (SNG-06).
    fn breaking(&self) -> (Look, Option<&Layout>) {
        let look = self.library.looks.get(self.look_for(&self.service));
        let look = look.cloned().unwrap_or_default();
        let layout = look
            .leading()
            .and_then(|name| look.screens.get(name))
            .and_then(|screen| match &screen.zone {
                Some(zone) => look.screens.get(&zone.screen),
                None => Some(screen),
            })
            .filter(|screen| screen.layers.contains(&LayerKind::Slide))
            .and_then(|screen| {
                self.library
                    .layouts
                    .get(screen.layout_for(Some(Kind::Song)))
            });
        (look, layout)
    }

    /// The slides of any song, the editor's too, per part (SNG-05, SNG-06). `fits` says whether every text of a layer
    /// fits its box at a size.
    pub fn broken(&self, song: &Song, fits: &mut dyn FnMut(&Layer, f32) -> bool) -> Vec<Vec<Part>> {
        let (look, layout) = self.breaking();
        break_song(song, layout, &look, fits)
    }

    /// Measures the songs of the open service, of the live one and of the place a song off the list came over that
    /// have no breaks yet; all of them anew when the layout or the second language is another one. No screen changes.
    pub fn break_songs(&mut self, fits: &mut dyn FnMut(&Layer, f32) -> bool) {
        let off = self.air.off.iter().flat_map(|off| &off.service.items);
        let ids: BTreeSet<String> = (self.service.items.iter())
            .chain(&self.air.service.items)
            .chain(off)
            .filter_map(|item| match &item.content {
                Content::Song { song, .. } => Some(song.clone()),
                _ => None,
            })
            .collect();
        self.measure(ids, fits);
    }

    /// The same for one song, before it is shown off the list (LIV-03).
    pub fn break_one(&mut self, song: &str, fits: &mut dyn FnMut(&Layer, f32) -> bool) {
        self.measure(BTreeSet::from([song.to_string()]), fits);
    }

    fn measure(&mut self, ids: BTreeSet<String>, fits: &mut dyn FnMut(&Layer, f32) -> bool) {
        let (look, layout) = self.breaking();
        let now = (layout.cloned(), look.second_language.clone());
        if self.measured.as_ref() != Some(&now) {
            self.library.breaks.clear();
            self.measured = Some(now);
        }
        let made: Vec<(String, Vec<Vec<Part>>)> = ids
            .into_iter()
            .filter(|id| !self.library.breaks.contains_key(id))
            .filter_map(|id| {
                let parts = self.broken(self.library.songs.get(&id)?, fits);
                Some((id, parts))
            })
            .collect();
        self.library.breaks.extend(made);
    }

    /// The song's key, as it was typed.
    pub fn key<'a>(&'a self, item: &'a Item) -> Option<&'a str> {
        if let Content::Song { key: Some(key), .. } = &item.content {
            return Some(key);
        }
        self.song_of(item)?.key.as_deref()
    }

    /// The songs of the library by id, for picking one.
    pub fn songs(&self) -> impl Iterator<Item = &Song> {
        self.library.songs.values()
    }

    /// SNG-04: the songs that match `text`, best first; no words give every song by title.
    pub fn search(&self, text: &str) -> Vec<&Song> {
        let query = Query::new(text);
        let mut found: Vec<(u8, &str, &str)> = self
            .index
            .iter()
            .filter_map(|(id, e)| Some((e.rank(&query)?, e.sort(), id.as_str())))
            .collect();
        found.sort_unstable();
        found
            .into_iter()
            .filter_map(|(_, _, id)| self.library.songs.get(id))
            .collect()
    }

    /// The parts of the song that its slides leave out, in the song's order, the first of each label.
    pub fn aside<'a>(&'a self, item: &'a Item) -> Vec<Slide<'a>> {
        aside_of(item, self.library_of(item))
    }

    /// The leading screen of the live look.
    pub fn leading(&self) -> Option<&str> {
        self.air.leading()
    }

    /// The part and the words that are on, from the copy the screens draw from: while an edit waits, not those of
    /// the library (UI-10, LIV-09).
    pub fn words(&self) -> Option<(Option<PartLabel>, String)> {
        let live = self.air.live.slide.as_ref()?;
        let item = self.air.service.item(&live.item)?;
        let slide = match live.aside {
            Some(label) => aside_of(item, &self.air.library)
                .into_iter()
                .filter(|s| s.label == Some(label))
                .nth(live.piece),
            None => item.slides(&self.air.library).into_iter().nth(live.index),
        }?;
        Some((slide.label, self.shown(item, slide.text)))
    }

    /// The slides of an item in the order Go takes them.
    pub fn slides<'a>(&'a self, item: &'a Item) -> Vec<Slide<'a>> {
        item.slides(self.library_of(item))
    }

    /// The text of a slide of the item as the operator sees it: a song's without its chord marks, a slides item's
    /// as typed (SNG-13).
    pub fn shown(&self, item: &Item, text: &str) -> String {
        match item.content {
            Content::Song { .. } => crate::without_chords(text),
            _ => text.to_string(),
        }
    }

    /// The slide of the open service with the most characters, chord marks of a song not counted; the first of
    /// equals, none when no slide has any text (LAY-08).
    pub fn fullest(&self) -> Option<LiveSlide> {
        let mut best = (0, None);
        for item in &self.service.items {
            let song = matches!(item.content, Content::Song { .. });
            for (index, slide) in self.slides(item).iter().enumerate() {
                let n = if song {
                    crate::without_chords(slide.text).chars().count()
                } else {
                    slide.text.chars().count()
                };
                if n > best.0 {
                    best = (n, Some(LiveSlide::at(&item.id, index)));
                }
            }
        }
        best.1
    }

    /// The scene of a layout as it is edited (LAY-08), drawn with the chosen slide of the open service, else the
    /// fullest, else a made-up text. Changes nothing: the layout is not saved and no screen is touched.
    pub fn edited(&self, layout: &Layout, slide: Option<&LiveSlide>) -> Result<Scene, CoreError> {
        let chosen = slide
            .filter(|s| {
                self.service
                    .item(&s.item)
                    .is_some_and(|i| self.slides(i).get(s.index).is_some())
            })
            .cloned()
            .or_else(|| self.fullest());
        // ponytail: the library is cloned per picture; pass a layout lookup into scene() if libraries get large.
        let mut library = self.library.clone();
        library.layouts.insert(layout.id.clone(), layout.clone());
        let mut look = Look {
            second_language: self
                .library
                .looks
                .get(self.look_for(&self.service))
                .map(|l| l.second_language.clone())
                .unwrap_or_default(),
            ..Look::default()
        };
        look.screens
            .insert("edited".into(), ScreenLook::from(layout.id.as_str()));
        let (service, slide) = match chosen {
            Some(slide) => (self.service.clone(), slide),
            None => (
                Service {
                    id: "made-up".into(),
                    name: "Made-up text".into(),
                    look: String::new(),
                    items: vec![Item {
                        id: "made-up".into(),
                        content: Content::Slides {
                            title: "Made-up text".into(),
                            slides: vec![MADE_UP.into()],
                        },
                        note: String::new(),
                    }],
                },
                LiveSlide::at("made-up", 0),
            ),
        };
        let live = LiveState {
            slide: Some(slide),
            taken: Vec::new(),
            after: None,
        };
        scene(&library, &service, &look, &live, "edited")
    }

    /// The service the live slide is in: the open one, unless another was opened since.
    fn live_service<'a>(&'a self, air: &'a Air) -> &'a Service {
        if self.service.id == air.service.id {
            &self.service
        } else {
            &air.service
        }
    }

    /// The song that is on without being in the service (LIV-03).
    pub fn off_list(&self) -> Option<&Item> {
        self.air.off.as_ref()?;
        self.air.service.items.first()
    }

    /// Where the service is: `place`, and while a song is off the list the place it came over (LIV-03).
    pub fn service_place(&self) -> Option<Place> {
        match &self.air.off {
            Some(off) => self.place_in(off),
            None => self.place(),
        }
    }

    /// Where the live slide is now, and whether it is still there (LIV-09).
    pub fn place(&self) -> Option<Place> {
        self.place_in(&self.air)
    }

    fn place_in(&self, air: &Air) -> Option<Place> {
        let slide = air.live.slide.clone()?;
        let Ok(Some(h)) = self.here(air) else {
            return Some(Place { slide, gone: false });
        };
        let (slide, gone) = match h.aside {
            Some((label, p)) => {
                let (Ok(piece) | Err(piece)) = p;
                (h.aside_at(label, piece), p.is_err())
            }
            None => {
                let (Ok(index) | Err(index)) = h.place;
                (LiveSlide { index, ..slide }, h.place.is_err())
            }
        };
        Some(Place { slide, gone })
    }

    /// The item of the live slide, in the live service as it is now.
    pub fn live_item(&self) -> Option<&Item> {
        let slide = self.air.live.slide.as_ref()?;
        self.live_service(&self.air).item(&slide.item)
    }

    /// The live slide in its item as it is now (the song, arrangement or breaks may have changed): a song's found
    /// by its words, a slides item's by its index. `Err` when it is gone: the slide Go brings.
    fn here<'a>(&'a self, air: &'a Air) -> Result<Option<Here<'a>>, CoreError> {
        let Some(live) = &air.live.slide else {
            return Ok(None);
        };
        let service = self.live_service(air);
        let (pos, item) = service
            .items
            .iter()
            .enumerate()
            .find(|(_, i)| i.id == live.item)
            .ok_or(CoreError::NoItem)?;
        let taken = air.service.item(&live.item).ok_or(CoreError::NoItem)?;
        let slides = self.slides(item);
        let before = renamed(taken.slides(&air.library), &slides);
        before.get(live.index).ok_or(CoreError::NoSlide)?;
        let place = match item.content {
            Content::Song { .. } => found(&before, live.index, &slides),
            _ if live.index < slides.len() => Ok(live.index),
            _ => Err(slides.len()),
        };
        let aside = live.aside.map(|label| {
            let mut old = aside_of(taken, &air.library);
            let mut new = self.aside(item);
            let name = name_now(label, &old, &new);
            old.retain(|s| s.label == Some(label));
            old.iter_mut().for_each(|s| s.label = Some(name));
            new.retain(|s| s.label == Some(name));
            (name, found(&old, live.piece, &new))
        });
        Ok(Some(Here {
            service,
            pos,
            item,
            slides,
            place,
            before,
            aside,
        }))
    }

    fn first_slide(&self, service: &Service, from: usize) -> Option<LiveSlide> {
        let item = service
            .items
            .iter()
            .skip(from)
            .find(|i| !self.slides(i).is_empty())?;
        Some(LiveSlide::at(&item.id, 0))
    }

    /// LIV-01
    fn go<'a>(&'a self, air: &'a Air) -> Result<(&'a Service, LiveSlide), CoreError> {
        let here = if air.off.is_some() || self.service.id == air.service.id {
            self.here(air)?
        } else {
            None
        };
        let Some(h) = here else {
            let first = self
                .first_slide(&self.service, 0)
                .ok_or(CoreError::NoSlides)?;
            return Ok((&self.service, first));
        };
        if let Some((label, piece)) = h.aside {
            let next = match piece {
                Ok(p) => p.saturating_add(1),
                Err(p) => p,
            };
            let of_part = self.aside(h.item);
            if of_part
                .iter()
                .any(|s| s.label == Some(label) && s.piece == next)
            {
                return Ok((h.service, h.aside_at(label, next)));
            }
        }
        let index = match h.place {
            Ok(i) => i.saturating_add(1),
            Err(i) => i,
        };
        let slide = if index < h.slides.len() {
            LiveSlide::at(&h.item.id, index)
        } else if let Some(off) = &air.off {
            // LIV-03: after a song off the list, Go goes on in the service.
            return self.go(off);
        } else {
            self.first_slide(h.service, h.pos.saturating_add(1))
                .ok_or(CoreError::LastSlide)?
        };
        Ok((h.service, slide))
    }

    /// LIV-04
    fn back<'a>(&'a self, air: &'a Air) -> Result<(&'a Service, LiveSlide), CoreError> {
        let h = self.here(air)?.ok_or(CoreError::FirstSlide)?;
        if let Some((label, Ok(piece) | Err(piece))) = h.aside {
            if let Some(before) = piece.checked_sub(1) {
                return Ok((h.service, h.aside_at(label, before)));
            }
        }
        let index = match h.place {
            Ok(i) if h.aside.is_some() => Some(i), // what was on before the part from aside
            Ok(i) | Err(i) => i.checked_sub(1),
        };
        let slide = match index {
            Some(index) => LiveSlide::at(&h.item.id, index),
            // LIV-03: before a song off the list is what was on in the service; when that is gone, its Back.
            None if air.off.is_some() => {
                let off = air.off.as_deref().ok_or(CoreError::FirstSlide)?;
                let place = self.place_in(off).ok_or(CoreError::FirstSlide)?;
                if place.gone {
                    return self.back(off);
                }
                return Ok((self.live_service(off), place.slide));
            }
            None => h
                .service
                .items
                .iter()
                .take(h.pos)
                .rev()
                .find_map(|i| {
                    let index = self.slides(i).len().checked_sub(1)?;
                    Some(LiveSlide::at(&i.id, index))
                })
                .ok_or(CoreError::FirstSlide)?,
        };
        Ok((h.service, slide))
    }

    /// LIV-02: from its first slide the live one, else the next one, else the last one before, else from aside.
    fn part(&self, label: PartLabel) -> Result<(&Service, LiveSlide), CoreError> {
        let h = self
            .here(&self.air)?
            .filter(|h| matches!(h.item.content, Content::Song { .. }))
            .ok_or(CoreError::NoSong)?;
        let (Ok(at) | Err(at)) = h.place;
        let is = |s: &Slide| s.label == Some(label) && s.piece == 0;
        let of = |i: &usize| h.slides.get(*i).is_some_and(|s| s.label == Some(label));
        // A slide of the live part, when this is its key. When the live one is gone, where another slide of the
        // same time the part is sung still stands; else at its gap, which may be after the part's last slide.
        let live = match h.place {
            Ok(_) => Some(at).filter(of),
            Err(_) => (self.air.live.slide.as_ref())
                .and_then(|l| Some((l.index, h.before.get(l.index)?)))
                .filter(|(_, was)| was.label == Some(label))
                .and_then(|(index, was)| {
                    let start = index.saturating_sub(was.piece);
                    (h.before.iter().skip(start).enumerate())
                        .take_while(|(n, s)| s.label == Some(label) && s.piece == *n)
                        .find_map(|(n, _)| {
                            found(&h.before, start.saturating_add(n), &h.slides).ok()
                        })
                        .or_else(|| Some(at).filter(of))
                        .or_else(|| at.checked_sub(1).filter(of))
                }),
        };
        let found = live
            .and_then(|i| h.slides.iter().take(i.saturating_add(1)).rposition(is))
            .or_else(|| {
                let mut all = h.slides.iter().enumerate().skip(at);
                all.find(|(_, s)| is(s)).map(|(i, _)| i)
            })
            .or_else(|| h.slides.iter().take(at).rposition(is));
        let aside = match found {
            Some(_) => None,
            None if self
                .song_of(h.item)
                .is_some_and(|s| s.parts.iter().any(|p| p.label == label)) =>
            {
                Some(label)
            }
            None => return Err(CoreError::NoPart(label)),
        };
        let index = found.unwrap_or_else(|| at.min(h.slides.len().saturating_sub(1)));
        Ok((
            h.service,
            LiveSlide {
                item: h.item.id.clone(),
                index,
                aside,
                piece: 0,
            },
        ))
    }
}
