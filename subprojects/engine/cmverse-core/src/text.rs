//! A song as one text and back (SNG-05): a line `[Verse 1]` or `V1:` starts a part. Chords such as `[G]` stay text.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{CoreError, Part, PartLabel, Song};

/// A song as the editor has it (SNG-05): every field, its parts as one text and each language as another.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Typed {
    /// Always without parts: they are the text.
    #[serde(flatten)]
    song: Song,
    text: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    translations: BTreeMap<String, String>,
}

impl Typed {
    /// The song that is typed; parts sent beside the text count for nothing.
    pub fn song(self) -> Song {
        self.read().0
    }

    /// The same song, and what is wrong with its languages (SNG-02): each with the language, as `set_translation_text` says it.
    pub fn read(self) -> (Song, Vec<(String, CoreError)>) {
        let mut song = self.song;
        song.parts.clear();
        // The editor's empty one is no change: the order of the text either way (SNG-03).
        if song
            .arrangements
            .get(STANDARD)
            .is_some_and(String::is_empty)
        {
            song.arrangements.remove(STANDARD);
        }
        song.set_text(&self.text);
        let mut wrong = Vec::new();
        for (language, text) in &self.translations {
            let found = song.set_translation_text(language, text);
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

/// Parts as one text: a heading line, then the part's text; a blank line between parts.
fn write<'a>(parts: impl Iterator<Item = (&'a PartLabel, &'a str)>) -> String {
    let parts: Vec<String> = parts
        .map(|(label, text)| {
            let name = NAMES
                .iter()
                .find(|n| n.0 == label.kind())
                .map_or("Other", |n| n.1);
            let number = label.number();
            let head = if number == 1 && label.kind() != 'V' {
                format!("[{name}]")
            } else {
                format!("[{name} {number}]")
            };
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
    /// What is wrong with an arrangement line (SNG-03): words that are no label, labels without a part, then parts
    /// never sung. Each once; a blank line is the order of the text. It refuses nothing and changes nothing.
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
        found
    }

    /// This song as the editor gets it.
    pub fn typed(&self) -> Typed {
        let translations = self
            .parts
            .iter()
            .flat_map(|p| p.translations.keys())
            .map(|l| (l.clone(), self.translation_text(l)))
            .collect();
        let mut song = self.clone();
        song.parts.clear();
        song.arrangements.entry(STANDARD.to_string()).or_default();
        Typed {
            song,
            text: self.text(),
            translations,
        }
    }

    /// The parts as one text: a heading line, then the part's text; a blank line between parts.
    pub fn text(&self) -> String {
        write(self.parts.iter().map(|p| (&p.label, p.text.as_str())))
    }

    /// The same text for one language: each part's translation there, empty when it has none.
    pub fn translation_text(&self, language: &str) -> String {
        write(self.parts.iter().map(|p| {
            (
                &p.label,
                p.translations.get(language).map_or("", String::as_str),
            )
        }))
    }

    /// Replaces the parts by what the text holds. A part keeps the translations of the old part with its label (the n-th with it takes the n-th's).
    pub fn set_text(&mut self, text: &str) {
        let old = std::mem::take(&mut self.parts);
        for (label, text) in read(text) {
            let n = self.parts.iter().filter(|p| p.label == label).count();
            let translations = old
                .iter()
                .filter(|p| p.label == label)
                .nth(n)
                .map(|p| p.translations.clone())
                .unwrap_or_default();
            self.parts.push(Part {
                label,
                text,
                translations,
            });
        }
    }

    /// Sets one language from a text: the text under a label is the translation of the n-th part with it.
    /// A label the song lacks is returned, once, and its text is dropped.
    pub fn set_translation_text(&mut self, language: &str, text: &str) -> Vec<CoreError> {
        for part in &mut self.parts {
            part.translations.remove(language);
        }
        let mut missing: Vec<CoreError> = Vec::new();
        let mut seen: Vec<PartLabel> = Vec::new();
        for (label, text) in read(text) {
            let n = seen.iter().filter(|l| **l == label).count();
            seen.push(label);
            match self.parts.iter_mut().filter(|p| p.label == label).nth(n) {
                Some(part) => {
                    if !text.is_empty() {
                        part.translations.insert(language.to_string(), text);
                    }
                }
                None => {
                    let error = CoreError::NoPart(label);
                    if !missing.contains(&error) {
                        missing.push(error);
                    }
                }
            }
        }
        missing
    }
}
