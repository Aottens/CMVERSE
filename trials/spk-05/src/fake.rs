// A stand-in for the daemon: a cmverse-core Show plus what the core does not have yet (clear, cover, search).
use cmverse_core::{Command, Content, Item, Library, Look, Part, PartLabel, Service, Show, Song};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

const LAYERS: [&str; 4] = ["slide", "background", "overlay", "message"];
const TOTAL_SONGS: usize = 5200;

#[derive(Deserialize)]
struct Raw {
    name: String,
    songs: Vec<RawSong>,
    items: Vec<RawItem>,
}
#[derive(Deserialize)]
struct RawSong {
    id: String,
    title: String,
    author: String,
    key: String,
    arrangement: String,
    parts: Vec<(String, String)>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct RawItem {
    heading: Option<String>,
    kind: String,
    song: Option<String>,
    title: String,
    detail: String,
    bg: String,
    signals: u32,
    slides: Vec<String>,
}

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Cmd {
    Go,
    Back,
    ToSlide {
        item: String,
        index: usize,
    },
    ToPart {
        label: String,
    },
    Clear {
        layer: String,
    },
    Restore,
    Cover {
        what: String,
    },
    AddSong {
        song: String,
        before: Option<String>,
    },
    MoveItem {
        item: String,
        before: Option<String>,
    },
}

#[derive(Serialize, Clone)]
pub struct SongRow {
    pub id: String,
    pub title: String,
    pub author: String,
    pub key: String,
}

struct Entry {
    row: SongRow,
    title_lc: String,
    text_lc: String,
    parts: Vec<(PartLabel, String)>,
    arrangement: String,
    generated: bool,
}

struct Meta {
    kind: String,
    detail: String,
    signals: u32,
    bg: String,
}

#[derive(Serialize, Clone)]
pub struct SlideV {
    label: Option<String>,
    text: String,
}
#[derive(Serialize, Clone)]
pub struct ItemV {
    pub id: String,
    kind: String,
    pub title: String,
    key: Option<String>,
    detail: String,
    signals: u32,
    background: String,
    slides: Vec<SlideV>,
    parts: Vec<String>,
}
#[derive(Serialize, Clone)]
pub struct Pos {
    item: String,
    index: usize,
    aside: Option<String>,
    title: String,
    label: Option<String>,
    text: String,
}
#[derive(Serialize, Clone)]
pub struct View {
    revision: u64,
    service: String,
    pub items: Vec<ItemV>,
    live: Option<Pos>,
    next: Option<Pos>,
    cleared: Vec<&'static str>,
    cover: Option<String>,
    can_restore: bool,
    pub background: Option<String>,
}

// What a clear, Black or Logo took away, for Restore; the last one is at the end.
enum Taken {
    Layers(Vec<&'static str>),
    Cover(Option<String>), // the cover that was there before
}

pub struct Fake {
    show: Show,
    service: Service,
    songs: Vec<Entry>,
    by_id: HashMap<String, usize>,
    meta: HashMap<String, Meta>,
    revision: u64,
    cleared: Vec<&'static str>,
    cover: Option<String>,
    taken: Vec<Taken>,
    added: u32,
}

impl Entry {
    fn new(
        id: String,
        title: String,
        author: String,
        key: String,
        arrangement: String,
        parts: Vec<(PartLabel, String)>,
        generated: bool,
    ) -> Entry {
        let text = parts
            .iter()
            .map(|p| p.1.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        Entry {
            title_lc: title.to_lowercase(),
            text_lc: text.to_lowercase(),
            row: SongRow {
                id,
                title,
                author,
                key,
            },
            parts,
            arrangement,
            generated,
        }
    }

    // The slides of the arrangement; a song without a usable arrangement shows all its parts.
    fn slides(&self) -> Vec<(Option<String>, String)> {
        let mut list: Vec<_> = self
            .arrangement
            .split_whitespace()
            .filter_map(|w| w.parse::<PartLabel>().ok())
            .filter_map(|l| self.parts.iter().find(|p| p.0 == l))
            .collect();
        if list.is_empty() {
            list = self.parts.iter().collect();
        }
        list.into_iter()
            .map(|(l, t)| (Some(l.to_string()), t.clone()))
            .collect()
    }

    fn core(&self) -> Song {
        Song {
            id: self.row.id.clone(),
            title: self.row.title.clone(),
            parts: self
                .parts
                .iter()
                .map(|(label, text)| Part {
                    label: *label,
                    text: text.clone(),
                })
                .collect(),
            arrangements: BTreeMap::from([("Standard".to_string(), self.arrangement.clone())]),
        }
    }
}

fn pick<'a>(list: &[&'a str], i: usize) -> &'a str {
    list.get(i % list.len().max(1)).copied().unwrap_or("")
}

// Made-up songs, deterministic; 30 x 30 x 3 titles per language, so all are unique.
fn generate(i: usize) -> Entry {
    let nl = i % 2 == 1;
    let k = i / 2;
    let [adj, noun, at, starts, ends]: [&[&str]; 5] = if nl {
        [&NL_ADJ, &NL_NOUN, &NL_AT, &NL_START, &NL_END]
    } else {
        [&EN_ADJ, &EN_NOUN, &EN_AT, &EN_START, &EN_END]
    };
    let title = format!(
        "{} {}{}",
        pick(adj, k),
        pick(noun, k / 30),
        pick(at, k / 900)
    );
    let labels = ["V1", "C", "V2", "B", "T"];
    let n = 4 + i % 2;
    let parts = labels
        .iter()
        .take(n)
        .enumerate()
        .filter_map(|(p, l)| {
            let lines = if *l == "C" { 2 } else { 4 };
            let text = (0..lines)
                .map(|j| {
                    let h = (i as u64 * 7919 + p as u64 * 104_729 + j as u64 * 1_299_709)
                        .wrapping_mul(2_654_435_761)
                        >> 7;
                    format!(
                        "{} {}",
                        pick(starts, h as usize),
                        pick(ends, (h >> 9) as usize)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            Some((l.parse().ok()?, text))
        })
        .collect();
    let arrangement = if n == 5 {
        "V1 C V2 C B C T"
    } else {
        "V1 C V2 C B C"
    };
    let key = pick(&["C", "D", "E", "F", "G", "A", "B♭", "E♭"], i);
    Entry::new(
        format!("g{i}"),
        title,
        "made up for this trial".into(),
        key.into(),
        arrangement.into(),
        parts,
        true,
    )
}

impl Fake {
    pub fn new() -> Result<Fake, String> {
        let raw: Raw =
            serde_json::from_str(include_str!("../service.json")).map_err(|e| e.to_string())?;
        let mut songs = Vec::new();
        for s in raw.songs {
            let parts = s
                .parts
                .iter()
                .map(|(l, t)| {
                    l.parse()
                        .map(|l| (l, t.clone()))
                        .map_err(|e: cmverse_core::CoreError| e.to_string())
                })
                .collect::<Result<_, _>>()?;
            songs.push(Entry::new(
                s.id,
                s.title,
                s.author,
                s.key,
                s.arrangement,
                parts,
                false,
            ));
        }
        for i in 0..TOTAL_SONGS.saturating_sub(songs.len()) {
            songs.push(generate(i));
        }
        let by_id: HashMap<String, usize> = songs
            .iter()
            .enumerate()
            .map(|(i, s)| (s.row.id.clone(), i))
            .collect();
        let mut library = Library::default();
        library.looks.insert(
            "default".into(),
            Look {
                id: "default".into(),
                name: "Default".into(),
                screens: BTreeMap::new(),
            },
        );
        let (mut items, mut meta) = (Vec::new(), HashMap::new());
        for (n, r) in raw.items.into_iter().enumerate() {
            let id = format!("i{}", n + 1);
            let (content, kind) = match (r.heading, r.song) {
                (Some(title), _) => (Content::Heading { title }, "HEAD".to_string()),
                (_, Some(song)) => (
                    Content::Song {
                        song,
                        arrangement: None,
                    },
                    r.kind,
                ),
                _ => (
                    Content::Slides {
                        title: r.title,
                        slides: r.slides,
                    },
                    r.kind,
                ),
            };
            if let Content::Song { song, .. } = &content {
                if let Some(e) = by_id.get(song).and_then(|i| songs.get(*i)) {
                    library.songs.insert(song.clone(), e.core());
                }
            }
            meta.insert(
                id.clone(),
                Meta {
                    kind,
                    detail: r.detail,
                    signals: r.signals,
                    bg: if r.bg.is_empty() {
                        "plain".into()
                    } else {
                        r.bg
                    },
                },
            );
            items.push(Item { id, content });
        }
        let service = Service {
            id: "service".into(),
            name: raw.name,
            look: "default".into(),
            items,
        };
        let show = Show::new(library, service.clone()).map_err(|e| e.to_string())?;
        Ok(Fake {
            show,
            service,
            songs,
            by_id,
            meta,
            revision: 1,
            cleared: vec![],
            cover: None,
            taken: vec![],
            added: 0,
        })
    }

    #[allow(dead_code)] // the tests use it
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn apply(&mut self, now: u64, cmd: Cmd) -> Result<(), String> {
        match cmd {
            Cmd::Go => self.live(now, Command::Go),
            Cmd::Back => self.live(now, Command::Back),
            Cmd::ToSlide { item, index } => self.live(now, Command::ToSlide { item, index }),
            Cmd::ToPart { label } => {
                let label = label.parse::<PartLabel>().map_err(|e| e.to_string())?;
                self.live(now, Command::ToPart(label))
            }
            Cmd::Clear { layer } => self.clear(&layer),
            Cmd::Restore => self.restore(),
            Cmd::Cover { what } => {
                if what != "black" && what != "logo" {
                    return Err("Cover is black or logo.".into());
                }
                if self.cover.as_deref() == Some(&what) {
                    // Switched off by hand: Restore must not bring it back.
                    self.cover = None;
                    self.taken.retain(|t| matches!(t, Taken::Layers(_)));
                } else {
                    self.taken.push(Taken::Cover(self.cover.replace(what)));
                }
                Ok(())
            }
            Cmd::AddSong { song, before } => {
                let e = self
                    .by_id
                    .get(&song)
                    .and_then(|i| self.songs.get(*i))
                    .ok_or("That song is not in the library.")?;
                let core = e.core();
                self.added += 1;
                let id = format!("a{}", self.added);
                self.meta.insert(
                    id.clone(),
                    Meta {
                        kind: "SNG".into(),
                        detail: String::new(),
                        signals: 0,
                        bg: "plain".into(),
                    },
                );
                let item = Item {
                    id,
                    content: Content::Song {
                        song,
                        arrangement: None,
                    },
                };
                self.show
                    .apply(now, Command::SetSong(core))
                    .map_err(|e| e.to_string())?;
                self.edit(now, |items| {
                    let at = place(items, before.as_deref())?;
                    items.insert(at, item);
                    Ok(())
                })
            }
            Cmd::MoveItem { item, before } => self.edit(now, |items| {
                let from = items
                    .iter()
                    .position(|i| i.id == item)
                    .ok_or("That item is not in the service.")?;
                let moved = items.remove(from);
                let at = place(items, before.as_deref())?;
                items.insert(at, moved);
                Ok(())
            }),
        }
    }

    // Edits the item list through the core, so a live item cannot be taken away.
    fn edit(
        &mut self,
        now: u64,
        f: impl FnOnce(&mut Vec<Item>) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut service = self.service.clone();
        f(&mut service.items)?;
        self.show
            .apply(now, Command::SetService(service.clone()))
            .map_err(|e| e.to_string())?;
        self.service = service;
        self.revision += 1;
        Ok(())
    }

    // Go, Back, to slide and to part are the core's. A live command fills the slide and background layers again.
    fn live(&mut self, now: u64, command: Command) -> Result<(), String> {
        let before = self.show.live().clone();
        self.show
            .apply(now, command.clone())
            .map_err(|e| e.to_string())?;
        // A Go inside the guard time is ignored by the core and must not undo a clear.
        if command != Command::Go || *self.show.live() != before {
            self.cleared.retain(|l| *l != "slide" && *l != "background");
            self.taken.retain_mut(|t| match t {
                Taken::Layers(l) => {
                    l.retain(|l| *l != "slide" && *l != "background");
                    !l.is_empty()
                }
                Taken::Cover(_) => true,
            });
        }
        Ok(())
    }

    fn clear(&mut self, layer: &str) -> Result<(), String> {
        if layer == "all" && self.cleared.len() == LAYERS.len() {
            return self.restore();
        }
        if layer != "all" && !LAYERS.contains(&layer) {
            return Err("Unknown layer.".into());
        }
        let gone: Vec<&'static str> = LAYERS
            .into_iter()
            .filter(|l| (layer == "all" || *l == layer) && !self.cleared.contains(l))
            .collect();
        if !gone.is_empty() {
            self.cleared.extend(&gone);
            self.cleared
                .sort_by_key(|l| LAYERS.iter().position(|x| x == l));
            self.taken.push(Taken::Layers(gone));
        }
        Ok(())
    }

    fn restore(&mut self) -> Result<(), String> {
        match self.taken.pop().ok_or("Nothing to restore.")? {
            Taken::Layers(gone) => self.cleared.retain(|l| !gone.contains(l)),
            Taken::Cover(before) => self.cover = before,
        }
        Ok(())
    }

    fn slides(&self, item: &Item) -> Vec<(Option<String>, String)> {
        match &item.content {
            Content::Slides { slides, .. } => slides.iter().map(|t| (None, t.clone())).collect(),
            Content::Heading { .. } => vec![],
            Content::Song { song, .. } => self.entry(song).map(Entry::slides).unwrap_or_default(),
        }
    }

    fn entry(&self, song: &str) -> Option<&Entry> {
        self.by_id.get(song).and_then(|i| self.songs.get(*i))
    }

    fn title(&self, item: &Item) -> String {
        match &item.content {
            Content::Song { song, .. } => self
                .entry(song)
                .map(|e| e.row.title.clone())
                .unwrap_or_default(),
            Content::Slides { title, .. } | Content::Heading { title } => title.clone(),
        }
    }

    fn pos(&self, id: &str, index: usize, aside: Option<String>) -> Option<Pos> {
        let item = self.service.items.iter().find(|i| i.id == id)?;
        let slide = self.slides(item).into_iter().nth(index)?;
        let text = match (&aside, &item.content) {
            (Some(a), Content::Song { song, .. }) => self
                .entry(song)?
                .parts
                .iter()
                .find(|p| p.0.to_string() == *a)?
                .1
                .clone(),
            _ => slide.1,
        };
        Some(Pos {
            item: id.into(),
            index,
            aside,
            title: self.title(item),
            label: slide.0,
            text,
        })
    }

    pub fn view(&self) -> View {
        let items = self
            .service
            .items
            .iter()
            .map(|item| {
                let m = self.meta.get(&item.id);
                let song = match &item.content {
                    Content::Song { song, .. } => self.entry(song),
                    _ => None,
                };
                ItemV {
                    id: item.id.clone(),
                    kind: m.map(|m| m.kind.clone()).unwrap_or_default(),
                    title: self.title(item),
                    key: song.map(|e| e.row.key.clone()),
                    detail: m.map(|m| m.detail.clone()).unwrap_or_default(),
                    signals: m.map_or(0, |m| m.signals),
                    background: m.map_or("plain".into(), |m| m.bg.clone()),
                    slides: self
                        .slides(item)
                        .into_iter()
                        .map(|(label, text)| SlideV { label, text })
                        .collect(),
                    parts: song
                        .map(|e| e.parts.iter().map(|p| p.0.to_string()).collect())
                        .unwrap_or_default(),
                }
            })
            .collect();
        let live = self
            .show
            .live()
            .slide
            .as_ref()
            .and_then(|l| self.pos(&l.item, l.index, l.aside.map(|a| a.to_string())));
        let next = self
            .show
            .next()
            .ok()
            .and_then(|n| self.pos(&n.item, n.index, None));
        let bg = live
            .as_ref()
            .and_then(|l| self.meta.get(&l.item))
            .map_or("plain".to_string(), |m| m.bg.clone());
        View {
            revision: self.revision,
            service: self.service.name.clone(),
            items,
            live,
            next,
            cleared: self.cleared.clone(),
            cover: self.cover.clone(),
            can_restore: !self.taken.is_empty(),
            background: if self.cleared.contains(&"background") {
                None
            } else {
                Some(bg)
            },
        }
    }

    // Every word must occur in the title or the text. The file's songs come first, title matches before text matches.
    pub fn search(&self, q: &str) -> Vec<SongRow> {
        let q = q.to_lowercase();
        let words: Vec<&str> = q.split_whitespace().collect();
        let mut hits: Vec<(u8, &Entry)> = self
            .songs
            .iter()
            .filter_map(|s| {
                let both = words
                    .iter()
                    .all(|w| s.title_lc.contains(w) || s.text_lc.contains(w));
                let title = words.iter().all(|w| s.title_lc.contains(w));
                both.then_some((u8::from(s.generated) * 2 + u8::from(!title), s))
            })
            .collect();
        hits.sort_by_key(|h| h.0);
        hits.into_iter().map(|h| h.1.row.clone()).collect()
    }
}

fn place(items: &[Item], before: Option<&str>) -> Result<usize, String> {
    match before {
        None => Ok(items.len()),
        Some(id) => items
            .iter()
            .position(|i| i.id == id)
            .ok_or_else(|| "That item is not in the service.".to_string()),
    }
}

const EN_ADJ: [&str; 30] = [
    "Quiet", "Golden", "Open", "Gentle", "Distant", "Burning", "Silver", "Hidden", "Faithful",
    "Endless", "Narrow", "Broken", "Rising", "Holy", "Warm", "Wild", "Patient", "Shining",
    "Fragile", "Ancient", "Humble", "Bright", "Heavy", "Sweeter", "Late", "Early", "Shallow",
    "Steady", "Lonely", "Tender",
];
const EN_NOUN: [&str; 30] = [
    "River",
    "Morning",
    "Garden",
    "Window",
    "Bridge",
    "Fire",
    "Valley",
    "Anthem",
    "Table",
    "Mountain",
    "Shore",
    "Candle",
    "Road",
    "Harvest",
    "Doorway",
    "Orchard",
    "Meadow",
    "Echo",
    "Compass",
    "Mercy",
    "Thunder",
    "Blanket",
    "Island",
    "Kingdom",
    "Sparrow",
    "Cathedral",
    "Winter",
    "Summer",
    "Promise",
    "Hymn",
];
const EN_AT: [&str; 3] = ["", " at Dawn", " at Dusk"];
const EN_START: [&str; 12] = [
    "The river brings",
    "Every morning brings",
    "We lift our hands to",
    "Nothing can take",
    "Hold on to",
    "Under the open sky",
    "Through the long night",
    "Somewhere a door opens to",
    "Give thanks for",
    "Walk with us into",
    "All the little",
    "Sing out for",
];
const EN_END: [&str; 12] = [
    "everything we need.",
    "the song of the shore.",
    "a place we can call home.",
    "the weight of the day.",
    "the light that finds us.",
    "what the water knows.",
    "the road ahead of us.",
    "all that we have been.",
    "a quiet kind of grace.",
    "the morning after rain.",
    "the ones who wait.",
    "where the fields are wide.",
];
const NL_ADJ: [&str; 30] = [
    "Stille",
    "Gouden",
    "Open",
    "Zachte",
    "Verre",
    "Brandende",
    "Zilveren",
    "Verborgen",
    "Trouwe",
    "Eindeloze",
    "Smalle",
    "Gebroken",
    "Rijzende",
    "Heilige",
    "Warme",
    "Wilde",
    "Geduldige",
    "Stralende",
    "Breekbare",
    "Oude",
    "Nederige",
    "Heldere",
    "Zware",
    "Zoete",
    "Late",
    "Vroege",
    "Ondiepe",
    "Vaste",
    "Eenzame",
    "Tedere",
];
const NL_NOUN: [&str; 30] = [
    "Rivier",
    "Ochtend",
    "Tuin",
    "Raam",
    "Brug",
    "Vuur",
    "Dal",
    "Lofzang",
    "Tafel",
    "Berg",
    "Kust",
    "Kaars",
    "Weg",
    "Oogst",
    "Deur",
    "Boomgaard",
    "Weide",
    "Galm",
    "Kompas",
    "Genade",
    "Donder",
    "Deken",
    "Eiland",
    "Koninkrijk",
    "Mus",
    "Kathedraal",
    "Vorst",
    "Zomer",
    "Belofte",
    "Psalm",
];
const NL_AT: [&str; 3] = ["", " bij dageraad", " bij avond"];
const NL_START: [&str; 12] = [
    "De rivier draagt",
    "Elke ochtend brengt",
    "Wij heffen onze handen naar",
    "Niets neemt ons",
    "Houd vast aan",
    "Onder de open hemel",
    "Door de lange nacht",
    "Ergens gaat een deur open naar",
    "Dank voor",
    "Loop met ons mee naar",
    "Al die kleine",
    "Zing voor",
];
const NL_END: [&str; 12] = [
    "alles wat we nodig hebben.",
    "het lied van de kust.",
    "een plek om thuis te komen.",
    "het gewicht van de dag.",
    "het licht dat ons vindt.",
    "wat het water weet.",
    "de weg voor ons uit.",
    "alles wat we waren.",
    "een stille soort genade.",
    "de ochtend na de regen.",
    "wie er wacht.",
    "waar de velden wijd zijn.",
];
