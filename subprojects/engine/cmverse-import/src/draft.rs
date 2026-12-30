//! What every reader shares: the parts under their names, the same part taken once, the order that repeats it, chords
//! from a line above, and the limits (SNG-17, SNG-18).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use cmverse_core::{chords, heading, is_chord, Part, PartLabel, Song};

use crate::{Format, Found};

/// The most lines of a song, and so also of its parts and of the order (SNG-18).
pub(crate) const LINE_LIMIT: usize = 2000;

pub(crate) const TOO_LONG: &str = "The song is over 2 000 lines, which is too long.";

/// What the file calls a part.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Name {
    Label(PartLabel),
    /// A verse without a number: the next one.
    Verse,
    /// A name CMVERSE does not know: it becomes *Other*.
    Unknown(String),
}

impl Name {
    /// A name as a heading has it: `Chorus`, `Couplet 2`.
    pub(crate) fn known(name: &str) -> Option<Name> {
        let label = heading(&format!("[{name}]"))?;
        let numbered = name.chars().any(|c| c.is_ascii_digit());
        Some(if !numbered && label.to_string() == "V1" {
            Name::Verse
        } else {
            Name::Label(label)
        })
    }

    /// A known name, or an unknown one.
    pub(crate) fn of(name: &str) -> Name {
        Name::known(name).unwrap_or_else(|| Name::Unknown(name.trim().to_string()))
    }

    fn key(&self) -> String {
        match self {
            Name::Label(l) => format!("l{l}"),
            Name::Verse => "v".into(),
            Name::Unknown(n) => format!("u{}", n.to_lowercase()),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Section {
    pub name: Name,
    pub text: String,
    pub translations: BTreeMap<String, String>,
}

impl Section {
    pub(crate) fn new(name: Name, text: &str) -> Section {
        Section {
            name,
            text: tidy(text),
            translations: BTreeMap::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.text.is_empty() && self.translations.is_empty()
    }
}

/// A part's text: no spaces at the line ends, no blank lines at the ends, never two after each other.
pub(crate) fn tidy(text: &str) -> String {
    let mut out = String::new();
    let mut blank = false;
    for line in text.split('\n').map(str::trim_end) {
        if line.is_empty() {
            blank = !out.is_empty();
            continue;
        }
        if !out.is_empty() {
            out.push_str(if blank { "\n\n" } else { "\n" });
        }
        out.push_str(line);
        blank = false;
    }
    out
}

/// Short sentences for the row, each once.
#[derive(Debug, Default)]
pub(crate) struct Says {
    all: Vec<String>,
    /// What the user has to look at: a guess, a new name, words that are gone.
    look: Vec<String>,
    there: HashSet<String>,
}

impl Says {
    pub(crate) fn say(&mut self, what: impl Into<String>) {
        let what = what.into();
        if self.there.insert(what.clone()) {
            self.all.push(what);
        }
    }

    pub(crate) fn look(&mut self, what: impl Into<String>) {
        let what = what.into();
        if self.there.insert(what.clone()) {
            self.look.push(what);
        }
    }
}

/// A song as a reader collects it.
#[derive(Debug, Default)]
pub(crate) struct Draft {
    pub title: String,
    pub other_titles: Vec<String>,
    pub authors: Vec<String>,
    pub copyright: String,
    pub ccli: String,
    pub language: String,
    pub key: Option<String>,
    pub tempo: Option<u32>,
    pub tags: BTreeSet<String>,
    pub notes: Vec<String>,
    pub sections: Vec<Section>,
    /// The sections as they are sung, by their place; none is each once, as written.
    pub sung: Vec<usize>,
    /// The file states the order: it is kept even when it is as written.
    pub ordered: bool,
    pub kept: BTreeMap<String, Vec<(PartLabel, String)>>,
    pub says: Says,
}

/// Each value once, the empty ones out.
fn once(all: Vec<String>) -> Vec<String> {
    let mut there = HashSet::new();
    all.into_iter()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty() && there.insert(v.clone()))
        .collect()
}

/// The labels given out so far.
#[derive(Default)]
struct Labels {
    used: HashSet<String>,
    claimed: HashSet<String>,
    next: HashMap<char, u32>,
}

impl Labels {
    /// The first number of this kind that no part has or asks for.
    fn free(&mut self, kind: char) -> Option<PartLabel> {
        let next = self.next.entry(kind).or_insert(1);
        loop {
            let label: PartLabel = format!("{kind}{next}").parse().ok()?;
            *next = next.checked_add(1)?;
            let text = label.to_string();
            if !self.used.contains(&text) && !self.claimed.contains(&text) {
                return Some(label);
            }
        }
    }

    fn give(&mut self, name: &Name, says: &mut Says) -> Option<PartLabel> {
        let label = match name {
            Name::Label(l) if !self.used.contains(&l.to_string()) => *l,
            Name::Label(l) => {
                let free = self.free(l.to_string().chars().next()?)?;
                says.look(format!(
                    "Two parts are called {l} with other words: one of them is now {free}."
                ));
                free
            }
            Name::Verse => self.free('V')?,
            Name::Unknown(name) => {
                let free = self.free('O')?;
                says.look(format!("Part “{name}” is now {free}."));
                free
            }
        };
        self.used.insert(label.to_string());
        Some(label)
    }
}

impl Draft {
    /// A section that is sung where it is written.
    pub(crate) fn add(&mut self, section: Section) {
        self.sung.push(self.sections.len());
        self.sections.push(section);
    }

    /// The label each section gets; an empty one has that of the part it asks for again.
    pub(crate) fn labels(&self, says: &mut Says) -> Vec<Option<PartLabel>> {
        let mut labels = Labels::default();
        let mut with_words: HashMap<String, usize> = HashMap::new();
        for (i, s) in self.sections.iter().enumerate() {
            if s.is_empty() {
                continue;
            }
            with_words.entry(s.name.key()).or_insert(i);
            if let Name::Label(l) = s.name {
                labels.claimed.insert(l.to_string());
            }
        }
        let mut of: Vec<Option<PartLabel>> = vec![None; self.sections.len()];
        let mut seen: HashMap<(String, &str, &BTreeMap<String, String>), PartLabel> =
            HashMap::new();
        for (s, of) in self.sections.iter().zip(&mut of) {
            if s.is_empty() {
                continue;
            }
            let key = (s.name.key(), s.text.as_str(), &s.translations);
            if let Some(label) = seen.get(&key) {
                *of = Some(*label);
                continue;
            }
            let Some(label) = labels.give(&s.name, says) else {
                continue;
            };
            seen.insert(key, label);
            *of = Some(label);
        }
        // A heading without words asks for the part of that name again.
        for (i, s) in self.sections.iter().enumerate() {
            if !s.is_empty() {
                continue;
            }
            let again = with_words.get(&s.name.key());
            let label = again.and_then(|a| of.get(*a).copied().flatten());
            match (label, &s.name) {
                (Some(label), _) => {
                    if let Some(of) = of.get_mut(i) {
                        *of = Some(label);
                    }
                }
                (None, Name::Label(l)) => {
                    says.look(format!("Part {l} has no words and is left out."))
                }
                (None, Name::Verse) => {}
                (None, Name::Unknown(n)) => {
                    says.look(format!("Part “{n}” has no words and is left out."))
                }
            }
        }
        of
    }

    /// The parts the sections make, and the parts as they are sung.
    fn parts(&mut self) -> (Vec<Part>, Vec<PartLabel>) {
        let mut says = std::mem::take(&mut self.says);
        let of = self.labels(&mut says);
        self.says = says;
        let mut parts: Vec<Part> = Vec::new();
        let mut made = HashSet::new();
        for (s, label) in self.sections.iter().zip(&of) {
            match label {
                Some(label) if !s.is_empty() && made.insert(label.to_string()) => {
                    parts.push(Part {
                        label: *label,
                        text: s.text.clone(),
                        translations: s.translations.clone(),
                    })
                }
                _ => {}
            }
        }
        let sung = self
            .sung
            .iter()
            .filter_map(|i| of.get(*i).copied().flatten())
            .collect();
        (parts, sung)
    }

    /// The song, whole or not at all. `name` is the file's, for a title that is missing.
    pub(crate) fn finish(mut self, format: Format, name: &str) -> Result<Found, String> {
        let lines = |text: &str| text.lines().count().max(1);
        let mut own = 0;
        let mut others: BTreeMap<&str, usize> = BTreeMap::new();
        for s in &self.sections {
            own += lines(&s.text);
            for (language, text) in &s.translations {
                *others.entry(language).or_default() += lines(text);
            }
        }
        for (language, kept) in &self.kept {
            *others.entry(language).or_default() += kept.iter().map(|k| lines(&k.1)).sum::<usize>();
        }
        if own > LINE_LIMIT
            || others.values().any(|n| *n > LINE_LIMIT)
            || self.sung.len() > LINE_LIMIT
            || self.notes.iter().map(|n| lines(n)).sum::<usize>() > LINE_LIMIT
        {
            return Err(TOO_LONG.into());
        }
        let (parts, sung) = self.parts();
        if parts.is_empty() {
            return Err("There are no words in it.".into());
        }
        let mut arrangements = BTreeMap::new();
        let as_written = sung.iter().eq(parts.iter().map(|p| &p.label));
        if !sung.is_empty() && (self.ordered || !as_written) {
            let line: Vec<String> = sung.iter().map(PartLabel::to_string).collect();
            arrangements.insert("Standard".to_string(), line.join(" "));
        }
        let mut title = self.title.trim().to_string();
        if title.is_empty() {
            title = file_title(name).to_string();
        }
        if title.is_empty() {
            let mut all = parts.iter().flat_map(|p| p.text.lines());
            let words = all.find_map(|l| {
                let plain = chords(l).0.trim().to_string();
                (!plain.is_empty()).then_some(plain)
            });
            title = words.unwrap_or_else(|| "Untitled".into());
        }
        let song = Song {
            id: String::new(),
            title,
            other_titles: once(self.other_titles),
            authors: once(self.authors),
            copyright: self.copyright.trim().to_string(),
            ccli: self.ccli.trim().to_string(),
            language: self.language,
            key: self.key,
            tempo: self.tempo,
            tags: self.tags,
            notes: self.notes.join("\n"),
            layout: None,
            parts,
            arrangements,
            kept: self.kept,
        };
        Ok(Found {
            song,
            format,
            says: self.says.all,
            look: self.says.look,
        })
    }

    pub(crate) fn tag(&mut self, tag: &str) {
        if !tag.trim().is_empty() {
            self.tags.insert(tag.trim().to_string());
        }
    }

    /// Text for people that a song has no other place for.
    pub(crate) fn note(&mut self, note: impl Into<String>, say: &str) {
        let note = note.into();
        if !note.trim().is_empty() {
            self.notes.push(note);
            self.says.say(say);
        }
    }
}

/// What stands after the last dot of a file's name, a bare name without its folder.
///
/// OpenSong's files are called as the song is, so a title's dot (`Mt. Zion`, `Psalm 119.1`) starts no ending: what has
/// a space in it, or is only digits (also: nothing), is none.
pub fn ending(name: &str) -> Option<&str> {
    let (stem, ending) = name.rsplit_once('.')?;
    let none =
        stem.is_empty() || ending.contains(' ') || ending.chars().all(|c| c.is_ascii_digit());
    (!none).then_some(ending)
}

/// The file's name without its folder and its ending.
fn file_title(name: &str) -> &str {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    ending(name)
        .and_then(|e| name.strip_suffix(e)?.strip_suffix('.'))
        .unwrap_or(name)
        .trim()
}

/// Each word of a line with the column, in characters, where it begins.
fn columns(line: &str) -> Vec<(usize, String)> {
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut inside = false;
    for (at, c) in line.chars().enumerate() {
        if c.is_whitespace() {
            inside = false;
        } else if inside {
            if let Some((_, word)) = found.last_mut() {
                word.push(c);
            }
        } else {
            found.push((at, c.to_string()));
            inside = true;
        }
    }
    found
}

/// Whether a line holds chords and nothing that is sung.
pub(crate) fn chords_only(line: &str) -> bool {
    let mut any = false;
    let all = line.split_whitespace().all(|w| {
        let chord = is_chord(w);
        any |= chord;
        chord
            || matches!(
                w,
                "|" | "-" | "/" | "%" | "N.C." | "x2" | "x3" | "x4" | "(x2)"
            )
    });
    all && any
}

/// The words with the chords of the line above them put in at their columns.
pub(crate) fn place(above: &str, words: &str) -> String {
    let mut out = String::new();
    let mut letters = words.chars();
    let mut at = 0;
    for (column, chord) in columns(above) {
        while at < column {
            out.push(letters.next().unwrap_or(' '));
            at += 1;
        }
        out.push('[');
        out.extend(chord.chars().filter(|c| !matches!(c, '[' | ']')));
        out.push(']');
    }
    out.extend(letters);
    out
}

/// A line of chords with no words under it: `[G] [C]`, which is never sung.
pub(crate) fn alone(above: &str) -> String {
    let all: Vec<String> = columns(above).iter().map(|c| place(&c.1, "")).collect();
    all.join(" ")
}
