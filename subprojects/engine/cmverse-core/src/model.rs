use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::CoreError;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub songs: BTreeMap<String, Song>,
    pub layouts: BTreeMap<String, Layout>,
    pub looks: BTreeMap<String, Look>,
    /// Ids of what was removed, never used again (SNG-01).
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub gone: BTreeSet<String>,
    /// Song id to the slides of each of its parts, at the part's place in the song (SNG-06). Measured, never stored
    /// with the library.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub breaks: BTreeMap<String, Vec<Vec<Part>>>,
}

impl Library {
    /// The slides of the part at `at` of the song: the part itself while the song has not been broken.
    fn pieces<'a>(&'a self, song: &str, at: usize, part: &'a Part) -> &'a [Part] {
        self.breaks
            .get(song)
            .and_then(|all| all.get(at))
            .filter(|pieces| !pieces.is_empty())
            .map_or(std::slice::from_ref(part), Vec::as_slice)
    }

    /// Those pieces as slides.
    pub(crate) fn part_slides<'a>(
        &'a self,
        song: &'a Song,
        at: usize,
        part: &'a Part,
    ) -> impl Iterator<Item = Slide<'a>> {
        self.pieces(&song.id, at, part)
            .iter()
            .enumerate()
            .map(|(piece, p)| Slide {
                label: Some(p.label),
                text: &p.text,
                piece,
                part: Some(p),
            })
    }

    /// Adds a song; it needs a title and an id that is not there and was never there (SNG-01).
    pub fn add_song(&mut self, song: Song) -> Result<(), CoreError> {
        if song.title.trim().is_empty() {
            return Err(CoreError::NoTitle);
        }
        if self.songs.contains_key(&song.id) || self.gone.contains(&song.id) {
            return Err(CoreError::IdUsed(song.id));
        }
        self.songs.insert(song.id.clone(), song);
        Ok(())
    }

    /// Removes a song and keeps its id as gone; an id that is not there changes nothing.
    pub fn remove_song(&mut self, id: &str) {
        if self.songs.remove(id).is_some() {
            self.gone.insert(id.to_string());
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Song {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other_titles: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub copyright: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ccli: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub language: String,
    /// As it was typed (SNG-01).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tempo: Option<u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub tags: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// The id of the song's default layout.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Part>,
    /// Name to a line of labels as typed ("V1 C V2 C"), so a typo survives saving (SNG-03).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub arrangements: BTreeMap<String, String>,
    /// Language to what stands under a label that has no part: kept until the user takes it away (SNG-02).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kept: BTreeMap<String, Vec<(PartLabel, String)>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub label: PartLabel,
    pub text: String,
    /// Language name to the part's text in that language, line by line (SNG-02).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub translations: BTreeMap<String, String>,
}

/// A kind and a number from 1: V1, C, B2. Kinds: Verse, Chorus, Pre-chorus, Bridge, Tag, Intro, Ending, Other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PartLabel {
    kind: char,
    number: u32,
}

impl PartLabel {
    pub(crate) fn kind(&self) -> char {
        self.kind
    }

    pub(crate) fn number(&self) -> u32 {
        self.number
    }

    /// The same kind with another number.
    pub(crate) fn numbered(self, number: u32) -> PartLabel {
        PartLabel { number, ..self }
    }
}

impl FromStr for PartLabel {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, CoreError> {
        let bad = || CoreError::NotALabel(s.to_string());
        let mut chars = s.chars();
        let kind = chars.next().ok_or_else(bad)?.to_ascii_uppercase();
        if !"VCPBTIEO".contains(kind) {
            return Err(bad());
        }
        let digits = chars.as_str();
        // Digits only: parse alone would also take a plus sign. Too many digits overflow into an error.
        if !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(bad());
        }
        let number = if digits.is_empty() {
            1
        } else {
            digits.parse().map_err(|_| bad())?
        };
        if number == 0 {
            return Err(bad());
        }
        Ok(PartLabel { kind, number })
    }
}

impl fmt::Display for PartLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.number == 1 && self.kind != 'V' {
            write!(f, "{}", self.kind)
        } else {
            write!(f, "{}{}", self.kind, self.number)
        }
    }
}

impl TryFrom<String> for PartLabel {
    type Error = CoreError;
    fn try_from(s: String) -> Result<Self, CoreError> {
        s.parse()
    }
}

impl From<PartLabel> for String {
    fn from(l: PartLabel) -> String {
        l.to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Service {
    pub id: String,
    pub name: String,
    pub look: String,
    pub items: Vec<Item>,
}

impl Service {
    pub(crate) fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    #[serde(flatten)]
    pub content: Content,
    /// The operator's note for whoever reads the stage (SVC-04, LAY-06).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Content {
    Song {
        song: String,
        #[serde(default)]
        arrangement: Option<String>,
        /// The key for this item, before the song's own.
        #[serde(default)]
        key: Option<String>,
    },
    Media {
        title: String,
        file: String,
    },
    Countdown {
        title: String,
        #[serde(default)]
        to: Option<String>,
        #[serde(default)]
        seconds: Option<u64>,
    },
    Blank {
        #[serde(default)]
        title: String,
    },
    Slides {
        title: String,
        slides: Vec<String>,
    },
    /// Only for the list, no slides.
    Heading {
        title: String,
    },
}

/// The kind of an item, for the layout a look gives it (LAY-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Song,
    Slides,
    Media,
    Countdown,
    Blank,
}

/// The layers a screen can show (LAY-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerKind {
    Background,
    Slide,
    Overlay,
    Message,
}

impl Content {
    /// `None` for a heading: it has no slides.
    pub fn kind(&self) -> Option<Kind> {
        match self {
            Content::Song { .. } => Some(Kind::Song),
            Content::Slides { .. } => Some(Kind::Slides),
            Content::Media { .. } => Some(Kind::Media),
            Content::Countdown { .. } => Some(Kind::Countdown),
            Content::Blank { .. } => Some(Kind::Blank),
            Content::Heading { .. } => None,
        }
    }
}

fn all_layers() -> BTreeSet<LayerKind> {
    use LayerKind::*;
    BTreeSet::from([Background, Slide, Overlay, Message])
}

/// What one screen shows in a look: a layout per kind of item and the layers. A plain layout id stands for that
/// layout for every kind and all the layers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "ScreenLookForm")]
pub struct ScreenLook {
    /// For the kinds `kinds` does not name. Empty for a screen that shows a zone.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub layout: String,
    pub kinds: BTreeMap<Kind, String>,
    pub layers: BTreeSet<LayerKind>,
    /// A zone of another screen shown in place of layouts of its own (LAY-07).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<ZoneOf>,
    /// Whether *Black* covers this screen (LIV-08); none: as its layout says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub black: Option<bool>,
}

/// A zone of a screen of the same look.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZoneOf {
    pub screen: String,
    pub zone: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ScreenLookForm {
    Plain(String),
    Zone {
        zone: ZoneOf,
        #[serde(default)]
        black: Option<bool>,
    },
    Full {
        layout: String,
        #[serde(default)]
        kinds: BTreeMap<Kind, String>,
        #[serde(default = "all_layers")]
        layers: BTreeSet<LayerKind>,
        #[serde(default)]
        black: Option<bool>,
    },
}

impl From<ScreenLookForm> for ScreenLook {
    fn from(form: ScreenLookForm) -> ScreenLook {
        match form {
            ScreenLookForm::Plain(layout) => ScreenLook::from(layout),
            ScreenLookForm::Zone { zone, black } => ScreenLook {
                zone: Some(zone),
                black,
                ..ScreenLook::from(String::new())
            },
            ScreenLookForm::Full {
                layout,
                kinds,
                layers,
                black,
            } => ScreenLook {
                layout,
                kinds,
                layers,
                zone: None,
                black,
            },
        }
    }
}

impl From<String> for ScreenLook {
    fn from(layout: String) -> ScreenLook {
        ScreenLook {
            layout,
            kinds: BTreeMap::new(),
            layers: all_layers(),
            zone: None,
            black: None,
        }
    }
}

impl From<&str> for ScreenLook {
    fn from(layout: &str) -> ScreenLook {
        ScreenLook::from(layout.to_string())
    }
}

impl ScreenLook {
    /// The layout for an item of this kind.
    pub fn layout_for(&self, kind: Option<Kind>) -> &str {
        kind.and_then(|k| self.kinds.get(&k))
            .unwrap_or(&self.layout)
    }

    /// Every layout this screen can use.
    pub fn layouts(&self) -> impl Iterator<Item = &str> {
        std::iter::once(&self.layout)
            .chain(self.kinds.values())
            .map(String::as_str)
            .filter(|l| !l.is_empty())
    }
}

impl Look {
    /// The named leading screen when the look has it, else the first by name (SNG-06).
    pub(crate) fn leading(&self) -> Option<&str> {
        let named = self.leading.as_deref();
        named
            .and_then(|n| self.screens.get_key_value(n))
            .or_else(|| self.screens.first_key_value())
            .map(|(name, _)| name.as_str())
    }

    /// Whether *Black* covers `screen` (LIV-08): its own tick; else a zone screen as the screen it shows; else it
    /// does unless its layout is a stage layout. A missing layout counts as covered.
    pub(crate) fn covered(&self, screen: &str, library: &Library) -> bool {
        let Some(own) = self.screens.get(screen) else {
            return true;
        };
        // One step only: a zone of a zone has no layout.
        let shown = match (own.black, &own.zone) {
            (None, Some(zone)) => self.screens.get(&zone.screen),
            _ => Some(own),
        };
        shown.is_none_or(|s| {
            s.black.unwrap_or_else(|| {
                !library
                    .layouts
                    .get(&s.layout)
                    .is_some_and(|layout| layout.stage)
            })
        })
    }

    /// A screen that shows a zone must name another screen of this look, one that has layouts of its own (LAY-07).
    pub fn check_zones(&self) -> Result<(), CoreError> {
        for (screen, look) in &self.screens {
            if let Some(zone) = &look.zone {
                self.check_zone(screen, zone)?;
            }
        }
        Ok(())
    }

    /// The check of `check_zones` for one screen and its zone.
    pub fn check_zone(&self, screen: &str, zone: &ZoneOf) -> Result<(), CoreError> {
        let of = || zone.screen.clone();
        match self.screens.get(&zone.screen) {
            None => Err(CoreError::ZoneOfMissing {
                screen: screen.to_string(),
                of: of(),
            }),
            Some(other) if other.zone.is_some() => Err(CoreError::ZoneOfZone {
                screen: screen.to_string(),
                of: of(),
            }),
            Some(_) => Ok(()),
        }
    }
}

/// Screen to what it shows.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Look {
    pub id: String,
    pub name: String,
    /// The leading screen, normally the room (SNG-06).
    #[serde(default)]
    pub leading: Option<String>,
    /// The language the look shows as the second; empty: the first translation a part has (LAY-04).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub second_language: String,
    pub screens: BTreeMap<String, ScreenLook>,
}

/// Which languages a slide box shows (LAY-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Languages {
    #[default]
    First,
    Second,
    LineByLine,
    UnderEachOther,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub id: String,
    pub name: String,
    /// Canvas units.
    pub width: f32,
    pub height: f32,
    /// The part of the width and of the height that text keeps free at every edge (EBU R 95).
    #[serde(default = "default_safe")]
    pub safe: f32,
    /// Drawn in this order, the last one on top.
    pub boxes: Vec<LayoutBox>,
    /// Named rectangles in canvas units, the names unique; a box may be placed against one (LAY-07).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zones: Vec<Zone>,
    /// A stage layout: its boxes may not overlap (LAY-06, LAY-08).
    #[serde(default, skip_serializing_if = "is_false")]
    pub stage: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

impl Layout {
    /// What *Save* refuses (LAY-08): a size out of range, a zone without a name, two of one name or outside the
    /// canvas, and on a stage layout two boxes that share area.
    pub fn check(&self) -> Result<(), CoreError> {
        let layout = || self.name.clone();
        if !(16.0..=16384.0).contains(&self.width) || !(16.0..=16384.0).contains(&self.height) {
            return Err(CoreError::LayoutSize { layout: layout() });
        }
        if self.zones.iter().any(|z| z.name.trim().is_empty()) {
            return Err(CoreError::NoZoneName(layout()));
        }
        for (i, z) in self.zones.iter().enumerate() {
            if self.zones.iter().skip(i + 1).any(|o| o.name == z.name) {
                return Err(CoreError::DoubleZone {
                    layout: layout(),
                    zone: z.name.clone(),
                });
            }
        }
        for z in &self.zones {
            let inside = z.x >= 0.0
                && z.y >= 0.0
                && z.w > 0.0
                && z.h > 0.0
                && z.x + z.w <= self.width
                && z.y + z.h <= self.height;
            if !inside {
                return Err(CoreError::ZoneOutside {
                    layout: layout(),
                    zone: z.name.clone(),
                });
            }
        }
        if self.stage {
            // On the canvas: (x, y, x + w, y + h), from the zone's corner when the layout has the zone.
            let rects: Vec<_> = self
                .boxes
                .iter()
                .map(|b| {
                    let (ox, oy) = b
                        .zone
                        .as_ref()
                        .and_then(|n| self.zones.iter().find(|z| &z.name == n))
                        .map_or((0.0, 0.0), |z| (z.x, z.y));
                    (b.x + ox, b.y + oy, b.x + ox + b.w, b.y + oy + b.h)
                })
                .collect();
            for (i, a) in rects.iter().enumerate() {
                for (j, b) in rects.iter().enumerate().skip(i + 1) {
                    if a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3 {
                        return Err(CoreError::StageOverlap {
                            layout: layout(),
                            a: i + 1,
                            b: j + 1,
                        });
                    }
                }
            }
        }
        Ok(())
    }
}

/// A named rectangle of a layout, in canvas units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub(crate) fn default_safe() -> f32 {
    0.05
}

/// Red, green, blue and alpha, not premultiplied.
pub type Color = [u8; 4];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayoutBox {
    /// Place and size in canvas units.
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub content: BoxContent,
    /// 0 to 1, for the box as a whole.
    #[serde(default = "one")]
    pub opacity: f32,
    /// Corner radius in canvas units, for a shape and a plate.
    #[serde(default)]
    pub radius: f32,
    #[serde(default)]
    pub style: TextStyle,
    #[serde(default)]
    pub languages: Languages,
    /// The type of the second language; none: the box's `style`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second: Option<TextStyle>,
    /// The type of the chords of a song; none: the box shows no chords. Its `size` is the chords' part of the text's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chords: Option<TextStyle>,
    /// The zone this box's place is counted from; none, or a zone the layout lacks: the canvas's corner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
}

pub(crate) fn one() -> f32 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoxContent {
    Slide,
    Title,
    /// Text typed into the layout.
    Text(String),
    Shape(Color),
    /// The slide after the live one, as Go would bring it (LAY-06).
    NextSlide,
    /// The title of the next slide's item, when it is another item (LAY-06).
    NextTitle,
    /// The label of the live part (LAY-06).
    Part,
    /// The labels of the live item's slides in Go order, the live place marked (LAY-06).
    Arrangement,
    /// The note of the live item (LAY-06).
    Note,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerticalAlign {
    Top,
    Middle,
    Bottom,
}

/// Line spacing, letter spacing, outline width, shadow and plate margin are parts of the size, so that they shrink with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextStyle {
    /// A font family of the computer; empty is the app's own.
    pub font: String,
    pub weight: u16,
    /// Canvas units.
    pub size: f32,
    /// Canvas units; 0 is no limit.
    pub smallest: f32,
    pub fill_box: bool,
    pub same_size: bool,
    pub line_spacing: f32,
    pub letter_spacing: f32,
    pub capitals: bool,
    pub color: Color,
    pub align: Align,
    pub vertical: VerticalAlign,
    pub outline: Option<Outline>,
    pub shadow: Option<Shadow>,
    pub plate: Option<Plate>,
}

impl Default for TextStyle {
    fn default() -> Self {
        TextStyle {
            font: String::new(),
            weight: 700,
            size: 80.0,
            smallest: 0.0,
            fill_box: false,
            same_size: false,
            line_spacing: 1.2,
            letter_spacing: 0.0,
            capitals: false,
            color: [255; 4],
            align: Align::Center,
            vertical: VerticalAlign::Middle,
            outline: None,
            shadow: None,
            plate: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Outline {
    /// A part of the size.
    pub width: f32,
    pub color: Color,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shadow {
    /// Offset and blur, parts of the size.
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub color: Color,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plate {
    /// One plate behind each line instead of one behind the block.
    #[serde(default)]
    pub per_line: bool,
    /// A part of the size.
    pub margin: f32,
    pub color: Color,
}

/// One thing the room can show, not stored.
#[derive(Debug, Clone)]
pub struct Slide<'a> {
    /// The part it comes from; `None` for a slide of a slides item.
    pub label: Option<PartLabel>,
    pub text: &'a str,
    /// Its place among the slides of its part, 0 the first.
    pub piece: usize,
    /// Those of a song: the piece of the part, for its translations.
    pub part: Option<&'a Part>,
}

impl Item {
    /// What the item is called: the song's title for a song (empty when the library lacks it).
    pub(crate) fn title<'a>(&'a self, song: Option<&'a Song>) -> &'a str {
        match &self.content {
            Content::Song { .. } => song.map(|s| s.title.as_str()).unwrap_or_default(),
            Content::Slides { title, .. }
            | Content::Heading { title }
            | Content::Media { title, .. }
            | Content::Countdown { title, .. }
            | Content::Blank { title } => title,
        }
    }

    /// The song of a song item, when the library has it.
    pub(crate) fn song<'a>(&self, library: &'a Library) -> Option<&'a Song> {
        match &self.content {
            Content::Song { song, .. } => library.songs.get(song),
            _ => None,
        }
    }

    /// Its slides; `library` is the one that holds its song and the song's breaks.
    pub(crate) fn slides<'a>(&'a self, library: &'a Library) -> Vec<Slide<'a>> {
        let plain = |text| Slide {
            label: None,
            text,
            piece: 0,
            part: None,
        };
        match (&self.content, self.song(library)) {
            (Content::Slides { slides, .. }, _) => slides.iter().map(|t| plain(t)).collect(),
            (Content::Song { arrangement, .. }, Some(song)) => {
                // A name that is gone becomes Standard.
                let line = arrangement
                    .as_ref()
                    .and_then(|name| song.arrangements.get(name))
                    .or_else(|| song.arrangements.get("Standard"));
                let in_order: Vec<Slide> = line
                    .map(String::as_str)
                    .unwrap_or_default()
                    .split_whitespace()
                    .filter_map(|word| word.parse::<PartLabel>().ok())
                    .filter_map(|label| {
                        song.parts
                            .iter()
                            .enumerate()
                            .find(|(_, p)| p.label == label)
                    })
                    .flat_map(|(at, p)| library.part_slides(song, at, p))
                    .collect();
                if in_order.is_empty() {
                    song.parts
                        .iter()
                        .enumerate()
                        .flat_map(|(at, p)| library.part_slides(song, at, p))
                        .collect()
                } else {
                    in_order
                }
            }
            (Content::Blank { .. }, _) => vec![plain("")],
            _ => Vec::new(),
        }
    }
}
