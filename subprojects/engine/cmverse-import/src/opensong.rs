//! OpenSong (SNG-17): the first character of a line of the words says what it is.

use std::collections::{BTreeMap, HashMap, HashSet};

use roxmltree::Node;

use crate::draft::{alone, place, Draft, Name, Says, Section, LINE_LIMIT, TOO_LONG};
use crate::xml::text_of;
use crate::{Format, Found};

/// The longest line of chords, in bytes.
const CHORD_LINE: usize = 1000;

/// The name of a `[section]`: `V1`, `C`, `2`, or a name of one's own.
fn section_name(tag: &str) -> Name {
    let letters = tag.trim_end_matches(|c: char| c.is_ascii_digit());
    let digits = tag.get(letters.len()..).unwrap_or_default();
    let label = match letters {
        "V" | "v" | "" if digits.is_empty() => return Name::Verse,
        "" => format!("V{digits}").parse(),
        "V" | "v" | "C" | "c" | "B" | "b" | "P" | "p" | "T" | "t" => tag.parse(),
        _ => return Name::of(tag),
    };
    label.map_or_else(|_| Name::of(tag), Name::Label)
}

/// `|` is a new line, `||` a new slide, and an underscore only stretches a word.
fn words(line: &str) -> String {
    let line = line
        .replace('_', "")
        .replace("||", "\n\n")
        .replace('|', "\n");
    let lines: Vec<String> = line
        .split('\n')
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    lines.join("\n")
}

/// The lines under one `[section]`: those without a number, and those of each verse number.
#[derive(Default)]
struct Block {
    tag: String,
    plain: Vec<String>,
    numbered: BTreeMap<char, Vec<String>>,
    /// The chords for the lines to come, and whether a line took them.
    chords: Option<String>,
    used: bool,
}

impl Block {
    fn unused(&mut self) {
        if let (Some(chords), false) = (self.chords.take(), self.used) {
            self.plain.push(alone(&chords));
        }
    }

    /// The sections of this block; `named` collects what the order may call them.
    fn close(mut self, draft: &mut Draft, named: &mut HashMap<String, Vec<usize>>) {
        self.unused();
        let tag = self.tag.to_lowercase();
        let plain = self.plain.join("\n");
        let at = draft.sections.len();
        if self.numbered.is_empty() {
            let section = Section::new(section_name(&self.tag), &plain);
            if !self.tag.is_empty() || !section.text.is_empty() {
                named.entry(tag).or_insert_with(|| vec![at]);
                draft.sections.push(section);
            }
            return;
        }
        let letters = self.tag.trim_end_matches(|c: char| c.is_ascii_digit());
        if !plain.trim().is_empty() {
            // Words beside numbered ones are sung first when the order asks for this tag.
            named.entry(tag.clone()).or_default().push(at);
            draft
                .sections
                .push(Section::new(section_name(&self.tag), &plain));
        }
        for (number, lines) in self.numbered {
            let at = draft.sections.len();
            let letters = if letters.is_empty() { "V" } else { letters };
            let own = format!("{letters}{number}");
            named.entry(own.to_lowercase()).or_insert_with(|| vec![at]);
            // `own` can be the tag itself: the order would then sing it twice.
            let all = named.entry(tag.clone()).or_default();
            if !all.contains(&at) {
                all.push(at);
            }
            draft
                .sections
                .push(Section::new(section_name(&own), &lines.join("\n")));
        }
    }
}

fn lyrics(text: &str, draft: &mut Draft) -> Result<HashMap<String, Vec<usize>>, String> {
    let mut named = HashMap::new();
    let mut block = Block::default();
    if text.lines().count() > 3 * LINE_LIMIT {
        return Err(TOO_LONG.into());
    }
    for line in text.lines().map(str::trim_end) {
        let mut chars = line.chars();
        let first = chars.next();
        let rest = chars.as_str();
        match first {
            Some('[') => {
                std::mem::take(&mut block).close(draft, &mut named);
                let tag = rest.split(']').next().unwrap_or_default();
                block.tag = tag.trim().to_string();
            }
            // Numbered lines take the same chords again and again: a line of chords is short.
            Some('.') if rest.len() > CHORD_LINE => {
                return Err("A line of chords is too long to be a song.".into());
            }
            Some('.') => {
                block.unused();
                // A bar line is no chord; one space for it keeps the columns.
                let row = Some(rest.replace('|', " ")).filter(|r| !r.trim().is_empty());
                (block.chords, block.used) = (row, false);
            }
            Some(';') => draft.note(rest.trim(), "The comments are in the notes."),
            Some('-') if line.starts_with("---") => block.plain.push(String::new()),
            Some(number @ '0'..='9') => {
                let line = block
                    .chords
                    .as_deref()
                    .map_or_else(|| rest.to_string(), |c| place(c, rest));
                block.used = true;
                block.numbered.entry(number).or_default().push(words(&line));
            }
            _ => {
                let line = if first == Some(' ') { rest } else { line };
                let chords = block.chords.take();
                if line.trim().is_empty() {
                    block
                        .plain
                        .extend(chords.filter(|_| !block.used).map(|c| alone(&c)));
                    block.plain.push(String::new());
                } else {
                    let line = chords.map_or_else(|| line.to_string(), |c| place(&c, line));
                    block.plain.push(words(&line));
                }
            }
        }
    }
    block.close(draft, &mut named);
    Ok(named)
}

/// The order: a name is the tag typed so, else the part that got that label here.
fn sing(order: &str, named: &HashMap<String, Vec<usize>>, draft: &mut Draft) {
    // The row's sentences about the labels are told when the parts are made.
    let of = draft.labels(&mut Says::default());
    let mut labelled: HashMap<String, usize> = HashMap::new();
    for (at, label) in of.iter().enumerate() {
        if let Some(label) = label {
            labelled.entry(label.to_string()).or_insert(at);
        }
    }
    // Once for each tag: an order can ask for one very often.
    let worded: HashSet<&str> = named
        .iter()
        .filter(|(_, at)| at.iter().any(|i| of.get(*i).is_some_and(Option::is_some)))
        .map(|(tag, _)| tag.as_str())
        .collect();
    for token in order.split_whitespace() {
        let tag = token.to_lowercase();
        let typed = named.get(&tag);
        let read = || {
            let label = match section_name(token) {
                Name::Label(label) => label.to_string(),
                Name::Verse => "V1".into(),
                Name::Unknown(_) => return None,
            };
            labelled.get(&label).map(std::slice::from_ref)
        };
        let at = if worded.contains(tag.as_str()) {
            typed.map(Vec::as_slice)
        } else {
            read().or(typed.map(Vec::as_slice))
        };
        match at {
            Some(at) if draft.sung.len() <= LINE_LIMIT => draft.sung.extend(at),
            Some(_) => break,
            None => draft.says.look(format!(
                "The order names “{token}”, which the song does not have."
            )),
        }
    }
    let label_at = |i: &usize| of.get(*i).copied().flatten().map(|l| l.to_string());
    // Sung ones first, so that what is left is new: each part once, as written.
    let mut told: HashSet<String> = draft.sung.iter().filter_map(label_at).collect();
    // An order that finds no words is not followed: every part is then sung.
    if told.is_empty() {
        // One that is too long stays, so that the song is refused.
        if draft.sung.len() <= LINE_LIMIT {
            draft.sung.clear();
        }
        return;
    }
    let left: Vec<String> = of
        .iter()
        .flatten()
        .map(ToString::to_string)
        .filter(|l| told.insert(l.clone()))
        .collect();
    if !left.is_empty() {
        draft
            .says
            .look(format!("The order leaves out {}.", left.join(", ")));
    }
}

pub(crate) fn read(name: &str, song: Node) -> Result<Found, String> {
    let mut draft = Draft::default();
    let mut order = String::new();
    let mut words = String::new();
    for field in song.children().filter(Node::is_element) {
        // The words keep their spaces: the first character of a line matters.
        if field.tag_name().name() == "lyrics" {
            words = field
                .children()
                .filter(Node::is_text)
                .filter_map(|c| c.text())
                .collect();
            continue;
        }
        let value = text_of(field);
        let tag = field.tag_name().name();
        if matches!(tag, "style" | "backgrounds") {
            draft.says.say("The style and backgrounds are left out.");
        }
        if value.is_empty() {
            continue;
        }
        match tag {
            "title" => draft.title = value,
            "aka" | "hymn_number" => draft.other_titles.push(value),
            "author" => draft.authors.push(value),
            "copyright" => draft.copyright = value,
            "ccli" => draft.ccli = value,
            "key" => draft.key = Some(value),
            "tempo" => match value.parse() {
                Ok(tempo) => draft.tempo = Some(tempo),
                Err(_) => draft.note(format!("Tempo: {value}"), "The tempo is in the notes."),
            },
            "theme" | "alttheme" => value.split(';').for_each(|t| draft.tag(t)),
            "presentation" => order = value,
            "style" | "backgrounds" => {}
            "capo" => draft.note(format!("Capo: {value}"), "The capo is in the notes."),
            other => draft.note(
                format!("{other}: {value}"),
                "Other details are in the notes.",
            ),
        }
    }
    let named = lyrics(&words, &mut draft)?;
    sing(&order, &named, &mut draft);
    draft.ordered = !draft.sung.is_empty();
    if draft.sung.is_empty() {
        draft.sung = (0..draft.sections.len()).collect();
    }
    draft.finish(Format::OpenSong, name)
}
