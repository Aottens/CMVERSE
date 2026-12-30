//! Plain text (SNG-17): a title, parts under headings or a verse per block, and SongSelect's footer.

use cmverse_core::{heading, is_chord};

use crate::draft::{alone, chords_only, place, Draft, Name, Section, TOO_LONG};
use crate::{Format, Found};

/// What a line that starts a part calls it. `begins`: it is the first of a block; `under`: words follow it.
fn head(line: &str, begins: bool, under: bool) -> Option<Name> {
    let line = line.trim();
    if heading(line).is_some() {
        // `V1:`, `[Verse]` or `[Chorus 2]`.
        let inner = line.strip_prefix('[').and_then(|l| l.strip_suffix(']'));
        return match inner {
            Some(inner) => Name::known(inner),
            None => heading(line).map(Name::Label),
        };
    }
    if !begins {
        return None;
    }
    if let Some(inner) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
        let inner = inner.trim();
        let name = inner.chars().count() > 2
            && inner.starts_with(char::is_alphabetic)
            && inner
                .chars()
                .all(|c| c.is_alphanumeric() || " -'’".contains(c))
            && !is_chord(inner);
        return name.then(|| Name::of(inner));
    }
    if !under {
        return None;
    }
    let bare = line.strip_suffix(':').unwrap_or(line);
    let bare = bare
        .strip_prefix('(')
        .and_then(|b| b.strip_suffix(')'))
        .unwrap_or(bare);
    Name::known(bare.strip_suffix(':').unwrap_or(bare))
}

fn blank(line: Option<&&str>) -> bool {
    line.is_none_or(|l| l.trim().is_empty())
}

/// SongSelect's footer: the last block, when it has a song number. Gives the lines before it.
fn footer<'a, 'b>(lines: &'a [&'b str], draft: &mut Draft) -> &'a [&'b str] {
    let end = lines.iter().rposition(|l| !l.trim().is_empty());
    let end = end.map_or(0, |e| e + 1);
    let lines = lines.get(..end).unwrap_or_default();
    let start = lines.iter().rposition(|l| l.trim().is_empty());
    let start = start.map_or(0, |s| s + 1);
    let block = lines.get(start..).unwrap_or_default();
    let number = |line: &str| {
        let line = line.to_lowercase();
        let (_, after) = line
            .split_once("ccli song #")
            .or_else(|| line.split_once("ccli song no"))?;
        let digits = after.chars().skip_while(|c| !c.is_ascii_digit());
        Some(digits.take_while(char::is_ascii_digit).collect::<String>())
    };
    let Some((at, found)) = block
        .iter()
        .enumerate()
        .find_map(|(i, l)| number(l).map(|n| (i, n)))
    else {
        return lines;
    };
    draft.ccli = found;
    let rights = |l: &str| l.contains('©') || l.to_lowercase().contains("public domain");
    let left_out = |l: &str| {
        let l = l.to_lowercase();
        [
            "ccli license",
            "ccli licence",
            "terms of use",
            "for use solely",
            "ccli.com",
        ]
        .iter()
        .any(|w| l.contains(w))
    };
    let names = block
        .iter()
        .position(|l| l.contains('|') && !left_out(l) && !rights(l));
    let names = names.or_else(|| {
        let before = at.checked_sub(1)?;
        let line = block.get(before)?;
        (!rights(line) && !left_out(line)).then_some(before)
    });
    for (i, line) in block.iter().enumerate() {
        let line = line.trim();
        if i == at {
        } else if left_out(line) {
            draft
                .says
                .say("The licence number and the line on the terms of use are left out.");
        } else if Some(i) == names {
            draft
                .authors
                .extend(line.split('|').map(|a| a.trim().to_string()));
        } else if rights(line) && draft.copyright.is_empty() {
            draft.copyright = line.trim_start_matches('©').trim().to_string();
        } else {
            draft.note(line, "Other lines at the end are in the notes.");
        }
    }
    lines.get(..start).unwrap_or_default()
}

/// The lines of one part, chords from the lines above put into the words.
fn words(lines: &[&str]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut above: Option<&str> = None;
    for line in lines {
        if chords_only(line) {
            out.extend(above.replace(line).map(alone));
        } else if let Some(chords) = above.take() {
            if line.trim().is_empty() {
                out.push(alone(chords));
                out.push(String::new());
            } else {
                out.push(place(chords, line));
            }
        } else {
            out.push((*line).to_string());
        }
    }
    out.extend(above.map(alone));
    out.join("\n")
}

pub(crate) fn read(name: &str, text: &str) -> Result<Found, String> {
    let lines: Vec<&str> = text.split('\n').map(str::trim_end).collect();
    if lines.len() > 3 * crate::draft::LINE_LIMIT {
        return Err(TOO_LONG.into());
    }
    let mut draft = Draft::default();
    let mut lines = footer(&lines, &mut draft);
    // The title: the first line, when a blank line or a heading follows it.
    let first = lines.iter().position(|l| !l.trim().is_empty());
    if let Some((line, rest)) = first.and_then(|f| lines.get(f..)?.split_first()) {
        let under = !blank(rest.get(1));
        let followed = rest
            .first()
            .is_some_and(|n| n.is_empty() || head(n, true, under).is_some());
        if followed && !chords_only(line) && head(line, true, !blank(rest.first())).is_none() {
            draft.title = line.trim().to_string();
            draft.says.say(format!(
                "The first line, “{}”, is taken as the title and is not sung.",
                draft.title
            ));
            lines = rest;
        }
    }
    let heads: Vec<Option<Name>> = (0..lines.len())
        .map(|i| {
            let begins = i == 0 || blank(lines.get(i - 1));
            head(lines.get(i)?, begins, !blank(lines.get(i + 1)))
        })
        .collect();
    let headed = heads.iter().any(Option::is_some);
    let mut under = Name::Verse;
    let mut part: Vec<&str> = Vec::new();
    let mut named = false;
    let close = |draft: &mut Draft, name: &Name, part: &mut Vec<&str>, named: bool| {
        let section = Section::new(name.clone(), &words(part));
        if named || !section.text.is_empty() {
            draft.add(section);
        }
        part.clear();
    };
    for (line, head) in lines.iter().zip(heads) {
        if let Some(head) = head {
            close(&mut draft, &under, &mut part, named);
            (under, named) = (head, true);
        } else if !headed && line.is_empty() {
            close(&mut draft, &under, &mut part, named);
        } else {
            part.push(line);
        }
    }
    close(&mut draft, &under, &mut part, named);
    draft.finish(Format::Text, name)
}
