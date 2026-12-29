//! A song as one text and back (SNG-05): a line `[Verse 1]` or `V1:` starts a part. Chords such as `[G]` stay text.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::search::phrase;
use crate::{without_chords, CoreError, Library, Part, PartLabel, Song};

/// A song as the editor has it (SNG-05): every field, its parts as one text and each language as another.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Typed {
    /// Always without parts: they are the text.
    #[serde(flatten)]
    song: Song,
    text: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    translations: BTreeMap<String, String>,
    /// The most parts each label had in the editor since *Save*, the label as it is shown (SNG-02). The engine sends none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    most: BTreeMap<String, usize>,
}

impl Typed {
    /// The song that is typed, and what is wrong with its languages (SNG-02): each with the language, as
    /// `set_translation_text` says it. Parts sent beside the text count for nothing. The song as the library has it tells
    /// whose a translation was. A label with fewer parts than there, or than `most` says, lost one: no kept word moves under it.
    pub fn read(self, library: &Library) -> (Song, Vec<(String, CoreError)>) {
        let mut song = self.song;
        let was = library.songs.get(&song.id);
        song.parts = was.map(|s| s.parts.clone()).unwrap_or_default();
        song.kept = was.map(|s| s.kept.clone()).unwrap_or_default();
        // The editor's empty one is no change: the order of the text either way (SNG-03).
        if song
            .arrangements
            .get(STANDARD)
            .is_some_and(String::is_empty)
        {
            song.arrangements.remove(STANDARD);
        }
        let mut most = self.most;
        for part in &song.parts {
            let had = song.parts.iter().filter(|p| p.label == part.label).count();
            let seen = most.entry(part.label.to_string()).or_default();
            *seen = had.max(*seen);
        }
        song.set_text(&self.text);
        // A language that is no longer sent was taken out.
        let sent = |language: &String| self.translations.contains_key(language);
        song.kept.retain(|l, _| sent(l));
        for part in &mut song.parts {
            part.translations.retain(|l, _| sent(l));
        }
        let mut wrong = Vec::new();
        for (language, text) in &self.translations {
            let found = song.replace_translation(language, text, &most);
            wrong.extend(found.into_iter().map(|e| (language.clone(), e)));
        }
        (song, wrong)
    }
}

/// The arrangement every song has in the editor (SNG-03).
const STANDARD: &str = "Standard";

/// Heading names, English first: the kind letter and the words that mean it (lower case).
const NAMES: [(char, &str, &[&str]); 8] = [
    ('V', "Verse", &["verse", "vers", "couplet"]),
    ('C', "Chorus", &["chorus", "refrein", "refrain"]),
    (
        'P',
        "Pre-chorus",
        &["pre-chorus", "prechorus", "voorrefrein"],
    ),
    ('B', "Bridge", &["bridge", "brug"]),
    ('T', "Tag", &["tag"]),
    ('I', "Intro", &["intro"]),
    ('E', "Ending", &["ending", "outro", "slot", "einde"]),
    ('O', "Other", &["other", "overig", "anders"]),
];

/// The label a line names, if it is a heading: `[Verse 1]`, `[ chorus ]` or `V1:`.
fn heading(line: &str) -> Option<PartLabel> {
    let line = line.trim();
    if let Some(inner) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
        let inner = inner.trim();
        let (name, digits) = inner.split_at(
            inner
                .find(|c: char| c.is_ascii_digit())
                .unwrap_or(inner.len()),
        );
        let name = name.trim().to_lowercase();
        let kind = NAMES.iter().find(|n| n.2.contains(&name.as_str()))?.0;
        let number = if digits.is_empty() {
            1
        } else {
            digits.parse::<u32>().ok()?
        };
        return format!("{kind}{number}").parse().ok();
    }
    line.strip_suffix(':')?.parse().ok()
}

/// What a text holds: each heading's label with its text, blank lines at the ends trimmed.
fn read(text: &str) -> Vec<(PartLabel, String)> {
    let mut found: Vec<(PartLabel, Vec<&str>)> = Vec::new();
    for line in text.lines() {
        if let Some(label) = heading(line) {
            found.push((label, Vec::new()));
        } else if let Some((_, lines)) = found.last_mut() {
            lines.push(line);
        } else if !line.trim().is_empty() {
            if let Ok(label) = "V1".parse() {
                found.push((label, vec![line]));
            }
        }
    }
    found
        .into_iter()
        .map(|(label, lines)| {
            let blank = |l: &&str| l.trim().is_empty();
            let start = lines.iter().position(|l| !blank(l)).unwrap_or(lines.len());
            let end = lines
                .iter()
                .rposition(|l| !blank(l))
                .map_or(start, |i| i + 1);
            (label, lines.get(start..end).unwrap_or_default().join("\n"))
        })
        .collect()
}

/// A label as its heading says it: `Chorus`, `Chorus 2`, `Verse 1`.
fn name(label: PartLabel) -> String {
    let name = NAMES
        .iter()
        .find(|n| n.0 == label.kind())
        .map_or("Other", |n| n.1);
    let number = label.number();
    if number == 1 && label.kind() != 'V' {
        name.to_string()
    } else {
        format!("{name} {number}")
    }
}

/// Whether `later` has words, in any language, that `first` does not have, compared as the search does.
fn other_words(first: &Part, later: &Part) -> bool {
    let other = |first: &str, later: &str| {
        let later = phrase(&without_chords(later));
        !later.is_empty() && later != phrase(&without_chords(first))
    };
    other(&first.text, &later.text)
        || later
            .translations
            .iter()
            .any(|(l, text)| other(first.translations.get(l).map_or("", String::as_str), text))
}

/// Parts as one text: a heading line, then the part's text; a blank line between parts.
fn write<'a>(parts: impl Iterator<Item = (&'a PartLabel, &'a str)>) -> String {
    let parts: Vec<String> = parts
        .map(|(label, text)| {
            let head = format!("[{}]", name(*label));
            if text.is_empty() {
                head
            } else {
                format!("{head}\n{text}")
            }
        })
        .collect();
    parts.join("\n\n")
}

impl Song {
    /// What is wrong with an arrangement line (SNG-03): words that are no label, labels without a part, parts
    /// never sung, then labels in the line that a later part has with other words. Each once; a blank line is the
    /// order of the text. It refuses nothing and changes nothing.
    pub fn check_arrangement(&self, line: &str) -> Vec<CoreError> {
        let mut found = Vec::new();
        let mut named = Vec::new();
        for word in line.split_whitespace() {
            match word.parse::<PartLabel>() {
                Ok(label) if self.parts.iter().any(|p| p.label == label) => named.push(label),
                Ok(label) => {
                    let e = CoreError::NoPart(label);
                    if !found.contains(&e) {
                        found.push(e);
                    }
                }
                Err(e) if !found.contains(&e) => found.push(e),
                Err(_) => {}
            }
        }
        if !line.trim().is_empty() {
            for p in &self.parts {
                let e = CoreError::NeverSung(p.label);
                if !named.contains(&p.label) && !found.contains(&e) {
                    found.push(e);
                }
            }
        }
        // A blank line names nothing, so it gets none of these.
        for (i, first) in self.parts.iter().enumerate() {
            let label = first.label;
            let is_first = !self.parts.iter().take(i).any(|p| p.label == label);
            let differs = self
                .parts
                .iter()
                .skip(i + 1)
                .any(|p| p.label == label && other_words(first, p));
            if !is_first || !named.contains(&label) || !differs {
                continue;
            }
            let taken = |l: PartLabel| {
                self.parts.iter().any(|p| p.label == l)
                    || self.kept.values().flatten().any(|k| k.0 == l)
            };
            let free = (label.number()..=u32::MAX)
                .map(|n| label.numbered(n))
                .find(|l| !taken(*l));
            if let Some(free) = free {
                found.push(CoreError::LaterPart {
                    label,
                    name: name(free),
                    free,
                });
            }
        }
        found
    }

    /// This song as the editor gets it.
    pub fn typed(&self) -> Typed {
        let translations = self.translation_texts();
        let mut song = self.clone();
        song.parts.clear();
        song.kept.clear();
        song.arrangements.entry(STANDARD.to_string()).or_default();
        Typed {
            song,
            text: self.text(),
            translations,
            most: BTreeMap::new(),
        }
    }

    /// The parts as one text: a heading line, then the part's text; a blank line between parts.
    pub fn text(&self) -> String {
        write(self.parts.iter().map(|p| (&p.label, p.text.as_str())))
    }

    /// The same text for one language: each part's translation there, empty when it has none, then what is kept.
    pub fn translation_text(&self, language: &str) -> String {
        let parts = self.parts.iter().map(|p| {
            (
                &p.label,
                p.translations.get(language).map_or("", String::as_str),
            )
        });
        let kept = self.kept.get(language).into_iter().flatten();
        write(parts.chain(kept.map(|(label, text)| (label, text.as_str()))))
    }

    /// The text of every language the song has, in its parts or kept.
    fn translation_texts(&self) -> BTreeMap<String, String> {
        self.parts
            .iter()
            .flat_map(|p| p.translations.keys())
            .chain(self.kept.keys())
            .map(|l| (l.clone(), self.translation_text(l)))
            .collect()
    }

    /// Replaces the parts by what the text holds. Each language is read again as its text was (SNG-02): a part keeps the
    /// translation under its label (the n-th with it takes the n-th's), and one whose label is gone is kept.
    pub fn set_text(&mut self, text: &str) {
        let translations = self.translation_texts();
        self.parts = read(text)
            .into_iter()
            .map(|(label, text)| Part {
                label,
                text,
                translations: BTreeMap::new(),
            })
            .collect();
        self.kept.clear();
        for (language, text) in translations {
            self.set_translation_text(&language, &text);
        }
    }

    /// Sets one language from a text: the text under a label is the translation of the n-th part with it. What is over is
    /// kept, and its label returned, once (SNG-02), unless it is a kept translation that was given the label of a part: that
    /// part's own empty label stands in the text too, so its words come after it. They go to the parts of that label that
    /// miss one, in their order, when there are as many; else nothing tells whose they are. A part taken out leaves words
    /// over as well, but under a label that they had before: those are nobody's.
    pub fn set_translation_text(&mut self, language: &str, text: &str) -> Vec<CoreError> {
        self.replace_translation(language, text, &BTreeMap::new())
    }

    /// `set_translation_text`, where a label with fewer parts than `most` says lost one: its words may be that part's, so
    /// none of them moves.
    fn replace_translation(
        &mut self,
        language: &str,
        text: &str,
        most: &BTreeMap<String, usize>,
    ) -> Vec<CoreError> {
        let typed = read(text);
        let kept = self.kept.remove(language).unwrap_or_default();
        let had: Vec<bool> = self
            .parts
            .iter_mut()
            .map(|p| p.translations.remove(language).is_some())
            .collect();
        // Some kept label stands there fewer times than before: it was made another.
        let changed = kept.iter().any(|(old, _)| {
            let now = typed.iter().filter(|(l, _)| l == old).count();
            let parts = self.parts.iter().filter(|p| p.label == *old).count();
            now < parts + kept.iter().filter(|(l, _)| l == old).count()
        });
        let mut over: Vec<(PartLabel, String)> = Vec::new();
        let mut seen: Vec<PartLabel> = Vec::new();
        for (label, text) in typed {
            let n = seen.iter().filter(|l| **l == label).count();
            seen.push(label);
            match self.parts.iter_mut().filter(|p| p.label == label).nth(n) {
                Some(part) if !text.is_empty() => {
                    part.translations.insert(language.to_string(), text);
                }
                Some(_) => {}
                None => over.push((label, text)),
            }
        }
        let mut placed: Vec<usize> = Vec::new();
        for label in seen {
            let parts = self.parts.iter().filter(|p| p.label == label).count();
            if most.get(&label.to_string()).is_some_and(|m| parts < *m) {
                continue;
            }
            let free: Vec<usize> = (0..)
                .zip(&self.parts)
                .filter(|(_, p)| p.label == label && !p.translations.contains_key(language))
                .map(|(i, _)| i)
                .collect();
            let before: Vec<&String> = kept.iter().filter(|k| k.0 == label).map(|k| &k.1).collect();
            let words = || {
                (0..)
                    .zip(&over)
                    .filter(|(_, o)| o.0 == label && !o.1.is_empty())
            };
            let new: Vec<usize> = words()
                .filter(|(_, o)| !before.contains(&&o.1))
                .map(|(i, _)| i)
                .collect();
            // Those same words were that part's already: the editor keeps its text as it was typed after a save.
            let again = free.iter().all(|i| had.get(*i) == Some(&true));
            if words().count() != before.len() + new.len()
                || new.len() != free.len()
                || !(changed || again)
            {
                continue;
            }
            for (from, to) in new.into_iter().zip(free) {
                if let (Some((_, text)), Some(part)) = (over.get(from), self.parts.get_mut(to)) {
                    part.translations.insert(language.to_string(), text.clone());
                    placed.push(from);
                }
            }
        }
        let mut missing: Vec<CoreError> = Vec::new();
        let mut left = Vec::new();
        for (i, (label, text)) in over.into_iter().enumerate() {
            if placed.contains(&i) {
                continue;
            }
            let error = CoreError::NoPart(label);
            if !missing.contains(&error) {
                missing.push(error);
            }
            if !text.is_empty() {
                left.push((label, text));
            }
        }
        if !left.is_empty() {
            self.kept.insert(language.to_string(), left);
        }
        missing
    }
}
