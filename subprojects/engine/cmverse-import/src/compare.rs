//! New, the same or changed (SNG-16).

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};

use cmverse_core::{chords, phrase, Song};

/// What differs between a file's song and the one it is compared with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Differs {
    Title,
    Authors,
    Copyright,
    Number,
    Key,
    Tempo,
    Words,
    Chords,
    Order,
    Translations,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Is {
    New,
    /// `nearly`: only capitals, accents, punctuation, line ends, slide breaks, or the names or order of the parts differ.
    Same {
        nearly: bool,
    },
    Changed(Vec<Differs>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub is: Is,
    /// The id of the song it is compared with.
    pub against: Option<String>,
    /// The ids of other songs that would do as well.
    pub others: Vec<String>,
    /// The same number, but no five words in a row in common.
    pub other_words: bool,
    /// A new song: the id of one that has its title already.
    pub same_title: Option<String>,
}

/// The chords of a text, each with the letters and digits before it, so that spaces and punctuation do not count.
fn chord_places(text: &str) -> Vec<(usize, String)> {
    let (plain, found) = chords(text);
    let (mut from, mut letters) = (0, 0);
    found
        .into_iter()
        .map(|c| {
            let between = plain.get(from..c.at).unwrap_or_default();
            letters += between.chars().filter(|c| c.is_alphanumeric()).count();
            from = c.at;
            (letters, c.name)
        })
        .collect()
}

/// A text without its chords, a line of chords only left out.
fn bare(text: &str) -> String {
    let lines: Vec<String> = text
        .split('\n')
        .filter_map(|line| {
            let (plain, found) = chords(line);
            let words = plain.split_whitespace().collect::<Vec<_>>().join(" ");
            (found.is_empty() || !words.is_empty()).then_some(words)
        })
        .collect();
    lines.join("\n")
}

fn number(song: &Song) -> String {
    let trimmed = song.ccli.trim();
    let digits: String = trimmed.chars().filter(char::is_ascii_digit).collect();
    if digits.is_empty() {
        trimmed.to_string()
    } else {
        digits
    }
}

/// A song folded once.
struct Folded {
    song: Song,
    number: String,
    /// The title first, then the others.
    titles: Vec<String>,
    /// The words of each part.
    parts: Vec<String>,
    /// Each word of the song, as a number.
    words: Vec<u64>,
    /// The words of the parts, each once, in a fixed order.
    all: String,
}

impl Folded {
    fn new(song: &Song) -> Folded {
        let titles = std::iter::once(&song.title)
            .chain(&song.other_titles)
            .map(|t| phrase(t))
            .collect();
        let parts: Vec<String> = song
            .parts
            .iter()
            .map(|p| phrase(&chords(&p.text).0))
            .collect();
        let words = parts
            .iter()
            .flat_map(|p| p.split_whitespace())
            .map(|w| {
                let mut hash = DefaultHasher::new();
                w.hash(&mut hash);
                hash.finish()
            })
            .collect();
        let each: BTreeSet<&str> = parts
            .iter()
            .map(String::as_str)
            .filter(|p| !p.is_empty())
            .collect();
        let all = each.into_iter().collect::<Vec<_>>().join("\n");
        Folded {
            number: number(song),
            titles,
            words,
            all,
            parts,
            song: song.clone(),
        }
    }

    /// The words of the parts as `line` sings them: each label is the first part with it.
    fn sung(&self, line: &str) -> Vec<&str> {
        let mut first: HashMap<String, &str> = HashMap::new();
        for (part, words) in self.song.parts.iter().zip(&self.parts) {
            first.entry(part.label.to_string()).or_insert(words);
        }
        line.split_whitespace()
            .filter_map(|w| w.parse::<cmverse_core::PartLabel>().ok())
            .filter_map(|l| first.get(&l.to_string()).copied())
            .filter(|w| !w.is_empty())
            .collect()
    }

    /// Whether one of this song's orders has the names of `line`, one by one.
    fn names(&self, line: &str) -> bool {
        let labels = |l: &str| -> Vec<String> {
            l.split_whitespace()
                .filter_map(|w| w.parse::<cmverse_core::PartLabel>().ok())
                .map(|l| l.to_string())
                .collect()
        };
        let asked = labels(line);
        let orders = &self.song.arrangements;
        let standard = orders.get("Standard").is_some_and(|l| !l.trim().is_empty());
        let text = self.song.parts.iter().map(|p| p.label.to_string());
        (!standard && text.eq(asked.iter().cloned())) || orders.values().any(|l| labels(l) == asked)
    }

    /// Whether `sung` is one of this song's orders. Without a *Standard* the order of the text is one.
    fn has_order(&self, sung: &[&str]) -> bool {
        let orders = &self.song.arrangements;
        let standard = orders.get("Standard").is_some_and(|l| !l.trim().is_empty());
        let text = self
            .parts
            .iter()
            .map(String::as_str)
            .filter(|w| !w.is_empty());
        (!standard && text.eq(sung.iter().copied()))
            || orders
                .values()
                .any(|l| !l.trim().is_empty() && self.sung(l) == sung)
    }

    fn translations(&self) -> impl Iterator<Item = (&str, &String, &String)> {
        let parts = self.song.parts.iter().zip(&self.parts);
        parts.flat_map(|(p, words)| {
            p.translations
                .iter()
                .map(move |(l, t)| (words.as_str(), l, t))
        })
    }

    fn kept(&self) -> impl Iterator<Item = (&String, &String)> {
        let kept = self.song.kept.iter();
        kept.flat_map(|(l, all)| all.iter().map(move |k| (l, &k.1)))
    }

    /// What `new`, a file's song, differs in from this one.
    fn differs(&self, new: &Folded) -> Vec<Differs> {
        let (yours, file) = (&self.song, &new.song);
        let mut found = Vec::new();
        let titles: HashSet<&String> = self.titles.iter().collect();
        if new.titles.iter().any(|t| !titles.contains(t)) {
            found.push(Differs::Title);
        }
        let authors = |s: &Song| s.authors.iter().map(|a| phrase(a)).collect::<BTreeSet<_>>();
        if !file.authors.is_empty() && authors(file) != authors(yours) {
            found.push(Differs::Authors);
        }
        if !file.copyright.is_empty() && phrase(&file.copyright) != phrase(&yours.copyright) {
            found.push(Differs::Copyright);
        }
        if !new.number.is_empty() && new.number != self.number {
            found.push(Differs::Number);
        }
        if file
            .key
            .as_ref()
            .is_some_and(|k| yours.key.as_ref().map(|y| y.trim()) != Some(k.trim()))
        {
            found.push(Differs::Key);
        }
        if file.tempo.is_some() && file.tempo != yours.tempo {
            found.push(Differs::Tempo);
        }
        if new.all != self.all {
            found.push(Differs::Words);
        }
        if self.other_chords(new) {
            found.push(Differs::Chords);
        }
        let other_order = file.arrangements.get("Standard").is_some_and(|line| {
            let sung = new.sung(line);
            // With other words in a part, the order is the same when it has the same names.
            let named = new.all != self.all && self.names(line);
            !sung.is_empty() && !named && !self.has_order(&sung)
        });
        if other_order {
            found.push(Differs::Order);
        }
        if self.other_translations(new) {
            found.push(Differs::Translations);
        }
        found
    }

    /// Whether the file has chords that are not these.
    fn other_chords(&self, new: &Folded) -> bool {
        let theirs: Vec<Vec<(usize, String)>> = new
            .song
            .parts
            .iter()
            .map(|p| chord_places(&p.text))
            .collect();
        if theirs.iter().all(Vec::is_empty) {
            return false;
        }
        let mut places: HashMap<&str, HashSet<Vec<(usize, String)>>> = HashMap::new();
        let mut names: HashSet<String> = HashSet::new();
        for (part, words) in self.song.parts.iter().zip(&self.parts) {
            let found = chord_places(&part.text);
            names.extend(found.iter().map(|c| c.1.clone()));
            places.entry(words).or_default().insert(found);
        }
        theirs
            .iter()
            .zip(&new.parts)
            .any(|(chords, words)| match places.get(words.as_str()) {
                Some(yours) => !yours.contains(chords),
                // Other words: only the chords themselves can be compared.
                None => chords.iter().any(|c| !names.contains(&c.1)),
            })
    }

    fn other_translations(&self, new: &Folded) -> bool {
        let mut paired = HashSet::new();
        let mut any = HashSet::new();
        for (words, language, text) in self.translations() {
            let text = phrase(&chords(text).0);
            any.insert((language.clone(), text.clone()));
            paired.insert((words, language.clone(), text));
        }
        for (language, text) in self.kept() {
            any.insert((language.clone(), phrase(&chords(text).0)));
        }
        let there: HashSet<&str> = self.parts.iter().map(String::as_str).collect();
        let in_parts = new.translations().any(|(words, language, text)| {
            let text = phrase(&chords(text).0);
            if there.contains(words) {
                !paired.contains(&(words, language.clone(), text))
            } else {
                !any.contains(&(language.clone(), text))
            }
        });
        in_parts
            || new
                .kept()
                .any(|(l, t)| !any.contains(&(l.clone(), phrase(&chords(t).0))))
    }

    /// Whether, with nothing that differs, something is written another way.
    fn nearly(&self, new: &Folded) -> bool {
        let (yours, file) = (&self.song, &new.song);
        let titles: HashSet<&String> = std::iter::once(&yours.title)
            .chain(&yours.other_titles)
            .collect();
        let has_chords = file.parts.iter().any(|p| !chords(&p.text).1.is_empty());
        let written = |s: &Song| -> Vec<(String, String, BTreeMap<String, String>)> {
            s.parts
                .iter()
                .map(|p| {
                    let text = if has_chords {
                        p.text.clone()
                    } else {
                        bare(&p.text)
                    };
                    let translations = if file.parts.iter().any(|p| !p.translations.is_empty()) {
                        p.translations.clone()
                    } else {
                        BTreeMap::new()
                    };
                    (p.label.to_string(), text, translations)
                })
                .collect()
        };
        std::iter::once(&file.title)
            .chain(&file.other_titles)
            .any(|t| !titles.contains(t))
            || file.authors.iter().any(|a| !yours.authors.contains(a))
            || (!file.copyright.is_empty() && file.copyright != yours.copyright)
            || written(file) != written(yours)
    }

    /// Whether five words in a row of `new` are in this song too. `runs`: every five of `new`.
    fn shares(&self, runs: &HashSet<&[u64]>) -> bool {
        self.words.windows(5).any(|w| runs.contains(w))
    }
}

/// The songs that are there, folded once, so that a thousand files against ten thousand songs take seconds (SNG-18).
#[derive(Default)]
pub struct Known {
    songs: Vec<Folded>,
    numbers: HashMap<String, Vec<usize>>,
    titles: HashMap<String, Vec<usize>>,
    words: HashMap<String, Vec<usize>>,
}

impl Known {
    pub fn new(songs: &BTreeMap<String, Song>) -> Known {
        let mut known = Known::default();
        for song in songs.values() {
            known.add(song);
        }
        known
    }

    /// One song more, by its `id`: songs of one import are compared with each other too.
    pub fn add(&mut self, song: &Song) {
        let at = self.songs.len();
        let folded = Folded::new(song);
        if !folded.number.is_empty() {
            self.numbers
                .entry(folded.number.clone())
                .or_default()
                .push(at);
        }
        let titles: BTreeSet<&String> = folded.titles.iter().filter(|t| !t.is_empty()).collect();
        for title in titles {
            self.titles.entry(title.clone()).or_default().push(at);
        }
        if !folded.all.is_empty() {
            self.words.entry(folded.all.clone()).or_default().push(at);
        }
        self.songs.push(folded);
    }

    pub fn judge(&self, song: &Song) -> Verdict {
        let new = Folded::new(song);
        let at = |index: &HashMap<String, Vec<usize>>, key: &str| {
            index.get(key).cloned().unwrap_or_default()
        };
        let titled: BTreeSet<usize> = new
            .titles
            .iter()
            .flat_map(|t| at(&self.titles, t))
            .collect();
        let same_words: BTreeSet<usize> = at(&self.words, &new.all).into_iter().collect();
        let numbered: BTreeSet<usize> = at(&self.numbers, &new.number).into_iter().collect();
        let runs: HashSet<&[u64]> = new.words.windows(5).collect();
        let mut fit = numbered.clone();
        for &i in titled.iter().chain(&same_words) {
            let Some(there) = self.songs.get(i) else {
                continue;
            };
            // Two different numbers are two songs; the same one is found above.
            if !new.number.is_empty() && !there.number.is_empty() {
                continue;
            }
            let few = new.words.len() < 5 || there.words.len() < 5;
            if same_words.contains(&i) || few || there.shares(&runs) {
                fit.insert(i);
            }
        }
        let title = |s: &Folded| s.titles.first().cloned().unwrap_or_default();
        let mut judged: Vec<_> = fit
            .iter()
            .filter_map(|&i| {
                let there = self.songs.get(i)?;
                let differs = there.differs(&new);
                let nearly = differs.is_empty() && there.nearly(&new);
                let same_title = new.titles.first().is_some_and(|t| there.titles.contains(t));
                let order = (
                    !differs.is_empty(),
                    nearly,
                    !same_title,
                    title(there),
                    there.song.id.clone(),
                );
                Some((order, i, differs, nearly, there))
            })
            .collect();
        judged.sort_by(|a, b| a.0.cmp(&b.0));
        let mut judged = judged.into_iter();
        let Some((_, i, differs, nearly, there)) = judged.next() else {
            let same_title = titled
                .iter()
                .filter_map(|&i| self.songs.get(i))
                .min_by_key(|s| (title(s), &s.song.id))
                .map(|s| s.song.id.clone());
            return Verdict {
                is: Is::New,
                against: None,
                others: Vec::new(),
                other_words: false,
                same_title,
            };
        };
        Verdict {
            is: if differs.is_empty() {
                Is::Same { nearly }
            } else {
                Is::Changed(differs)
            },
            against: Some(there.song.id.clone()),
            others: judged.map(|j| j.4.song.id.clone()).collect(),
            other_words: numbered.contains(&i) && new.all != there.all && !there.shares(&runs),
            same_title: None,
        }
    }
}
