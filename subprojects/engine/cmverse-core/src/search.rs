//! Searching the library (SNG-04): what the operator remembers, in any order, ignoring capitals, accents and
//! punctuation, the last word unfinished. Every song is folded once into an `Entry`; a search folds only its own text
//! and matches with `str::contains` on the entries.

use crate::{without_chords, Song};

/// One song, folded: every string is lowercase, without accents, words apart by one space.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Entry {
    /// The title as a phrase: the sort key.
    sort: String,
    /// ` word word `: every word of the song, apostrophe words both whole and in pieces.
    words: String,
    /// Each title and other title: its phrase and its words.
    titles: Vec<(String, String)>,
    /// The words of the first line of the first part, chords out.
    first: String,
}

/// A letter as the search sees it: lowercase, accent folded to its base letter (Latin-1 and Latin Extended-A).
fn fold(c: char, out: &mut String) {
    for l in c.to_lowercase() {
        out.push_str(match l {
            'à'..='å' | 'ā' | 'ă' | 'ą' => "a",
            'æ' => "ae",
            'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
            'ď' | 'đ' | 'ð' => "d",
            'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
            'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
            'ĥ' | 'ħ' => "h",
            'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => "i",
            'ĵ' => "j",
            'ķ' => "k",
            'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => "l",
            'ñ' | 'ń' | 'ņ' | 'ň' => "n",
            'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
            'œ' => "oe",
            'ŕ' | 'ŗ' | 'ř' => "r",
            'ś' | 'ŝ' | 'ş' | 'š' => "s",
            'ß' => "ss",
            'ţ' | 'ť' | 'ŧ' => "t",
            'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u",
            'ŵ' => "w",
            'ý' | 'ÿ' | 'ŷ' => "y",
            'ź' | 'ż' | 'ž' => "z",
            _ => {
                if l.is_alphanumeric() {
                    out.push(l);
                }
                continue;
            }
        });
    }
}

/// The words of a text. Any other character than a letter or digit breaks a word, but an apostrophe inside a word
/// does not: that word is one word without the apostrophe. With `pieces` it is also its pieces (`don't`: dont, don,
/// t), for the song; a search leaves the apostrophe out only.
fn words(text: &str, pieces: bool) -> Vec<String> {
    let mut found = Vec::new();
    let (mut whole, mut piece, mut split) = (String::new(), String::new(), false);
    for c in text.chars().chain(std::iter::once(' ')) {
        if matches!(c, '\'' | '’' | 'ʼ') {
            if !piece.is_empty() {
                if pieces {
                    found.push(std::mem::take(&mut piece));
                }
                piece.clear();
                split = true;
            }
        } else if c.is_alphanumeric() {
            fold(c, &mut piece);
            fold(c, &mut whole);
        } else if !('\u{300}'..='\u{36f}').contains(&c) {
            if pieces && !piece.is_empty() {
                found.push(std::mem::take(&mut piece));
            }
            piece.clear();
            if !whole.is_empty() && (!pieces || split) {
                found.push(std::mem::take(&mut whole));
            }
            whole.clear();
            split = false;
        }
    }
    found
}

fn spaced(words: &[String]) -> String {
    format!(" {} ", words.join(" "))
}

/// A title as one is compared with another: its words, folded.
pub(crate) fn phrase(title: &str) -> String {
    words(title, false).join(" ")
}

impl Entry {
    pub(crate) fn new(song: &Song) -> Entry {
        let mut all = words(&song.title, true);
        let mut titles = vec![&song.title];
        titles.extend(&song.other_titles);
        let titles: Vec<(String, String)> = titles
            .into_iter()
            .map(|t| (phrase(t), spaced(&words(t, true))))
            .collect();
        for t in &song.other_titles {
            all.extend(words(t, true));
        }
        for text in song.authors.iter().chain([&song.ccli]) {
            all.extend(words(text, true));
        }
        for part in &song.parts {
            all.extend(words(&without_chords(&part.text), true));
            for translation in part.translations.values() {
                all.extend(words(&without_chords(translation), true));
            }
        }
        let first = song
            .parts
            .first()
            .map(|p| without_chords(&p.text))
            .and_then(|t| t.lines().next().map(|l| spaced(&words(l, true))))
            .unwrap_or_default();
        Entry {
            sort: phrase(&song.title),
            words: spaced(&all),
            titles,
            first,
        }
    }

    /// Whether the title or another title is this `phrase`.
    pub(crate) fn has_title(&self, phrase: &str) -> bool {
        self.titles.iter().any(|(p, _)| p == phrase)
    }

    pub(crate) fn sort(&self) -> &str {
        &self.sort
    }

    /// `None` when the song does not match, else its place in the order: 0 a title starts with the search, 1 a title
    /// holds it, 2 the first line holds it, 3 the rest of the song.
    pub(crate) fn rank(&self, query: &Query) -> Option<u8> {
        if query.is_empty() {
            return Some(0);
        }
        if !query.matches(&self.words) {
            return None;
        }
        if self
            .titles
            .iter()
            .any(|(p, _)| p.starts_with(&query.phrase))
        {
            Some(0)
        } else if self.titles.iter().any(|(_, w)| query.matches(w)) {
            Some(1)
        } else if query.matches(&self.first) {
            Some(2)
        } else {
            Some(3)
        }
    }
}

/// The search text, folded once: every word but the last must be a whole word, the last the start of one.
pub(crate) struct Query {
    phrase: String,
    whole: Vec<String>,
    start: String,
}

impl Query {
    pub(crate) fn new(text: &str) -> Query {
        let mut all = words(text, false);
        let last = all.pop().unwrap_or_default();
        Query {
            phrase: all
                .iter()
                .chain([&last])
                .cloned()
                .collect::<Vec<_>>()
                .join(" "),
            whole: all.into_iter().map(|w| format!(" {w} ")).collect(),
            start: format!(" {last}"),
        }
    }

    fn is_empty(&self) -> bool {
        self.phrase.is_empty()
    }

    fn matches(&self, words: &str) -> bool {
        self.whole.iter().all(|w| words.contains(w.as_str())) && words.contains(self.start.as_str())
    }
}
