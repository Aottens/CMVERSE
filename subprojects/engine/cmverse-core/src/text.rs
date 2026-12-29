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
    /// What the engine knew of the song at an earlier text, sent back untouched (SNG-02); none is the song as saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    known: Option<Known>,
}

/// The song as the engine knew it, which tells whose a translation is (SNG-02): its parts, then those that were taken
/// out, and each language's sections, each with the part it is of.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Known {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    parts: Vec<KnownPart>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    tabs: BTreeMap<String, Vec<Section>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct KnownPart {
    label: PartLabel,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    text: String,
    /// The words it is found by when its own do not tell: see `match_parts`. Half-typed headings drift them, and back.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    first: String,
    /// No longer in the song, but remembered.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    gone: bool,
}

/// One heading of a language's text with what stands under it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Section {
    label: PartLabel,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    text: String,
    /// The part it is of, by its place in `Known::parts`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    of: Option<usize>,
    /// No longer in the text, but remembered.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    gone: bool,
}

impl Typed {
    /// The song that is typed, what is wrong with its languages (SNG-02), each with the language, as
    /// `set_translation_text` says it, and what to send with the next text. Parts sent beside the text count for nothing.
    pub fn read(self, library: &Library) -> (Song, Vec<(String, CoreError)>, Known) {
        let mut song = self.song;
        let was = library.songs.get(&song.id);
        let known = self
            .known
            .unwrap_or_else(|| was.map(Song::known).unwrap_or_default());
        // The editor's empty one is no change: the order of the text either way (SNG-03).
        if song
            .arrangements
            .get(STANDARD)
            .is_some_and(String::is_empty)
        {
            song.arrangements.remove(STANDARD);
        }
        song.parts = parts(&self.text);
        // A language that is no longer sent was taken out.
        song.kept.clear();
        let tabs = self
            .translations
            .iter()
            .map(|(language, text)| (language.clone(), read(text)))
            .collect();
        let (wrong, known) = song.retype(&known, &tabs);
        (song, wrong, known)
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
pub fn heading(line: &str) -> Option<PartLabel> {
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

/// The parts a text holds, with no translation yet.
fn parts(text: &str) -> Vec<Part> {
    read(text)
        .into_iter()
        .map(|(label, text)| Part {
            label,
            text,
            translations: BTreeMap::new(),
        })
        .collect()
}

/// Words as the search sees them, chords out.
fn plain(text: &str) -> String {
    phrase(&without_chords(text))
}

/// Whether more than half of the words of the longer text are in the other too.
fn alike(a: &str, b: &str) -> bool {
    let mut left: Vec<&str> = b.split_whitespace().collect();
    let most = left.len().max(a.split_whitespace().count());
    let shared = a
        .split_whitespace()
        .filter(|w| {
            let at = left.iter().position(|l| l == w);
            at.map(|at| left.swap_remove(at)).is_some()
        })
        .count();
    shared * 2 > most
}

/// Which of equal texts each new one is. `old` is the words (`plain`) and what goes along with them: of equal texts of
/// which some are gone, one is only picked when all that go along with something go along with the same.
fn same(old: &[(&str, &str)], new: &[&str]) -> Vec<Option<usize>> {
    let mut got: Vec<Option<usize>> = vec![None; new.len()];
    for (i, words) in new.iter().enumerate() {
        if words.is_empty() || new.iter().take(i).any(|w| w == words) {
            continue;
        }
        let mut olds: Vec<(usize, &str)> = (0..)
            .zip(old)
            .filter(|(_, o)| o.0 == *words)
            .map(|(n, o)| (n, o.1))
            .collect();
        if olds.len() > new.iter().filter(|w| *w == words).count() {
            let mut carried = olds.iter().map(|o| o.1).filter(|c| !c.is_empty());
            let first = carried.next();
            if carried.any(|c| Some(c) != first) {
                continue;
            }
            olds.sort_by_key(|o| o.1.is_empty());
        }
        let mut olds = olds.into_iter();
        for (got, w) in got.iter_mut().zip(new) {
            if w == words {
                *got = olds.next().map(|o| o.0);
            }
        }
    }
    got
}

/// Which old text each new one is alike, where that is so of no other, on both sides.
fn like(old: &[(&str, &str)], new: &[&str]) -> Vec<Option<usize>> {
    new.iter()
        .map(|words| {
            let mut olds = (0..).zip(old).filter(|(_, o)| alike(o.0, words));
            let (Some((n, o)), None) = (olds.next(), olds.next()) else {
                return None;
            };
            (new.iter().filter(|w| alike(o.0, w)).count() == 1).then_some(n)
        })
        .collect()
}

/// An old text a new one may be: its place, its words and what goes along with them.
type Old<'a> = (usize, &'a str, &'a str);

/// How old texts are told in new ones: `same` or `like`.
type How = fn(&[(&str, &str)], &[&str]) -> Vec<Option<usize>>;

/// Gives the new texts that have none yet one of the old that is not taken, by `how`.
fn add(got: &mut [Option<usize>], new: &[&str], old: &[Old], how: How) {
    let open: Vec<&Old> = old.iter().filter(|o| !got.contains(&Some(o.0))).collect();
    let texts: Vec<(&str, &str)> = open.iter().map(|o| (o.1, o.2)).collect();
    let words: Vec<&str> = new
        .iter()
        .zip(got.iter())
        .map(|(w, g)| if g.is_none() { *w } else { "" })
        .collect();
    for (got, found) in got.iter_mut().zip(how(&texts, &words)) {
        if got.is_none() {
            *got = found.and_then(|f| open.get(f)).map(|o| o.0);
        }
    }
}

/// One place on both sides is left, and all others stayed: it is that one, typed anew.
fn typed_anew(got: &mut [Option<usize>], old: &[Old]) {
    if old.len() != got.len() {
        return;
    }
    let mut open = got
        .iter()
        .zip(old)
        .enumerate()
        .filter(|(_, (g, o))| **g != Some(o.0));
    if let (Some((k, (None, o))), None) = (open.next(), open.next()) {
        let (id, taken) = (o.0, got.contains(&Some(o.0)));
        if let (Some(got), false) = (got.get_mut(k), taken) {
            *got = Some(id);
        }
    }
}

/// Which known part each new part with a label is (SNG-02). `old`: the known ones that are there; `ghosts`: those
/// taken out; `firsts`: both, by their `first` words.
fn pair_parts(old: &[Old], ghosts: &[Old], firsts: &[Old], new: &[&str]) -> Vec<Option<usize>> {
    if old.iter().map(|o| o.1).eq(new.iter().copied()) {
        return old.iter().map(|o| Some(o.0)).collect();
    }
    let mut got = vec![None; new.len()];
    add(&mut got, new, old, same);
    add(&mut got, new, ghosts, same);
    add(&mut got, new, firsts, same);
    let exact = got.clone();
    // By `first` before what stood there last: two parts run together would be taken for the longer of the two.
    add(&mut got, new, firsts, like);
    add(&mut got, new, old, like);
    // Words that now hold another part's too are two parts run together, not one that is alike.
    for ((got, before), words) in got.iter_mut().zip(exact).zip(new) {
        let Some(was) = old.iter().find(|o| Some(o.0) == *got) else {
            continue;
        };
        let also = |o: &Old| o.0 != was.0 && !o.1.is_empty() && words.contains(o.1);
        if before.is_none() && old.iter().any(|o| also(o) && !was.1.contains(o.1)) {
            *got = None;
        }
    }
    add(&mut got, new, ghosts, like);
    // Two without words in the same place are the same, unless its words are in another place now.
    let taken = got.clone();
    for (got, (words, o)) in got.iter_mut().zip(new.iter().zip(old)) {
        if got.is_none() && words.is_empty() && o.1.is_empty() && !taken.contains(&Some(o.0)) {
            *got = Some(o.0);
        }
    }
    typed_anew(&mut got, old);
    got
}

/// Whose each section of one language's new text is (SNG-02). `old`: the known sections, their owners already places
/// in `parts`, of which the first `live` are the song's; `typed`: the new text; `labels`: per label whether the song
/// kept its parts, and whether it had none before.
fn own(
    parts: &[KnownPart],
    live: usize,
    old: &[Section],
    typed: &[(PartLabel, String)],
    labels: &[(PartLabel, bool, bool)],
) -> Vec<Section> {
    let words: Vec<String> = typed.iter().map(|t| plain(&t.1)).collect();
    let had: Vec<String> = old.iter().map(|s| plain(&s.text)).collect();
    let carried: Vec<String> = old
        .iter()
        .map(|s| s.of.map_or(String::new(), |o| o.to_string()))
        .collect();
    let mine = |label: PartLabel| -> Vec<usize> {
        let parts = (0..).zip(parts.iter().take(live));
        parts.filter(|p| p.1.label == label).map(|p| p.0).collect()
    };
    let mut of: Vec<Option<usize>> = vec![None; typed.len()];
    // The known section each new one goes on from.
    let mut from: Vec<Option<usize>> = vec![None; typed.len()];
    let mut seen: Vec<PartLabel> = Vec::new();
    for (label, _) in typed {
        let label = *label;
        if seen.contains(&label) {
            continue;
        }
        seen.push(label);
        let at: Vec<usize> = (0..)
            .zip(typed)
            .filter(|(_, t)| t.0 == label)
            .map(|t| t.0)
            .collect();
        let under = |gone: bool| -> Vec<Old> {
            let under = (0..).zip(old.iter().zip(had.iter().zip(&carried)));
            under
                .filter(|(_, (s, _))| s.label == label && s.gone == gone)
                .map(|(j, (_, (words, of)))| (j, words.as_str(), of.as_str()))
                .collect()
        };
        let (was, gone) = (under(false), under(true));
        // Sections that were gone and are back beside another of their part: nobody's.
        let mut beside: Vec<usize> = Vec::new();
        let new: Vec<&str> = at
            .iter()
            .filter_map(|k| words.get(*k).map(String::as_str))
            .collect();
        let ids = mine(label);
        let (unchanged, fresh) = labels
            .iter()
            .find(|l| l.0 == label)
            .map_or((true, true), |l| (l.1, l.2));
        let text = |j: &Old| old.get(j.0).map_or("", |s| s.text.as_str());
        let typed_at = |k: &usize| typed.get(*k).map_or("", |t| t.1.as_str());
        let prefix =
            at.len() >= was.len() && was.iter().zip(&at).all(|(j, k)| text(j) == typed_at(k));
        // The tab was in step with the song and still is: section k is part k's.
        let law = (unchanged || fresh)
            && was.iter().enumerate().all(|(k, j)| {
                let owner = old.get(j.0).and_then(|s| s.of);
                owner.is_some() && owner == ids.get(k).copied()
            })
            && (at.len() == was.len() || prefix || was.iter().all(|j| text(j).is_empty()))
            // One that was cut out and comes back is still its own part's.
            && !gone.iter().any(|g| new.contains(&g.1) && !was.iter().any(|j| j.1 == g.1));
        if law {
            for (n, k) in at.iter().enumerate() {
                if let (Some(of), Some(from)) = (of.get_mut(*k), from.get_mut(*k)) {
                    (*of, *from) = (ids.get(n).copied(), was.get(n).map(|j| j.0));
                }
            }
        } else {
            let mut got = vec![None; new.len()];
            add(&mut got, &new, &was, same);
            add(&mut got, &new, &was, like);
            // What the words do not tell is what was in its place.
            if new.len() == was.len() {
                for (k, j) in was.iter().enumerate() {
                    // Not that of a part taken out: other words there are new.
                    let out = old.get(j.0).and_then(|s| s.of).is_some_and(|o| o >= live);
                    if out || got.contains(&Some(j.0)) {
                        continue;
                    }
                    if let Some(got @ None) = got.get_mut(k) {
                        *got = Some(j.0);
                    }
                }
            }
            let owner = |j: &Option<usize>| j.and_then(|j| old.get(j)).and_then(|s| s.of);
            let live_ones = got.clone();
            let mut taken: Vec<usize> = live_ones.iter().filter_map(owner).collect();
            add(&mut got, &new, &gone, same);
            for ((k, got), before) in at.iter().zip(got).zip(live_ones) {
                let owner = owner(&got);
                if let (None, Some(o)) = (before, owner) {
                    if taken.contains(&o) {
                        beside.push(*k);
                        continue;
                    }
                    taken.push(o);
                }
                if let (Some(of), Some(from)) = (of.get_mut(*k), from.get_mut(*k)) {
                    (*of, *from) = (owner, got);
                }
            }
        }
        // Neither the parts nor the text changed: nor does whose it is.
        let still = unchanged && prefix && at.len() == was.len();
        if !law && !still {
            // Nothing tells one empty section from another: only the order says whose it is, each time anew.
            for k in at.iter().filter(|k| typed_at(k).is_empty()) {
                if let Some(of) = of.get_mut(*k) {
                    *of = None;
                }
            }
            fill(
                &mut of,
                &at,
                &ids,
                live,
                |k| {
                    // Words that were nobody's already: they may be any part's.
                    let was = from.get(k).copied().flatten().and_then(|j| old.get(j));
                    let nobodys = was.is_some_and(|s| s.of.is_none()) || beside.contains(&k);
                    nobodys && !typed_at(&k).is_empty()
                },
                |k| typed_at(&k).is_empty(),
            );
        }
    }
    relabel(&mut of, typed, &words, old, &had, &from, mine);
    let mut sections: Vec<Section> = typed
        .iter()
        .zip(of)
        .map(|((label, text), of)| Section {
            label: *label,
            text: text.clone(),
            of,
            gone: false,
        })
        .collect();
    let mut gone: Vec<Section> = Vec::new();
    for (j, s) in old.iter().enumerate() {
        let s = Section {
            gone: true,
            ..s.clone()
        };
        if !from.contains(&Some(j)) && !s.text.is_empty() && s.of.is_some() && !gone.contains(&s) {
            gone.push(s);
        }
    }
    sections.append(&mut gone);
    sections
}

/// Gives sections of one label that have no owner a part that has no section. Words that were nobody's before (`kept`)
/// go only to the part in their own place, when there are as many sections as parts and none is `empty`. Of the others a
/// run between two owned ones goes to as many parts between those two. Both only while the owned ones are in the song's
/// order. Then one left goes to one left.
fn fill(
    of: &mut [Option<usize>],
    at: &[usize],
    ids: &[usize],
    live: usize,
    kept: impl Fn(usize) -> bool,
    empty: impl Fn(usize) -> bool,
) {
    let owner = |of: &[Option<usize>], k: usize| of.get(k).copied().flatten();
    let free = |of: &[Option<usize>]| -> Vec<usize> {
        let none = |id: &usize| !at.iter().any(|k| owner(of, *k) == Some(*id));
        ids.iter().copied().filter(none).collect()
    };
    let give = |of: &mut [Option<usize>], k: usize, id: usize| {
        if let Some(of) = of.get_mut(k) {
            *of = Some(id);
        }
    };
    let owned: Vec<usize> = at
        .iter()
        .filter_map(|k| owner(of, *k))
        .filter(|o| *o < live)
        .collect();
    if owned.iter().zip(owned.iter().skip(1)).all(|(a, b)| a < b) {
        if at.len() == ids.len() && !at.iter().any(|k| empty(*k)) {
            for (k, id) in at.iter().zip(ids) {
                if owner(of, *k).is_none() && kept(*k) && free(of).contains(id) {
                    give(of, *k, *id);
                }
            }
        }
        let (mut low, mut run) = (None, Vec::new());
        for k in at.iter().copied().map(Some).chain([None]) {
            let high = k.and_then(|k| owner(of, k));
            match (k, high) {
                (Some(k), None) if kept(k) => {}
                (Some(k), None) => run.push(k),
                (Some(_), Some(o)) if o >= live => {}
                _ => {
                    let between: Vec<usize> = free(of)
                        .into_iter()
                        .filter(|id| Some(*id) > low && high.is_none_or(|h| *id < h))
                        .collect();
                    if between.len() == run.len() {
                        for (k, id) in run.iter().zip(between) {
                            give(of, *k, id);
                        }
                    }
                    run.clear();
                    low = high;
                }
            }
        }
    }
    let left: Vec<usize> = at
        .iter()
        .copied()
        .filter(|k| owner(of, *k).is_none() && !kept(*k))
        .collect();
    if let ([k], [id]) = (left.as_slice(), free(of).as_slice()) {
        give(of, *k, *id);
    }
}

/// A translation that was given another label: its words say which it is. Those go to the parts of the new label that
/// have no words, in order, when there are as many.
fn relabel(
    of: &mut [Option<usize>],
    typed: &[(PartLabel, String)],
    words: &[String],
    old: &[Section],
    had: &[String],
    from: &[Option<usize>],
    mine: impl Fn(PartLabel) -> Vec<usize>,
) {
    let mut seen: Vec<PartLabel> = Vec::new();
    for (label, _) in typed {
        let label = *label;
        if seen.contains(&label) {
            continue;
        }
        seen.push(label);
        let lost: Vec<Old> = (0..)
            .zip(old.iter().zip(had))
            .filter(|(j, (s, _))| s.label != label && !from.contains(&Some(*j)))
            .map(|(j, (_, words))| (j, words.as_str(), ""))
            .collect();
        let open: Vec<(usize, &str)> = (0..)
            .zip(typed.iter().zip(words))
            .filter(|(k, (t, _))| {
                // Words that were nobody's here before say nothing new.
                let before = from.get(*k).copied().flatten().and_then(|j| old.get(j));
                t.0 == label
                    && !t.1.is_empty()
                    && of.get(*k).is_some_and(Option::is_none)
                    && before.is_none_or(|b| b.text != t.1)
            })
            .map(|(k, (_, words))| (k, words.as_str()))
            .collect();
        let new: Vec<&str> = open.iter().map(|o| o.1).collect();
        let mut got = vec![None; new.len()];
        add(&mut got, &new, &lost, same);
        add(&mut got, &new, &lost, like);
        let moved: Vec<usize> = open
            .iter()
            .zip(got)
            .filter(|(_, got)| got.is_some())
            .map(|(o, _)| o.0)
            .collect();
        let free: Vec<usize> = mine(label)
            .into_iter()
            .filter(|id| {
                !typed
                    .iter()
                    .zip(of.iter())
                    .any(|(t, o)| *o == Some(*id) && !t.1.is_empty())
            })
            .collect();
        if free.len() != moved.len() {
            continue;
        }
        for (k, id) in moved.into_iter().zip(free) {
            // The empty one such a part had is nobody's now.
            for of in of.iter_mut().filter(|o| **o == Some(id)) {
                *of = None;
            }
            if let Some(of) = of.get_mut(k) {
                *of = Some(id);
            }
        }
    }
}

/// Takes out the parts that are gone and of which nothing tells any more.
fn forget(known: &mut Known) {
    let mut at = Vec::new();
    let mut parts = Vec::new();
    for (k, part) in known.parts.drain(..).enumerate() {
        let mut sections = known.tabs.values().flatten();
        let has_words = !part.text.is_empty() || !part.first.is_empty();
        if !part.gone || (has_words && sections.any(|s| s.of == Some(k))) {
            at.push(Some(parts.len()));
            parts.push(part);
        } else {
            at.push(None);
        }
    }
    known.parts = parts;
    for sections in known.tabs.values_mut() {
        for s in sections.iter_mut() {
            s.of = s.of.and_then(|o| at.get(o).copied().flatten());
        }
        sections.retain(|s| !s.gone || s.of.is_some());
    }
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
            known: None,
        }
    }

    /// What the engine knows of this song as it is saved: each part's text in a language is its own.
    fn known(&self) -> Known {
        let part = |p: &Part| KnownPart {
            label: p.label,
            text: p.text.clone(),
            first: p.text.clone(),
            gone: false,
        };
        let sections = |text: String| {
            let section = |(k, (label, text))| Section {
                label,
                text,
                of: (k < self.parts.len()).then_some(k),
                gone: false,
            };
            read(&text).into_iter().enumerate().map(section).collect()
        };
        Known {
            parts: self.parts.iter().map(part).collect(),
            tabs: self
                .translation_texts()
                .into_iter()
                .map(|(l, text)| (l, sections(text)))
                .collect(),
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

    /// Replaces the parts by what the text holds. Each language is read again as its text was (SNG-02): a translation
    /// stays with its part, and one whose part is gone is kept.
    pub fn set_text(&mut self, text: &str) {
        let known = self.known();
        let tabs = self
            .translation_texts()
            .into_iter()
            .map(|(language, text)| (language, read(&text)))
            .collect();
        self.parts = parts(text);
        self.kept.clear();
        self.retype(&known, &tabs);
    }

    /// Sets one language from a text, read against the song as it is (SNG-02). What gets no part is kept, and its label
    /// returned, once.
    pub fn set_translation_text(&mut self, language: &str, text: &str) -> Vec<CoreError> {
        let known = self.known();
        let tabs = BTreeMap::from([(language.to_string(), read(text))]);
        let (wrong, _) = self.retype(&known, &tabs);
        wrong.into_iter().map(|w| w.1).collect()
    }

    /// Gives this song's parts, as just typed, the translations of the languages in `tabs`, by what was known. Says
    /// what is wrong, and what is known now.
    fn retype(
        &mut self,
        known: &Known,
        tabs: &BTreeMap<String, Vec<(PartLabel, String)>>,
    ) -> (Vec<(String, CoreError)>, Known) {
        let (mut now, moved, labels) = self.match_parts(known);
        let live = self.parts.len();
        let mut wrong = Vec::new();
        for (language, typed) in tabs {
            let mut old = known.tabs.get(language).cloned().unwrap_or_default();
            for s in &mut old {
                s.of = s.of.and_then(|o| moved.get(o).copied());
            }
            let sections = own(&now.parts, live, &old, typed, &labels);
            self.kept.remove(language);
            for part in &mut self.parts {
                part.translations.remove(language);
            }
            let mut left = Vec::new();
            let mut missing = Vec::new();
            for (k, s) in sections.iter().filter(|s| !s.gone).enumerate() {
                let owner = s.of.filter(|o| *o < live);
                if let Some(part) = owner.and_then(|o| self.parts.get_mut(o)) {
                    if s.text.is_empty() {
                        continue;
                    }
                    part.translations.insert(language.clone(), s.text.clone());
                    // Its words changed: from here on it is also found by the words it has now.
                    let had = old.iter().any(|h| h.of == s.of && h.text == s.text);
                    if let (false, Some(p)) = (had, s.of.and_then(|o| now.parts.get_mut(o))) {
                        p.first.clone_from(&p.text);
                    }
                    continue;
                }
                let before = typed.iter().take(k).filter(|t| t.0 == s.label).count();
                let parts = self.parts.iter().filter(|p| p.label == s.label).count();
                if s.text.is_empty() && before < parts {
                    continue;
                }
                let error = CoreError::NoPart(s.label);
                if !missing.contains(&error) {
                    missing.push(error);
                }
                if !s.text.is_empty() {
                    left.push((s.label, s.text.clone()));
                }
            }
            if !left.is_empty() {
                self.kept.insert(language.clone(), left);
            }
            wrong.extend(missing.into_iter().map(|e| (language.clone(), e)));
            now.tabs.insert(language.clone(), sections);
        }
        forget(&mut now);
        (wrong, now)
    }

    /// Which part each of this song's parts was (SNG-02): what is known of the parts now, where each known one went,
    /// and per label whether it kept its parts and whether it had none.
    fn match_parts(&self, known: &Known) -> (Known, Vec<usize>, Vec<(PartLabel, bool, bool)>) {
        // All translations of a known part together.
        let carried: Vec<String> = (0..known.parts.len())
            .map(|k| {
                let of = |s: &&Section| !s.gone && s.of == Some(k) && !s.text.is_empty();
                let tabs = known.tabs.iter();
                tabs.flat_map(|(l, sections)| {
                    sections
                        .iter()
                        .filter(of)
                        .map(move |s| format!("{l}\n{}\n", s.text))
                })
                .collect()
            })
            .collect();
        let words: Vec<(String, String)> = known
            .parts
            .iter()
            .map(|p| (plain(&p.text), plain(&p.first)))
            .collect();
        let mut was: Vec<Option<usize>> = vec![None; self.parts.len()];
        let mut labels: Vec<(PartLabel, bool, bool)> = Vec::new();
        let all = self.parts.iter().map(|p| p.label);
        for label in all.chain(known.parts.iter().map(|p| p.label)) {
            if labels.iter().any(|l| l.0 == label) {
                continue;
            }
            let olds = |gone: Option<bool>, first: bool| -> Vec<Old> {
                let olds = (0..).zip(known.parts.iter().zip(words.iter().zip(&carried)));
                olds.filter(|(_, (p, _))| p.label == label && gone.is_none_or(|g| p.gone == g))
                    .map(|(k, (_, (w, c)))| {
                        (
                            k,
                            if first { w.1.as_str() } else { w.0.as_str() },
                            c.as_str(),
                        )
                    })
                    .collect()
            };
            let (old, ghosts) = (olds(Some(false), false), olds(Some(true), false));
            let at: Vec<usize> = (0..)
                .zip(&self.parts)
                .filter(|(_, p)| p.label == label)
                .map(|p| p.0)
                .collect();
            let new: Vec<String> = at
                .iter()
                .filter_map(|i| self.parts.get(*i))
                .map(|p| plain(&p.text))
                .collect();
            let new: Vec<&str> = new.iter().map(String::as_str).collect();
            let got = pair_parts(&old, &ghosts, &olds(None, true), &new);
            let unchanged = got.iter().copied().eq(old.iter().map(|o| Some(o.0)));
            labels.push((label, unchanged, old.is_empty()));
            for (i, got) in at.into_iter().zip(got) {
                if let Some(was) = was.get_mut(i) {
                    *was = got;
                }
            }
        }
        let mut moved = vec![0; known.parts.len()];
        let mut parts: Vec<KnownPart> = Vec::new();
        for (i, (part, was)) in self.parts.iter().zip(&was).enumerate() {
            let before = was.and_then(|k| known.parts.get(k));
            // The words it is found by when it is empty: those it had when a translation changed, or, without one, the
            // last it had. Cut out whole it had newer ones; taken away letter by letter it has none.
            let first = before.map_or(&part.text, |p| {
                let bare = was
                    .and_then(|k| carried.get(k))
                    .is_none_or(String::is_empty);
                let cut = !p.text.is_empty() && !plain(&p.first).contains(&plain(&p.text));
                match part.text.is_empty() {
                    false if bare => &part.text,
                    true if cut => &p.text,
                    _ => &p.first,
                }
            });
            parts.push(KnownPart {
                label: part.label,
                text: part.text.clone(),
                first: first.clone(),
                gone: false,
            });
            if let Some(moved) = was.and_then(|k| moved.get_mut(k)) {
                *moved = i;
            }
        }
        for (k, (part, moved)) in known.parts.iter().zip(&mut moved).enumerate() {
            if !was.contains(&Some(k)) {
                *moved = parts.len();
                parts.push(KnownPart {
                    gone: true,
                    ..part.clone()
                });
            }
        }
        let now = Known {
            parts,
            tabs: BTreeMap::new(),
        };
        (now, moved, labels)
    }
}
