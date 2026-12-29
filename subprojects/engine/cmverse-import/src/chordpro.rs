//! ChordPro (SNG-17): directives in braces, chords as typed.

use cmverse_core::heading;

use crate::draft::{Draft, Name, Section};
use crate::{Format, Found};

/// Directives that only say how a page looks.
const LOOKS: [&str; 24] = [
    "chordfont",
    "chordsize",
    "chordcolour",
    "textfont",
    "textsize",
    "textcolour",
    "titlefont",
    "titlesize",
    "titlecolour",
    "tabfont",
    "tabsize",
    "tabcolour",
    "gridfont",
    "gridsize",
    "gridcolour",
    "columns",
    "col",
    "column_break",
    "colb",
    "new_page",
    "np",
    "new_physical_page",
    "npp",
    "pagetype",
];

/// Details about a song that go to its notes.
const DETAILS: [&str; 7] = [
    "album",
    "year",
    "time",
    "duration",
    "arranger",
    "sorttitle",
    "capo",
];

/// `{name: value}` on a line of its own; the name in lower case.
fn directive(line: &str) -> Option<(String, &str)> {
    let inner = line.trim().strip_prefix('{')?.strip_suffix('}')?;
    let end = inner
        .find(|c: char| c == ':' || c.is_whitespace())
        .unwrap_or(inner.len());
    let (name, value) = inner.split_at_checked(end)?;
    let value = value.trim_start();
    let value = value.strip_prefix(':').unwrap_or(value);
    Some((name.trim().to_ascii_lowercase(), value.trim()))
}

/// What comes twice: the first that is not empty stays. Gives a later one that differs, to be kept elsewhere.
fn another<'a>(field: &mut String, value: &'a str) -> Option<&'a str> {
    if field.is_empty() {
        *field = value.to_string();
    }
    (!value.is_empty() && field != value).then_some(value)
}

/// Whether a line of the text is a directive of ChordPro.
pub(crate) fn is_chordpro(text: &str) -> bool {
    const KNOWN: [&str; 24] = [
        "title",
        "t",
        "subtitle",
        "st",
        "artist",
        "composer",
        "lyricist",
        "copyright",
        "ccli",
        "key",
        "tempo",
        "capo",
        "comment",
        "c",
        "ci",
        "cb",
        "soc",
        "sov",
        "sob",
        "sot",
        "chorus",
        "new_song",
        "ns",
        "meta",
    ];
    text.lines()
        .filter_map(directive)
        .any(|(n, _)| KNOWN.contains(&n.as_str()) || n.starts_with("start_of_"))
}

/// A comment that is a heading: `Verse 1`, `Chorus:`.
fn comment_head(value: &str) -> Option<Name> {
    let value = value.strip_suffix(':').unwrap_or(value);
    let value = value
        .strip_prefix('(')
        .and_then(|v| v.strip_suffix(')'))
        .unwrap_or(value);
    Name::known(value)
}

/// The label of a section: `label="Verse 1"`, or just the words.
fn label(value: &str) -> &str {
    let Some(after) = value.strip_prefix("label=") else {
        return value;
    };
    let mut chars = after.chars();
    match chars.next() {
        Some(q @ ('"' | '\'')) => chars.as_str().split(q).next().unwrap_or_default(),
        _ => after,
    }
}

/// The part being read.
struct Open {
    name: Name,
    lines: Vec<String>,
    /// Between `start_of_` and `end_of_`, or under a heading: a blank line does not end it.
    held: bool,
    chorus: bool,
    /// The heading stood in a comment.
    commented: bool,
    /// Opened by `start_of_`: the name its kind has without a label.
    environment: Option<Name>,
}

impl Default for Open {
    fn default() -> Open {
        Open {
            name: Name::Verse,
            lines: Vec::new(),
            held: false,
            chorus: false,
            commented: false,
            environment: None,
        }
    }
}

/// The first letter of the labels a name can get.
fn letter(name: &Name) -> Option<char> {
    match name {
        Name::Label(l) => l.to_string().chars().next(),
        Name::Verse => Some('V'),
        Name::Unknown(_) => None,
    }
}

#[derive(Default)]
struct Reading {
    draft: Draft,
    open: Open,
    /// The last chorus, by its place.
    chorus: Option<usize>,
    /// The kind of the environment that is being left out.
    skipping: Option<String>,
    artists: Vec<String>,
}

impl Reading {
    fn close(&mut self) {
        let open = std::mem::take(&mut self.open);
        let section = Section::new(open.name, &open.lines.join("\n"));
        if open.held || !section.text.is_empty() {
            if open.chorus {
                self.chorus = Some(self.draft.sections.len());
            }
            self.draft.add(section);
        }
    }

    fn start(&mut self, name: Name, chorus: bool) {
        self.close();
        self.open = Open {
            chorus: chorus || matches!(&name, Name::Label(l) if l.to_string().starts_with('C')),
            name,
            lines: Vec::new(),
            held: true,
            commented: false,
            environment: None,
        };
    }

    /// A comment inside an environment that has no words yet names that section: a second one would
    /// leave it empty, and an empty chorus reads as "sing it again".
    fn names_open(&mut self, head: &Name) -> bool {
        let open = &mut self.open;
        let Some(kind) = &open.environment else {
            return false;
        };
        if !open.lines.iter().all(|l| l.trim().is_empty()) {
            return false;
        }
        // Without a label of its own, the comment's is the more precise name.
        let more_precise = open.name == *kind && letter(head) == letter(kind);
        if open.name != *head && !more_precise {
            return false;
        }
        open.name = head.clone();
        true
    }

    fn line(&mut self, line: &str) {
        if let Some(kind) = &self.skipping {
            let ends = |d: (String, &str)| {
                d.0.strip_prefix("end_of_") == Some(kind)
                    || (d.0 == "eot" && kind == "tab")
                    || (d.0 == "eog" && kind == "grid")
            };
            if directive(line).is_some_and(ends) {
                self.skipping = None;
            }
        } else if line.trim_start().starts_with('#') {
        } else if let Some((name, value)) = directive(line) {
            self.directive(&name, value);
        } else if let Some(label) = heading(line) {
            self.start(Name::Label(label), false);
        } else if line.trim().is_empty() && !self.open.held {
            self.close();
        } else {
            self.open.lines.push(line.to_string());
        }
    }

    fn directive(&mut self, name: &str, value: &str) {
        let short = match name {
            "soc" => "start_of_chorus",
            "sov" => "start_of_verse",
            "sob" => "start_of_bridge",
            "sot" => "start_of_tab",
            "sog" => "start_of_grid",
            "eoc" | "eov" | "eob" => "end_of_part",
            _ => name,
        };
        if let Some(kind) = short.strip_prefix("start_of_") {
            return self.environment(kind, label(value));
        }
        if short.starts_with("end_of_") {
            return self.close();
        }
        let draft = &mut self.draft;
        match name {
            "title" | "t" => {
                if let Some(other) = another(&mut draft.title, value) {
                    draft.other_titles.push(other.to_string());
                    draft
                        .says
                        .say("Another title is kept with the other titles.");
                }
            }
            "composer" | "lyricist" => draft.authors.push(value.to_string()),
            "artist" => self.artists.push(value.to_string()),
            "copyright" => {
                if let Some(other) = another(&mut draft.copyright, value) {
                    let say = "Another copyright line is in the notes.";
                    draft.note(format!("Copyright: {other}"), say);
                }
            }
            "ccli" => {
                if let Some(other) = another(&mut draft.ccli, value) {
                    let say = "Another CCLI number is in the notes.";
                    draft.note(format!("CCLI: {other}"), say);
                }
            }
            "key" => {
                let mut key = draft.key.take().unwrap_or_default();
                if let Some(other) = another(&mut key, value) {
                    draft.note(format!("Key: {other}"), "Another key is in the notes.");
                }
                draft.key = (!key.is_empty()).then_some(key);
            }
            "tempo" if value.is_empty() => {}
            "tempo" => match value.parse::<u32>() {
                Ok(tempo) => {
                    if *draft.tempo.get_or_insert(tempo) != tempo {
                        draft.note(format!("Tempo: {tempo}"), "Another tempo is in the notes.");
                    }
                }
                Err(_) => draft.note(format!("Tempo: {value}"), "The tempo is in the notes."),
            },
            "tag" => draft.tag(value),
            "subtitle" | "st" => {
                draft.note(
                    format!("Subtitle: {value}"),
                    "The subtitle is in the notes.",
                );
            }
            "meta" => {
                let (key, rest) = value.split_once(char::is_whitespace).unwrap_or((value, ""));
                let key = key.to_ascii_lowercase();
                if key != "meta" {
                    self.directive(&key, rest.trim());
                }
            }
            "comment" | "c" | "ci" | "cb" | "comment_italic" | "comment_box" | "highlight" => {
                if let Some(head) = comment_head(value) {
                    if !self.names_open(&head) {
                        self.start(head, false);
                        self.open.commented = true;
                    }
                } else {
                    draft.note(value, "The comments are in the notes.");
                }
            }
            "chorus" => {
                self.close();
                match self.chorus {
                    Some(chorus) => self.draft.sung.push(chorus),
                    None => self
                        .draft
                        .says
                        .look("The song asks for a chorus before it has one."),
                }
            }
            "transpose" => draft.says.say("The transposition is left out."),
            "define" | "chord" => draft.says.say("The chord diagrams are left out."),
            "image" => draft.says.say("The picture is left out."),
            _ if LOOKS.contains(&name) => {
                draft
                    .says
                    .say("Type, colours and page layout are left out.");
            }
            _ if name.starts_with("x_") => {}
            _ => {
                let say = if DETAILS.contains(&name) {
                    "Capo and other details are in the notes."
                } else {
                    "A line CMVERSE does not know is in the notes."
                };
                let mut letters = name.chars();
                let first = letters.next().map(|c| c.to_ascii_uppercase());
                let name: String = first.into_iter().chain(letters).collect();
                draft.note(format!("{name}: {value}"), say);
            }
        }
    }

    fn environment(&mut self, kind: &str, label: &str) {
        let out = match kind {
            "tab" => Some("The tablature is left out."),
            "grid" => Some("The chord grid is left out."),
            "abc" | "ly" | "svg" | "musicxml" => Some("The music notation is left out."),
            _ => None,
        };
        if let Some(say) = out {
            self.close();
            self.draft.says.say(say);
            self.skipping = Some(kind.to_string());
            return;
        }
        let name = if label.is_empty() {
            Name::of(kind)
        } else {
            Name::of(label)
        };
        // A comment that only announces this section is not that part once more.
        let open = &self.open;
        if open.commented && open.name == name && open.lines.iter().all(|l| l.trim().is_empty()) {
            self.open = Open::default();
        }
        self.start(name, kind == "chorus");
        self.open.environment = Some(Name::of(kind));
    }

    fn finish(mut self, name: &str) -> Result<Found, String> {
        self.close();
        let mut draft = self.draft;
        if draft.authors.is_empty() {
            draft.authors = self.artists;
        } else {
            for artist in self.artists {
                draft.note(format!("Artist: {artist}"), "The artist is in the notes.");
            }
        }
        draft.finish(Format::ChordPro, name)
    }

    fn is_empty(&self) -> bool {
        self.draft.title.is_empty() && self.draft.sections.is_empty() && self.open.lines.is_empty()
    }
}

/// Every song of the file: `new_song` begins another.
pub(crate) fn read(name: &str, text: &str) -> Result<Vec<Found>, String> {
    let mut songs = vec![Reading::default()];
    let mut joined = String::new();
    for line in text.split('\n') {
        // A backslash at the end joins two lines.
        if let Some(start) = line.strip_suffix('\\') {
            joined.push_str(start);
            continue;
        }
        joined.push_str(line);
        let line = std::mem::take(&mut joined);
        if directive(&line).is_some_and(|d| d.0 == "new_song" || d.0 == "ns") {
            songs.push(Reading::default());
        } else if let Some(song) = songs.last_mut() {
            song.line(&line);
        }
    }
    if let (false, Some(song)) = (joined.is_empty(), songs.last_mut()) {
        song.line(&joined);
    }
    let mut found: Vec<Found> = Vec::new();
    let mut failed: Vec<(String, String)> = Vec::new();
    for song in songs {
        if song.is_empty() {
            continue;
        }
        let title = song.draft.title.clone();
        match song.finish(name) {
            Ok(song) => found.push(song),
            Err(why) => failed.push((title, why)),
        }
    }
    let Some(first) = found.first_mut() else {
        let why = failed.into_iter().next().map(|f| f.1);
        return Err(why.unwrap_or_else(|| "There are no words in it.".into()));
    };
    let mut there = std::collections::HashSet::new();
    for (title, why) in failed {
        let say = format!("The song “{title}” in the same file is not read: {why}");
        if there.insert(say.clone()) {
            first.look.push(say);
        }
    }
    Ok(found)
}
