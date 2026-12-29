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

const SHARPS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
const FLATS: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
];
/// The names in C and A minor.
const USUAL: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
];

/// A note at the start of `s`: its pitch from C, how its accidental was typed, and what follows.
fn note(s: &str) -> Option<(usize, i8, &str)> {
    let mut chars = s.chars();
    let natural = match chars.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = chars.as_str();
    let (typed, rest) = if let Some(r) = rest.strip_prefix(['#', '♯']) {
        (1, r)
    } else if let Some(r) = rest.strip_prefix(['b', '♭']) {
        (-1, r)
    } else {
        (0, rest)
    };
    let pitch = match typed {
        1 => natural + 1,
        -1 => natural + 11,
        _ => natural,
    };
    Some((pitch % 12, typed, rest))
}

/// A key as the pitch of its relative major, and how its root was typed.
fn read_key(key: &str) -> Option<(usize, i8)> {
    let mut chars = key.trim().chars();
    let root = chars.next()?.to_ascii_uppercase();
    let key = format!("{root}{}", chars.as_str());
    let (pitch, typed, mode) = note(&key)?;
    let is = |words: [&str; 2], mode: &str| words.iter().any(|w| mode.eq_ignore_ascii_case(w));
    let minor = match mode.trim() {
        "" | "M" => false,
        "m" => true,
        m if is(["major", "maj"], m) => false,
        m if is(["minor", "min"], m) => true,
        _ => return None,
    };
    Some(((pitch + if minor { 3 } else { 0 }) % 12, typed))
}

/// What a chord may hold between its root and its bass.
const WORDS: [&str; 18] = [
    "maj", "min", "dim", "aug", "sus", "add", "omit", "no", "alt", "m", "M", "+", "-", "°", "º",
    "ø", "Δ", ",",
];

/// The chord `name` with its root and bass `by` semitones up, spelled from `names`; none when it is no chord.
fn moved_chord(name: &str, by: usize, names: &[&str; 12]) -> Option<String> {
    let spell = |pitch: usize| names.get((pitch + by) % 12).copied();
    let (mut out, mut rest) = match note(name) {
        Some((pitch, _, rest)) => (spell(pitch)?.to_string(), rest),
        None if name.starts_with('/') => (String::new(), name),
        None => return None,
    };
    while !rest.is_empty() {
        if let Some((pitch, _, "")) = rest.strip_prefix('/').and_then(note) {
            out.push('/');
            out.push_str(spell(pitch)?);
            break;
        }
        // An accidental or a slash counts only directly before a digit.
        let before_digit = rest
            .strip_prefix(['#', 'b', '♯', '♭', '/'])
            .filter(|r| r.starts_with(|c: char| c.is_ascii_digit()));
        let after = before_digit
            .or_else(|| WORDS.iter().find_map(|w| rest.strip_prefix(w)))
            .or_else(|| rest.strip_prefix(|c: char| c.is_ascii_digit() || c == '(' || c == ')'))?;
        out.push_str(rest.strip_suffix(after)?);
        rest = after;
    }
    // A slash alone is no bass.
    (!out.is_empty()).then_some(out)
}

/// Whether `name`, as it stands between brackets or above the words, reads as a chord. No chord is longer than 32 bytes.
pub fn is_chord(name: &str) -> bool {
    name.len() <= 32 && moved_chord(name, 0, &SHARPS).is_some()
}

/// The text with its chords moved from the key `from` to the key `to` (SNG-13). As it was when a key is not read or
/// both are the same; what is no chord stays as typed.
pub(crate) fn moved(text: &str, from: &str, to: &str) -> String {
    let (Some((from, _)), Some((to, typed))) = (read_key(from), read_key(to)) else {
        return text.to_string();
    };
    let by = (to + 12 - from) % 12;
    if by == 0 {
        return text.to_string();
    }
    let names = match (to, typed) {
        (0, _) => &USUAL,
        (6, _) | (_, 1) => &SHARPS,
        (_, -1) => &FLATS,
        (2 | 4 | 7 | 9 | 11, _) => &SHARPS,
        _ => &FLATS,
    };
    let lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            let mut out = String::new();
            let mut rest = line;
            while let Some((before, after)) = rest.split_once('[') {
                let Some((name, tail)) = after.split_once(']') else {
                    break;
                };
                let new = moved_chord(name, by, names);
                out.push_str(before);
                out.push('[');
                out.push_str(new.as_deref().unwrap_or(name));
                out.push(']');
                rest = tail;
            }
            out.push_str(rest);
            out
        })
        .collect();
    lines.join("\n")
}
