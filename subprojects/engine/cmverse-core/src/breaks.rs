//! SNG-06: the slides of a song. A part is broken at the user's own marks, a blank line always and a line with only `/`
//! when needed, and otherwise so that each slide fits the slide boxes of a layout. Measuring comes in as a function.

use std::collections::BTreeMap;

use crate::scene::measured;
use crate::{chords, BoxContent, Layer, Layout, Look, Part, Song};

/// Whether every text of a layer fits its box at a size.
type Fits<'a> = dyn FnMut(&Layer, f32) -> bool + 'a;

/// One typed line with the translation lines that go with it, by language.
struct Line<'a> {
    text: &'a str,
    /// Not a line of chords only.
    sung: bool,
    second: BTreeMap<&'a str, Vec<&'a str>>,
}

/// Lines that stay together: a sung line with its lines of chords.
type Unit<'a> = Vec<Line<'a>>;

fn sung(line: &str) -> bool {
    let (plain, found) = chords(line);
    found.is_empty() || !plain.trim().is_empty()
}

pub(crate) fn mark(line: &str) -> bool {
    line.trim() == "/"
}

/// The lines between the blank lines of a text.
fn blocks(text: &str) -> Vec<Vec<&str>> {
    let lines: Vec<&str> = text.split('\n').collect();
    lines
        .split(|l| l.trim().is_empty())
        .filter(|block| block.iter().any(|l| !mark(l)))
        .map(<[&str]>::to_vec)
        .collect()
}

/// Per block the segments between `/` marks, each a list of units.
fn units(text: &str) -> Vec<Vec<Vec<Unit<'_>>>> {
    blocks(text)
        .into_iter()
        .map(|block| {
            let mut segments: Vec<Vec<Unit>> = vec![Vec::new()];
            let mut open = Unit::new();
            for text in block {
                if mark(text) {
                    segments.push(Vec::new());
                    continue;
                }
                let sung = sung(text);
                open.push(Line {
                    text,
                    sung,
                    second: BTreeMap::new(),
                });
                if let Some(segment) = segments.last_mut().filter(|_| sung) {
                    segment.push(std::mem::take(&mut open));
                }
            }
            segments.retain(|s| !s.is_empty());
            // Chords at the end stay with the line before them.
            if !open.is_empty() {
                match segments.last_mut().and_then(|s| s.last_mut()) {
                    Some(unit) => unit.append(&mut open),
                    None => segments.push(vec![open]),
                }
            }
            segments
        })
        .collect()
}

/// Gives each translation line to a sung line, from the top: block by block when both have as many, else over the
/// whole part. What is over goes with the last one.
fn translate<'a>(blocks_of: &mut [Vec<Vec<Unit<'a>>>], language: &'a str, translation: &'a str) {
    let theirs: Vec<Vec<&str>> = blocks(translation)
        .into_iter()
        .map(|b| b.into_iter().filter(|l| !mark(l)).collect())
        .collect();
    let by_block = theirs.len() == blocks_of.len();
    let pair = |block: &mut [Vec<Vec<Unit<'a>>>], lines: Vec<&'a str>| {
        let all = block.iter_mut().flatten().flatten().flatten();
        let mut ours: Vec<&mut Line> = all.collect();
        if ours.iter().any(|l| l.sung) {
            ours.retain(|l| l.sung);
        }
        let last = ours.len().saturating_sub(1);
        for (i, line) in lines.into_iter().enumerate() {
            if let Some(our) = ours.get_mut(i.min(last)) {
                our.second.entry(language).or_default().push(line);
            }
        }
    };
    if by_block {
        for (block, lines) in blocks_of.chunks_mut(1).zip(theirs) {
            pair(block, lines);
        }
    } else {
        pair(blocks_of, theirs.into_iter().flatten().collect());
    }
}

/// The slide of these lines.
fn slide(part: &Part, lines: &[&Line]) -> Part {
    let text: Vec<&str> = lines.iter().map(|l| l.text).collect();
    let mut translations: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (language, second) in lines.iter().flat_map(|l| &l.second) {
        let all = translations.entry(language.to_string()).or_default();
        all.extend(second);
    }
    Part {
        label: part.label,
        text: text.join("\n"),
        translations: translations
            .into_iter()
            .map(|(language, lines)| (language, lines.join("\n")))
            .collect(),
    }
}

fn joined(part: &Part, units: &[Unit]) -> Part {
    slide(part, &units.iter().flatten().collect::<Vec<_>>())
}

/// The words of a line: split at the spaces outside its chord marks.
fn words(line: &str) -> Vec<&str> {
    let mut inside = false;
    let mut start = 0;
    let mut all = Vec::new();
    for (i, c) in line.char_indices() {
        match c {
            '[' => inside = line.get(i..).is_some_and(|rest| rest.contains(']')),
            ']' => inside = false,
            ' ' if !inside => {
                all.extend(line.get(start..i));
                start = i.saturating_add(1);
            }
            _ => {}
        }
    }
    all.extend(line.get(start..));
    all.retain(|w| !w.is_empty());
    all
}

/// The words over `k` lines as evenly as they go, the first ones larger.
fn deal(words: &[&str], k: usize) -> Vec<String> {
    let mut rest = words.iter();
    (0..k)
        .map(|i| {
            let n = words.len() / k + usize::from(i < words.len() % k);
            let some: Vec<&str> = rest.by_ref().take(n).copied().collect();
            some.join(" ")
        })
        .collect()
}

/// One unit that does not fit, broken between the words of its sung line; as it is when that line is one word.
fn between_words(part: &Part, unit: &Unit, fits: &mut dyn FnMut(&Part) -> bool) -> Vec<Part> {
    let whole = slide(part, &unit.iter().collect::<Vec<_>>());
    let Some(at) = unit.iter().position(|l| l.sung) else {
        return vec![whole];
    };
    let line = unit.get(at).map_or(Vec::new(), |l| words(l.text));
    for k in 2..=line.len() {
        let mut made: Vec<Part> = deal(&line, k)
            .into_iter()
            .map(|text| Part {
                label: part.label,
                text,
                translations: BTreeMap::new(),
            })
            .collect();
        // The chords' lines stay above the first words and under the last.
        if let Some(first) = made.first_mut() {
            for chords in unit.iter().take(at).rev() {
                first.text = format!("{}\n{}", chords.text, first.text);
            }
        }
        if let Some(last) = made.last_mut() {
            for chords in unit.iter().skip(at.saturating_add(1)) {
                last.text = format!("{}\n{}", last.text, chords.text);
            }
        }
        for (language, text) in &whole.translations {
            let all: Vec<&str> = text.split_whitespace().collect();
            for (slide, text) in made.iter_mut().zip(deal(&all, k)) {
                if !text.is_empty() {
                    slide.translations.insert(language.clone(), text);
                }
            }
        }
        if k == line.len() || made.iter().all(&mut *fits) {
            return made;
        }
    }
    vec![whole]
}

/// Units that stand between marks, in the fewest slides that fit and of those the most even.
fn share(part: &Part, units: &[Unit], fits: &mut dyn FnMut(&Part) -> bool) -> Vec<Part> {
    let n = units.len();
    let whole = joined(part, units);
    if fits(&whole) {
        return vec![whole];
    }
    // From each unit on: the slides, the sum of the squares of their units, and where the first slide ends.
    let mut best = vec![(0usize, 0usize, n); n.saturating_add(1)];
    for start in (0..n).rev() {
        let mut found: Option<(usize, usize, usize)> = None;
        for end in start.saturating_add(1)..=n {
            let len = end.saturating_sub(start);
            let these = units.get(start..end).unwrap_or_default();
            if len > 1 && !fits(&joined(part, these)) {
                break;
            }
            let (count, squares, _) = best.get(end).copied().unwrap_or_default();
            let next = (count.saturating_add(1), squares + len * len, end);
            // On a tie the longer first slide.
            if found.is_none_or(|f| (next.0, next.1) <= (f.0, f.1)) {
                found = Some(next);
            }
        }
        if let (Some(at), Some(found)) = (best.get_mut(start), found) {
            *at = found;
        }
    }
    let mut made = Vec::new();
    let mut start = 0;
    while let Some(&(_, _, end)) = best.get(start).filter(|_| start < n) {
        let these = units.get(start..end).unwrap_or_default();
        match these {
            [unit] if !fits(&joined(part, these)) => {
                made.extend(between_words(part, unit, fits));
            }
            _ => made.push(joined(part, these)),
        }
        start = end;
    }
    made
}

/// The slides of one part.
fn break_part(part: &Part, fits: &mut dyn FnMut(&Part) -> bool) -> Vec<Part> {
    let mut all = units(&part.text);
    for (language, translation) in &part.translations {
        translate(&mut all, language, translation);
    }
    let mut made = Vec::new();
    for segments in all {
        let mut open: Vec<Unit> = Vec::new();
        for mut segment in segments {
            if !open.is_empty() {
                let lines = open.iter().chain(&segment).flatten().collect::<Vec<_>>();
                if !fits(&slide(part, &lines)) {
                    made.extend(share(part, &open, fits));
                    open.clear();
                }
            }
            open.append(&mut segment);
        }
        made.extend(share(part, &open, fits));
    }
    if made.is_empty() {
        made.push(Part {
            text: String::new(),
            ..part.clone()
        });
    }
    made
}

/// The text with a short letter for every line, to see how many typed lines a box holds.
fn short(text: &str) -> String {
    let lines: Vec<&str> = text
        .split('\n')
        .map(|l| match l {
            "" => "",
            _ if !chords(l).1.is_empty() => "[x]x",
            _ => "x",
        })
        .collect();
    lines.join("\n")
}

/// Whether the piece fits every slide box of the layout: by its number of typed lines at the box's size, and with its
/// text no smaller than the box's smallest.
fn fits_boxes(layout: &Layout, look: &Look, song: &Song, piece: &Part, fits: &mut Fits) -> bool {
    let lines = piece.text.split('\n').filter(|l| sung(l)).count();
    layout
        .boxes
        .iter()
        .filter(|b| b.content == BoxContent::Slide)
        .all(|b| {
            let layer = measured(layout, b, look, song, piece);
            if layer.boxes.iter().all(|b| b.text.trim().is_empty()) {
                return true;
            }
            let style = &b.style;
            if !style.fill_box && lines > 1 {
                let mut typed = layer.clone();
                for b in &mut typed.boxes {
                    b.text = short(&b.text);
                    if let Some(second) = &mut b.second {
                        second.text = short(&second.text);
                    }
                }
                if !fits(&typed, style.size) {
                    return false;
                }
            }
            if style.smallest > 0.0 {
                // A size that was set below the smallest is as it was asked for.
                let asked = if style.fill_box { f32::MAX } else { style.size };
                return fits(&layer, style.smallest.min(asked));
            }
            true
        })
}

/// The slides of each part of the song, at the part's place. Without a layout only the user's blank lines break.
pub(crate) fn break_song(
    song: &Song,
    layout: Option<&Layout>,
    look: &Look,
    fits: &mut Fits,
) -> Vec<Vec<Part>> {
    let mut fits = |piece: &Part| layout.is_none_or(|l| fits_boxes(l, look, song, piece, fits));
    song.parts
        .iter()
        .map(|part| break_part(part, &mut fits))
        .collect()
}
