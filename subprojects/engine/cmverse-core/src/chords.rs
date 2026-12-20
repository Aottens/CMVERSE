//! Chords in a song's text (SNG-13): `[G]` stands before the letter it belongs to.

use serde::{Deserialize, Serialize};

/// A chord (or remark) and its place in the text without chords, in bytes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chord {
    pub at: usize,
    pub name: String,
}

/// The text without its chords, and the chords: what stands between `[` and the next `]` on one line.
pub fn chords(text: &str) -> (String, Vec<Chord>) {
    let (mut out, mut found) = (String::new(), Vec::new());
    for (n, line) in text.split('\n').enumerate() {
        if n > 0 {
            out.push('\n');
        }
        let mut rest = line;
        while let Some((before, after)) = rest.split_once('[') {
            let Some((name, tail)) = after.split_once(']') else {
                break;
            };
            out.push_str(before);
            found.push(Chord {
                at: out.len(),
                name: name.strip_prefix('*').unwrap_or(name).to_string(),
            });
            rest = tail;
        }
        out.push_str(rest);
    }
    (out, found)
}

/// The text for a box that does not ask for chords: a doubled space one, a line of chords only left out.
pub fn without_chords(text: &str) -> String {
    let lines: Vec<String> = text
        .split('\n')
        .filter_map(|line| {
            let (mut plain, found) = chords(line);
            if found.is_empty() {
                return Some(line.to_string());
            }
            for c in found.iter().rev() {
                let b = plain.as_bytes();
                if c.at > 0 && b.get(c.at - 1) == Some(&b' ') && b.get(c.at) == Some(&b' ') {
                    plain.remove(c.at);
                }
            }
            (!plain.trim().is_empty()).then_some(plain)
        })
        .collect();
    lines.join("\n")
}
