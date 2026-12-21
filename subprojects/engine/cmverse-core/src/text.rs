//! A song as one text and back (SNG-05): a line `[Verse 1]` or `V1:` starts a part. Chords such as `[G]` stay text.

use crate::{Part, PartLabel, Song};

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

impl Song {
    /// The parts as one text: a heading line, then the part's text; a blank line between parts.
    pub fn text(&self) -> String {
        let parts: Vec<String> = self
            .parts
            .iter()
            .map(|p| {
                let name = NAMES
                    .iter()
                    .find(|n| n.0 == p.label.kind())
                    .map_or("Other", |n| n.1);
                let number = p.label.number();
                let head = if number == 1 && p.label.kind() != 'V' {
                    format!("[{name}]")
                } else {
                    format!("[{name} {number}]")
                };
                if p.text.is_empty() {
                    head
                } else {
                    format!("{head}\n{}", p.text)
                }
            })
            .collect();
        parts.join("\n\n")
    }

    /// Replaces the parts by what the text holds. A part keeps the translations of the old part with its label.
    pub fn set_text(&mut self, text: &str) {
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
        let old = std::mem::take(&mut self.parts);
        self.parts = found
            .into_iter()
            .map(|(label, lines)| {
                let blank = |l: &&str| l.trim().is_empty();
                let start = lines.iter().position(|l| !blank(l)).unwrap_or(lines.len());
                let end = lines
                    .iter()
                    .rposition(|l| !blank(l))
                    .map_or(start, |i| i + 1);
                let text = lines.get(start..end).unwrap_or_default().join("\n");
                let translations = old
                    .iter()
                    .find(|p| p.label == label)
                    .map(|p| p.translations.clone())
                    .unwrap_or_default();
                Part {
                    label,
                    text,
                    translations,
                }
            })
            .collect();
    }
}
