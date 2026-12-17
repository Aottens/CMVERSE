use std::collections::BTreeMap;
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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Song {
    pub id: String,
    pub title: String,
    pub parts: Vec<Part>,
    /// Name to a line of labels as typed ("V1 C V2 C"), so a typo survives saving (SNG-03).
    pub arrangements: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub label: PartLabel,
    pub text: String,
}

/// A kind and a number from 1: V1, C, B2. Kinds: Verse, Chorus, Pre-chorus, Bridge, Tag, Intro, Ending, Other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PartLabel {
    kind: char,
    number: u32,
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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Content {
    Song {
        song: String,
        #[serde(default)]
        arrangement: Option<String>,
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

/// Screen to layout.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Look {
    pub id: String,
    pub name: String,
    pub screens: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub id: String,
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub boxes: Vec<LayoutBox>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayoutBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub content: BoxContent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoxContent {
    Slide,
    Title,
}

/// One thing the room can show, not stored.
#[derive(Debug, Clone, Serialize)]
pub struct Slide<'a> {
    /// The part it comes from; `None` for a slide of a slides item.
    pub label: Option<PartLabel>,
    pub text: &'a str,
}

impl Item {
    /// What the item is called: the song's title for a song (empty when the library lacks it).
    pub(crate) fn title<'a>(&'a self, song: Option<&'a Song>) -> &'a str {
        match &self.content {
            Content::Song { .. } => song.map(|s| s.title.as_str()).unwrap_or_default(),
            Content::Slides { title, .. } | Content::Heading { title } => title,
        }
    }

    /// The song of a song item, when the library has it.
    pub(crate) fn song<'a>(&self, library: &'a Library) -> Option<&'a Song> {
        match &self.content {
            Content::Song { song, .. } => library.songs.get(song),
            _ => None,
        }
    }

    pub(crate) fn slides<'a>(&'a self, song: Option<&'a Song>) -> Vec<Slide<'a>> {
        match (&self.content, song) {
            (Content::Slides { slides, .. }, _) => slides
                .iter()
                .map(|text| Slide { label: None, text })
                .collect(),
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
                    .filter_map(|label| song.parts.iter().find(|p| p.label == label))
                    .map(|p| Slide {
                        label: Some(p.label),
                        text: &p.text,
                    })
                    .collect();
                if in_order.is_empty() {
                    song.parts
                        .iter()
                        .map(|p| Slide {
                            label: Some(p.label),
                            text: &p.text,
                        })
                        .collect()
                } else {
                    in_order
                }
            }
            _ => Vec::new(),
        }
    }
}
