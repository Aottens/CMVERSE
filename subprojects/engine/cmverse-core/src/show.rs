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
use crate::search::{Entry, Query};
use crate::{
    scene, Content, CoreError, Item, Kind, Layer, LayerKind, Layout, Library, LiveSlide, LiveState,
    Look, Part, PartLabel, Scene, ScreenLook, Service, Slide, Song,
};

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
}

#[derive(Debug, Clone, PartialEq)]
pub struct Show {
    library: Library,
    service: Service,
    go_guard: u64,
    last_go: Option<u64>,
    air: Air,
    /// The folded songs, by id, for `search` (SNG-04); shared, so a copy of the show stays cheap.
    index: Arc<BTreeMap<String, Entry>>,
    /// The layout and second language the breaks in the library were measured with (SNG-06).
    measured: Option<(Option<Layout>, String)>,
}

/// Where the live slide is in its item as it is now (LIV-09).
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// `index` counts the item's slides as they are now; when `gone`, it is the gap Go goes on from.
    pub slide: LiveSlide,
    /// The slide on the screens is not in the item any more.
    pub gone: bool,
}

/// The sung lines of the one time a part is sung that starts at `start`, each with the number of its slide.
fn sung_lines(slides: &[Slide], start: usize) -> Vec<(usize, String)> {
    let Some(first) = slides.get(start) else {
        return Vec::new();
    };
    let more = (slides.iter().skip(start.saturating_add(1)))
        .take_while(|s| s.label == first.label && s.piece > 0);
    std::iter::once(first)
        .chain(more)
        .flat_map(|s| {
            let text = crate::without_chords(s.text);
            let lines: Vec<(usize, String)> = text
                .split('\n')
                .map(str::trim)
                .filter(|l| !l.is_empty() && !mark(l))
                .map(|l| (s.piece, l.to_string()))
                .collect();
            lines
        })
        .collect()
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

/// Slide `piece` of the part that starts at `first` in the slides `before`, in the same part now, from `start` in
/// `slides`: found by its last sung line, of equal lines the nearest; else by its number. `Err` when it is gone: the
/// slide of the part that Go brings.
fn moved(
    before: &[Slide],
    first: usize,
    piece: usize,
    slides: &[Slide],
    start: usize,
) -> Result<usize, usize> {
    let old = sung_lines(before, first);
    let new = sung_lines(slides, start);
    let found = old.iter().rposition(|l| l.0 == piece).and_then(|last| {
        let line = &old.get(last)?.1;
        let at = (new.iter().enumerate())
            .filter(|(_, l)| &l.1 == line)
            .min_by_key(|(n, _)| n.abs_diff(last))?
            .0;
        Some((last, at))
    });
    let Some((last, at)) = found else {
        let label = slides.get(start).and_then(|s| s.label);
        let count = (slides.iter().skip(start.saturating_add(1)))
            .take_while(|s| s.label == label && s.piece > 0)
            .count()
            .saturating_add(1);
        return if piece < count { Ok(piece) } else { Err(count) };
    };
    let q = new.get(at).map_or(0, |l| l.0);
    let unsung = (new.iter().skip(at.saturating_add(1)))
        .take_while(|l| l.0 == q)
        .any(|l| old.iter().skip(last.saturating_add(1)).any(|o| o.1 == l.1));
    if unsung {
        Err(q)
    } else {
        Ok(q)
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
            air: Air::default(),
            index: Arc::new(index),
            measured: None,
        })
    }

    /// A show after a start (ENG-08): what was saved, with the screens black until a live command. An error
    /// when the saved place is not in the saved service.
    pub fn restore(library: Library, service: Service, mut air: Air) -> Result<Show, CoreError> {
        let mut show = Show::new(library, service)?;
        air.live.black = air.live.slide.is_some();
        show.air = air;
        show.here()?;
        Ok(show)
    }

    /// Takes the black of a start away and changes nothing else: an output still shows the saved place (ENG-06).
    pub fn keep(&mut self) {
        self.air.live.black = false;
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

    /// What the screens will draw from after the next Go (ENG-04), as Go would make it: the guard of LIV-05
    /// does not count. Changes nothing.
    pub fn ahead(&self) -> Result<Air, CoreError> {
        let (service, slide) = self.go()?;
        self.air_for(service.clone(), slide)
    }

    /// What Go will bring.
    pub fn next(&self) -> Result<LiveSlide, CoreError> {
        self.go().map(|(_, slide)| slide)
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
                self.library.songs.remove(&id);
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
                let chosen = Chosen { services, look: id };
                let mut air = if let Some(slide) = self.air.live.slide.clone() {
                    // The air keeps its own service and songs: an edit of what is live waits (LIV-09).
                    let service = self.air.service.clone();
                    let mut air = self.air_with(service, slide, &chosen.look)?;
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
                air.chosen = Some(chosen);
                self.air = air;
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
                // A clock that started again (now before the last Go) does not block Go.
                let since = self.last_go.and_then(|last| now.checked_sub(last));
                if since.is_some_and(|ms| ms < self.go_guard) {
                    return Ok(());
                }
                self.go()?
            }
            Command::Back => self.back()?,
            Command::ToPart(label) => self.part(label)?,
            Command::ToSlide { item, index } => {
                let item = self.service.item(&item).ok_or(CoreError::NoItem)?;
                if index >= self.slides(item).len() {
                    return Err(CoreError::NoSlide);
                }
                (&self.service, LiveSlide::at(&item.id, index))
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
        // SVC-03: the live item stays, as the same song or the same kind (what is on may be edited).
        if let (Some(live), true) = (&self.air.live.slide, service.id == self.air.service.id) {
            let same = match (
                self.air.service.item(&live.item).map(|i| &i.content),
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

    /// The copy the screens would draw from with `slide` live, made without changing anything.
    fn air_for(&self, service: Service, slide: LiveSlide) -> Result<Air, CoreError> {
        let id = self.look_for(&service).to_string();
        self.air_with(service, slide, &id)
    }

    /// Like `air_for`, with the look named. The choice goes along only when it belongs to this service.
    fn air_with(&self, service: Service, slide: LiveSlide, id: &str) -> Result<Air, CoreError> {
        let chosen = self
            .air
            .chosen
            .clone()
            .filter(|c| c.services.contains(&service.id));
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
        let mut take = |item: &Item| {
            let from = self.library_of(item);
            if let (Content::Song { song: id, .. }, Some(song)) = (&item.content, item.song(from)) {
                library.songs.insert(id.clone(), song.clone());
                if let Some(breaks) = from.breaks.get(id) {
                    library.breaks.insert(id.clone(), breaks.clone());
                }
            }
        };
        if let Some(item) = service.item(&slide.item) {
            take(item);
        }
        // The song of the next slide too: the stage shows it, and it outlives a deletion.
        let after = service
            .items
            .iter()
            .skip_while(|i| i.id != slide.item)
            .skip(1)
            .find(|i| !self.slides(i).is_empty());
        if let Some(item) = after {
            take(item);
        }
        let look = look.clone();
        Ok(Air {
            library,
            service,
            look,
            live: LiveState {
                slide: Some(slide),
                black: false,
            },
            chosen,
        })
    }

    /// The library with the item's song, and when it is gone there the air: a live song that is deleted is sung to
    /// its end. The song and its breaks come from the same one.
    fn library_of(&self, item: &Item) -> &Library {
        match item.song(&self.library) {
            Some(_) => &self.library,
            None => &self.air.library,
        }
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

    /// Measures the songs of the open service and of the live one that have no breaks yet; all of them anew when the
    /// layout or the second language is another one. No screen changes.
    pub fn break_songs(&mut self, fits: &mut dyn FnMut(&Layer, f32) -> bool) {
        let (look, layout) = self.breaking();
        let now = (layout.cloned(), look.second_language.clone());
        if self.measured.as_ref() != Some(&now) {
            self.library.breaks.clear();
            self.measured = Some(now);
        }
        let ids: BTreeSet<&String> = self
            .service
            .items
            .iter()
            .chain(&self.air.service.items)
            .filter_map(|item| match &item.content {
                Content::Song { song, .. } => Some(song),
                _ => None,
            })
            .filter(|id| !self.library.breaks.contains_key(*id))
            .collect();
        let made: Vec<(String, Vec<Vec<Part>>)> = ids
            .into_iter()
            .filter_map(|id| {
                let song = self.library.songs.get(id)?;
                Some((id.clone(), self.broken(song, fits)))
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
            black: false,
        };
        scene(&library, &service, &look, &live, "edited")
    }

    /// The service the live slide is in: the open one, unless another was opened since.
    fn live_service(&self) -> &Service {
        if self.service.id == self.air.service.id {
            &self.service
        } else {
            &self.air.service
        }
    }

    /// Where the live slide is now, and whether it is still there (LIV-09).
    pub fn place(&self) -> Option<Place> {
        let slide = self.air.live.slide.clone()?;
        let Ok(Some(h)) = self.here() else {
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
        self.live_service().item(&slide.item)
    }

    /// The live slide in its item as it is now, found by its last sung line in the nth time its label is sung (the
    /// song, arrangement or breaks may have changed), else by its number there. Slides items have no labels, so
    /// there it is the index. `Err` when it is gone: the slide Go brings.
    fn here(&self) -> Result<Option<Here<'_>>, CoreError> {
        let Some(live) = &self.air.live.slide else {
            return Ok(None);
        };
        let service = self.live_service();
        let (pos, item) = service
            .items
            .iter()
            .enumerate()
            .find(|(_, i)| i.id == live.item)
            .ok_or(CoreError::NoItem)?;
        let taken = self.air.service.item(&live.item).ok_or(CoreError::NoItem)?;
        let before = taken.slides(&self.air.library);
        let was = before.get(live.index).ok_or(CoreError::NoSlide)?;
        let (label, piece) = (was.label, was.piece);
        let starts = |s: &Slide| s.label == label && s.piece == 0;
        let nth = before
            .iter()
            .take(live.index.saturating_add(1))
            .filter(|s| starts(s))
            .count()
            .saturating_sub(1);
        let slides = self.slides(item);
        let start = slides
            .iter()
            .enumerate()
            .filter(|(_, s)| starts(s))
            .nth(nth);
        let place = match start {
            Some((start, _)) => {
                let first = live.index.saturating_sub(piece);
                match moved(&before, first, piece, &slides, start) {
                    Ok(q) => Ok(start.saturating_add(q)),
                    Err(q) => Err(start.saturating_add(q)),
                }
            }
            None => Err(live.index.min(slides.len())),
        };
        let aside = live.aside.map(|label| {
            let first = |all: &[Slide]| all.iter().position(|s| s.label == Some(label));
            let old = aside_of(taken, &self.air.library);
            let new = self.aside(item);
            let piece = match (first(&old), first(&new)) {
                (Some(o), Some(n)) => moved(&old, o, live.piece, &new, n),
                _ => Err(0),
            };
            (label, piece)
        });
        Ok(Some(Here {
            service,
            pos,
            item,
            slides,
            place,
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
    fn go(&self) -> Result<(&Service, LiveSlide), CoreError> {
        let here = if self.service.id == self.air.service.id {
            self.here()?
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
        } else {
            self.first_slide(h.service, h.pos.saturating_add(1))
                .ok_or(CoreError::LastSlide)?
        };
        Ok((h.service, slide))
    }

    /// LIV-04
    fn back(&self) -> Result<(&Service, LiveSlide), CoreError> {
        let h = self.here()?.ok_or(CoreError::FirstSlide)?;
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
            .here()?
            .filter(|h| matches!(h.item.content, Content::Song { .. }))
            .ok_or(CoreError::NoSong)?;
        let (Ok(at) | Err(at)) = h.place;
        let is = |s: &Slide| s.label == Some(label) && s.piece == 0;
        let live = h.place.is_ok() && h.slides.get(at).is_some_and(|s| s.label == Some(label));
        let found = (h.slides.iter().take(at.saturating_add(1)))
            .rposition(is)
            .filter(|_| live)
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
