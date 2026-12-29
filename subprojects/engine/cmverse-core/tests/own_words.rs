//! SNG-02 where a label stands more than once (FIX-114): a part is known by its own words, so a translation follows its
//! own part when a part is taken out, added or moved. Where the words do not tell, it is kept and named, never with
//! another part. The editor is played as the app is: what the engine knew goes back with the next text. Made-up words only.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{CoreError, Library, Song, Typed};
use serde_json::{from_value, json, to_value, Value};

const A: &str = "Sing for the light over the water";
const B: &str = "Hold on until the evening falls";
const D: &str = "Walk with me along the quiet shore";
const X: &str = "Zing voor het licht over het water";
const Y: &str = "Houd vol totdat de avond valt";
const Z: &str = "Loop met mij langs de stille kust";

/// The editor of one song, as the app is: every text goes to the engine with what the engine last knew.
#[derive(Default)]
struct Editor {
    library: Library,
    known: Option<Value>,
}

impl Editor {
    /// A song that is in the library, opened.
    fn open(text: &str, dutch: &str) -> Self {
        let mut editor = Self::default();
        editor.save(text, dutch);
        editor.known = None;
        editor
    }

    /// The song, and the labels that are named.
    fn read(&mut self, text: &str, dutch: &str) -> (Song, Vec<String>) {
        let mut sent =
            json!({"id": "s", "title": "Morning", "text": text, "translations": {"Dutch": dutch}});
        if let Some(known) = &self.known {
            sent["known"] = known.clone();
        }
        let typed = from_value::<Typed>(sent).unwrap();
        let (song, named, known) = typed.read(&self.library);
        self.known = Some(to_value(known).unwrap());
        let label = |(_, e): (String, CoreError)| match e {
            CoreError::NoPart(label) => label.to_string(),
            e => panic!("{e}"),
        };
        (song, named.into_iter().map(label).collect())
    }

    /// One text after the other, as it is typed: what each part has in the end, and how many labels are named.
    fn types(&mut self, text: &str, dutch: &str) -> (Vec<String>, usize) {
        let (song, named) = self.read(text, dutch);
        (words(&song), named.len())
    }

    fn save(&mut self, text: &str, dutch: &str) -> Song {
        let song = self.read(text, dutch).0;
        self.library.songs.insert("s".into(), song.clone());
        song
    }

    /// The song as it opens again: its text and its Dutch, and nothing known but the library.
    fn reopen(&mut self) -> (String, String) {
        self.known = None;
        let song = &self.library.songs["s"];
        (song.text(), song.translation_text("Dutch"))
    }
}

fn words(song: &Song) -> Vec<String> {
    let dutch = |p: &cmverse_core::Part| p.translations.get("Dutch").cloned().unwrap_or_default();
    song.parts.iter().map(dutch).collect()
}

/// Choruses, one after the other.
fn c(texts: &[&str]) -> String {
    let parts: Vec<String> = texts.iter().map(|t| format!("[Chorus]\n{t}")).collect();
    parts.join("\n\n")
}

/// What a change of the song's text gives, with the Dutch tab as it was: at once, after *Save*, and opened again.
fn after(before: (&[&str], &[&str]), text: &[&str], wanted: &[&str], named: usize) {
    let mut editor = Editor::open(&c(before.0), &c(before.1));
    let dutch = c(before.1);
    let wanted: Vec<String> = wanted.iter().map(|w| w.to_string()).collect();
    let told = (wanted.clone(), named);
    let case = format!("{before:?} {text:?}");
    assert_eq!(editor.types(&c(text), &dutch), told, "{case}");
    assert_eq!(
        words(&editor.save(&c(text), &dutch)),
        wanted,
        "saved {case}"
    );
    assert_eq!(editor.types(&c(text), &dutch), told, "typed on {case}");
    let (text, dutch) = editor.reopen();
    assert_eq!(editor.types(&text, &dutch), told, "opened {case}");
    for t in before.1.iter().filter(|t| !t.is_empty()) {
        assert!(dutch.contains(t), "{t} is lost: {case}");
    }
}

#[test]
fn sng_02_the_first_of_two_parts_with_a_label_taken_out_takes_its_translation_along() {
    after((&[A, B], &[X, ""]), &[B], &[""], 1);
    after((&[A, B], &[X, Y]), &[B], &[Y], 1);
    after((&[A, B], &["", Y]), &[B], &[Y], 0);
    // The last one, as before.
    after((&[A, B], &[X, Y]), &[A], &[X], 1);
    after((&[A, B, D], &[X, Y, Z]), &[A, D], &[X, Z], 1);
}

#[test]
fn sng_02_two_parts_with_a_label_that_change_places_keep_their_translations() {
    after((&[A, B], &[X, Y]), &[B, A], &[Y, X], 0);
    after((&[A, B], &[X, ""]), &[B, A], &["", X], 0);
    after((&[A, B, D], &[X, Y, ""]), &[D, A, B], &["", X, Y], 0);
}

#[test]
fn sng_02_a_part_put_before_the_first_with_its_label_leaves_that_ones_translation() {
    after((&[A], &[X]), &[D, A], &["", X], 0);
    after((&[A, B], &[X, Y]), &[D, A, B], &["", X, Y], 0);
    after((&[A, B], &[X, Y]), &[A, D, B], &[X, "", Y], 0);
    // Its own translation typed after that, at its place in the tab.
    let mut editor = Editor::open(&c(&[A]), &c(&[X]));
    editor.types(&c(&["", A]), &c(&[X]));
    editor.types(&c(&[D, A]), &c(&[X]));
    let told = editor.types(&c(&[D, A]), &c(&[Z, X]));
    assert_eq!(told, (vec![Z.into(), X.into()], 0));
    // Two at once.
    let mut editor = Editor::open(&c(&[A]), &c(&[X]));
    editor.types(&c(&[D, B, A]), &c(&[X]));
    assert_eq!(
        editor.types(&c(&[D, B, A]), &c(&[Z, X])).1,
        1,
        "for the first or the second"
    );
    let told = editor.types(&c(&[D, B, A]), &c(&[Z, Y, X]));
    assert_eq!(told, (vec![Z.into(), Y.into(), X.into()], 0));
}

#[test]
fn sng_02_a_part_whose_words_change_while_another_is_taken_out_never_gets_that_ones_translation() {
    // One word: it is still the second one.
    let nearly = B.replace("evening", "morning");
    after((&[A, B], &[X, Y]), &[&nearly], &[Y], 1);
    after((&[A, B], &[X, ""]), &[&nearly], &[""], 1);
    // All of them: nothing tells whose it is.
    after((&[A, B], &[X, Y]), &[D], &[""], 1);
    after(
        (&[A, B], &[X, Y]),
        &[D, "Something else altogether"],
        &["", ""],
        1,
    );
}

#[test]
fn sng_02_of_parts_with_the_same_words_nothing_is_guessed() {
    after((&[A, A], &[X, Y]), &[A], &[""], 1);
    // Unless they say the same: then it is right for both.
    after((&[A, A], &[X, X]), &[A], &[X], 1);
    after((&[A, A, B], &[X, Y, Z]), &[B, A, A], &[Z, X, Y], 0);
    // Chords, capitals and line ends are no other words.
    after(
        (&[A, B], &[X, Y]),
        &["HOLD [G]on until\nthe evening falls"],
        &[Y],
        1,
    );
}

/// A part's words may be typed anew, one part after the other: it stays the same part, also without a Save between.
#[test]
fn sng_02_every_part_may_be_typed_anew_and_keeps_its_translation() {
    let mut editor = Editor::open(&c(&[A, B]), &c(&[X, Y]));
    let new = ["", "W", "We", "We wait", "We wait for you"];
    for t in new {
        let told = editor.types(&c(&[t, B]), &c(&[X, Y]));
        assert_eq!(told, (vec![X.into(), Y.into()], 0), "{t}");
    }
    for t in new {
        let told = editor.types(&c(&["We wait for you", t]), &c(&[X, Y]));
        assert_eq!(told, (vec![X.into(), Y.into()], 0), "{t}");
    }
    // And so may the translations, both at once too: the tab has the labels of the song.
    let told = editor.types(&c(&["We wait for you", "We wait for you"]), &c(&[Z, X]));
    assert_eq!(told, (vec![Z.into(), X.into()], 0));
}

/// What is kept while a part without a translation is there may be that part's: a new part does not get it. Has every part one,
/// then the label is back, and it is that part's again.
#[test]
fn sng_02_a_kept_translation_goes_to_no_new_part_while_another_misses_one() {
    let mut editor = Editor::open(&c(&[A, B]), &c(&[X, ""]));
    editor.save(&c(&[B]), &c(&[X, ""]));
    let (_, dutch) = editor.reopen();
    assert_eq!(editor.types(&c(&[B, D]), &dutch), (vec!["".into(); 2], 1));
    let mut editor = Editor::open(&c(&[A, B]), &c(&[X, Y]));
    editor.save(&c(&[A]), &c(&[X, Y]));
    let (_, dutch) = editor.reopen();
    let told = editor.types(&c(&[A, B]), &dutch);
    assert_eq!(told, (vec![X.into(), Y.into()], 0));
}

/// The user may give a translation to the other part: the tab has the song's labels, and the song did not change.
#[test]
fn sng_02_translations_that_change_places_in_the_tab_change_parts() {
    let mut editor = Editor::open(&c(&[A, B]), &c(&[X, Y]));
    let told = editor.types(&c(&[A, B]), &c(&[Y, X]));
    assert_eq!(told, (vec![Y.into(), X.into()], 0));
    // What is kept too: its empty label taken away, it stands where the part's own is.
    let mut editor = Editor::open(&c(&[A, B]), &c(&[X, ""]));
    editor.save(&c(&[B]), &c(&[X, ""]));
    let (text, dutch) = editor.reopen();
    assert_eq!(dutch, format!("[Chorus]\n\n[Chorus]\n{X}"));
    editor.types(&text, &dutch);
    assert_eq!(editor.types(&text, &c(&[X])), (vec![X.into()], 0));
}

/// Every state between two texts, as Backspace and typing make them, from the end of what changes.
fn typing(before: &str, at: usize, gone: usize, new: &str) -> Vec<String> {
    let (head, rest) = before.split_at(at + gone);
    let mut states: Vec<String> = (0..=gone)
        .map(|n| format!("{}{rest}", &head[..head.len() - n]))
        .collect();
    let start = &before[..at];
    states.extend((1..=new.len()).map(|n| format!("{start}{}{rest}", &new[..n])));
    states
}

/// Letter by letter, through texts in which a heading is half there: no state shows a translation with another part's
/// words, the end is right, and taken back everything is as it was. Also when each state is saved.
#[test]
fn sng_02_letter_by_letter_no_state_shows_a_translation_with_another_part() {
    let (whole, dutch) = (c(&[A, B]), c(&[X, Y]));
    let first = c(&[A]).len() + 2;
    let other = format!("[Chorus]\n{D}\n\n");
    let out = typing(&whole, 0, first, "");
    let put = typing(&whole, 0, 0, &other);
    let between = typing(&whole, first, 0, &other);
    for (states, wanted, named) in [
        (out, vec![Y], 1),
        (put, vec!["", X, Y], 0),
        (between, vec![X, "", Y], 0),
    ] {
        for save in [false, true] {
            let mut editor = Editor::open(&whole, &dutch);
            for text in states.iter().chain(states.iter().rev()).chain(&states) {
                let (song, named) = editor.read(text, &dutch);
                if save {
                    editor.library.songs.insert("s".into(), song.clone());
                }
                let mut shown = 0;
                for part in &song.parts {
                    let has = part.translations.get("Dutch").map_or("", String::as_str);
                    shown += usize::from(!has.is_empty());
                    let (own, not) = if has == X { (A, B) } else { (B, A) };
                    // Its own words, or what is left or typed of them; never another's alone.
                    let other = part.text.contains(not) || part.text.contains(D);
                    let wrong = other && !part.text.contains(own);
                    assert!(
                        has.is_empty() || !wrong,
                        "{text:?}: {has:?} with {:?}",
                        part.text
                    );
                }
                assert!(shown == 2 || !named.is_empty(), "{text:?}: not said");
            }
            let told = editor.types(states.last().unwrap(), &dutch);
            let wanted: Vec<String> = wanted.iter().map(|w| w.to_string()).collect();
            assert_eq!(told, (wanted, named), "{save}");
            let told = editor.types(&whole, &dutch);
            assert_eq!(told, (vec![X.into(), Y.into()], 0), "taken back, {save}");
        }
    }
}

/// A song that was never saved has no library to know its parts from.
#[test]
fn sng_02_the_same_in_a_song_that_was_never_saved() {
    let start = || {
        let mut editor = Editor::default();
        for (text, dutch) in [
            (c(&[A]), c(&[""])),
            (c(&[A]), c(&[X])),
            (c(&[A, B]), c(&[X])),
        ] {
            editor.types(&text, &dutch);
        }
        editor
    };
    assert_eq!(start().types(&c(&[B]), &c(&[X])), (vec!["".into()], 1));
    assert_eq!(
        start().types(&c(&[B, A]), &c(&[X])),
        (vec!["".into(), X.into()], 0)
    );
    let mut editor = start();
    editor.types(&c(&[A, B]), &c(&[X, Y]));
    editor.types(&c(&[A]), &c(&[X, Y]));
    // Another one in the place of the first: it is not the first.
    assert_eq!(
        editor.types(&c(&[D, B]), &c(&[X, Y])).0[1],
        Y,
        "the second is back"
    );
    let mut editor = start();
    editor.types(&c(&[A, B]), &c(&[X, Y]));
    editor.types(&c(&[B]), &c(&[X, Y]));
    let told = editor.types(&c(&[B, D]), &c(&[X, Y]));
    assert_eq!(told, (vec![Y.into(), "".into()], 1));
}

/// After *Save* the tab stays as it was typed (SNG-05), so its n-th text need not be the n-th part's; what is typed on is
/// still read right. FIX-112 is the second.
#[test]
fn sng_02_after_save_the_tab_as_it_was_typed_is_still_read_right() {
    let mut editor = Editor::open(&c(&[A, B]), &c(&[X, Y]));
    let swapped = c(&[B, A]);
    editor.save(&swapped, &c(&[X, Y]));
    let more = format!("{X} nu");
    let told = editor.types(&swapped, &c(&[&more, Y]));
    assert_eq!(told, (vec![Y.into(), more], 0));

    let mut editor = Editor::open(&format!("[Bridge]\n{A}"), &format!("[Verse 2]\n{X}"));
    let given = format!("[Bridge]\n\n[Bridge]\n{X}");
    editor.save(&format!("[Bridge]\n{A}"), &given);
    let told = editor.types(&format!("[Bridge]\n{A}\n\n[Bridge]\n{B}"), &given);
    assert_eq!(told, (vec![X.into(), "".into()], 0));
}

/// A translation cut out and pasted back above the one typed in its place: the part keeps one, the other is kept and named.
#[test]
fn sng_02_a_translation_that_comes_back_beside_the_new_one_is_not_lost() {
    for (tab, own, kept) in [([X, Z], Z, X), ([Z, X], Z, X)] {
        let mut editor = Editor::open(&c(&[A]), &c(&[X]));
        editor.types(&c(&[A]), "");
        editor.types(&c(&[A]), &c(&[Z]));
        let (song, named) = editor.read(&c(&[A]), &c(&tab));
        assert_eq!(
            (words(&song), named.len()),
            (vec![own.into()], 1),
            "{tab:?}"
        );
        assert_eq!(song.kept["Dutch"].len(), 1, "{tab:?}");
        assert_eq!(song.kept["Dutch"][0].1, kept, "{tab:?}");
    }
}

/// A chorus taken out and another put in its place, then a new translation typed over the old one, letter by letter or at
/// once: it is the new chorus's, not that of the one that is gone.
#[test]
fn sng_02_a_translation_typed_over_that_of_a_part_taken_out_goes_to_the_new_part() {
    let verse = |rest: &str| format!("[Verse 1]\n{A}\n\n{rest}");
    let dutch = |words: &str| format!("[Verse 1]\n{X}\n\n[Chorus]\n{words}");
    for letters in [false, true] {
        let mut editor = Editor::open(&verse(&c(&[B])), &dutch(Y));
        editor.types(&verse(""), &dutch(Y));
        let text = verse(&c(&[D]));
        assert_eq!(
            editor.types(&text, &dutch(Y)),
            (vec![X.into(), "".into()], 1),
            "not yet its own"
        );
        if letters {
            for words in typing(Y, 0, Y.len(), Z) {
                editor.types(&text, &dutch(&words));
            }
        }
        let told = editor.types(&text, &dutch(Z));
        assert_eq!(told, (vec![X.into(), Z.into()], 0), "{letters}");
        // One word of it changed is not another translation.
        let mut editor = Editor::open(&verse(&c(&[B])), &dutch(Y));
        editor.types(&verse(""), &dutch(Y));
        editor.types(&text, &dutch(Y));
        let told = editor.types(&text, &dutch(&format!("{Y} nu")));
        assert_eq!(told, (vec![X.into(), "".into()], 1));
    }
}

/// A word of the verse changed, then the chorus under it made a second verse, key by key, in the song and in the tab: on the
/// way both stand under one heading, and then under two of the same name. Also when every state is saved.
#[test]
fn sng_02_a_part_whose_words_changed_keeps_its_translation_when_the_next_is_renamed() {
    let song = |verse: &str, head: &str| format!("[Verse 1]\n{verse}\n\n{head}\n{D}\n{D} again");
    let dutch = |head: &str| format!("[Verse 1]\n{X}\n\n{head}\n{Z}");
    let heads = typing("[Chorus]", 1, 6, "Verse 2");
    for word in ["over", "upon", "all over", "", "over and over"] {
        for save in [false, true] {
            let verse = format!("{A}\n{B}");
            let mut editor = Editor::open(&song(&verse, "[Chorus]"), &dutch("[Chorus]"));
            let verse = verse.replace("over", word);
            editor.types(&song(&verse, "[Chorus]"), &dutch("[Chorus]"));
            let renamed = heads
                .iter()
                .map(|h| (song(&verse, h), dutch("[Chorus]")))
                .chain(heads.iter().map(|h| (song(&verse, "[Verse 2]"), dutch(h))));
            let mut told = (vec![], 0);
            for (text, tab) in renamed {
                if save {
                    editor.save(&text, &tab);
                }
                told = editor.types(&text, &tab);
                let second = told.0.get(1);
                assert!(second.is_none_or(|w| w != X), "{word:?}, {save}: {text}");
            }
            assert_eq!(told, (vec![X.into(), Z.into()], 0), "{word:?}, {save}");
        }
    }
}

/// Two parts emptied, the words of the second typed under the first: it is the second, so the other is a new part.
#[test]
fn sng_02_two_new_parts_are_never_one_part_of_before() {
    for (tab, own, named) in [(["", Y], Y, 0), ([X, Y], Y, 1)] {
        let mut editor = Editor::open(&c(&[A, B]), &c(&tab));
        for text in [["", B], ["", ""], [B, ""]] {
            editor.types(&c(&text), &c(&tab));
        }
        let told = editor.types(&c(&[B, D]), &c(&tab));
        assert_eq!(told, (vec![own.into(), "".into()], named), "{tab:?}");
    }
}

/// Any text after any other, also of parts and translations that are there twice, cut and pasted back or empty: every
/// translation in the tab is with a part or kept, as often as it is there.
#[test]
fn sng_02_no_translation_is_ever_lost() {
    let mut seed = 7u32;
    let mut any = move |n: usize| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as usize % n
    };
    for round in 0..4000 {
        let mut editor = Editor::default();
        let (mut text, mut dutch) = (String::new(), String::new());
        let mut before = Vec::new();
        for _ in 0..8 {
            let of = if any(2) == 0 {
                [A, B, D, ""]
            } else {
                [X, Y, Z, ""]
            };
            let pieces: Vec<(&str, &str)> = (0..any(5))
                .map(|_| (["Chorus", "Chorus", "Bridge"][any(3)], of[any(4)]))
                .collect();
            let all = pieces.iter().map(|(l, w)| format!("[{l}]\n{w}"));
            let all = all.collect::<Vec<_>>().join("\n\n");
            if of[0] == A {
                text = all;
            } else {
                dutch = all;
            }
            before.push(format!("{text}\n--\n{dutch}"));
            let (song, named) = editor.read(&text, &dutch);
            if any(4) == 0 {
                editor.library.songs.insert("s".into(), song.clone());
            }
            let kept = song.kept.get("Dutch").cloned().unwrap_or_default();
            for w in [X, Y, Z] {
                let there = dutch.matches(w).count();
                let shown = words(&song).iter().filter(|has| *has == w).count();
                let kept = kept.iter().filter(|k| k.1 == w).count();
                let case = || format!("round {round}, {w}:\n{}", before.join("\n====\n"));
                assert_eq!(there, shown + kept, "{}", case());
                assert!(kept == 0 || !named.is_empty(), "{}", case());
            }
        }
    }
}

/// Whatever is taken out, put in, moved, changed, saved and opened again, in any order: a translation is with the part it was
/// typed for or with none, and one that is with none is named. One that is kept while its part is gone may go to a new part, when
/// its label is back (SNG-02).
#[test]
fn sng_02_no_translation_is_ever_with_a_part_it_was_not_typed_for() {
    struct Piece {
        id: usize,
        label: &'static str,
        words: String,
    }
    // What was kept is the part's that has it, once its label is back: the user sees it there (SNG-02).
    let given = |parts: &[Piece], tab: &mut Vec<Piece>, song: &Song| {
        for (part, w) in parts.iter().zip(words(song)).filter(|p| !p.1.is_empty()) {
            let kept = |t: &&mut Piece| t.words == w && t.id == usize::MAX;
            if let Some(t) = tab.iter_mut().find(kept) {
                t.id = part.id;
            }
        }
    };
    let mut seed = 11u32;
    let mut any = move |n: usize| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as usize % n
    };
    let mut next = 0;
    let mut sentence = move || {
        next += 1;
        (0..5)
            .map(|n| format!("w{next}x{n}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let text = |pieces: &[Piece]| {
        let all = pieces.iter().map(|p| format!("{}:\n{}", p.label, p.words));
        all.collect::<Vec<_>>().join("\n\n")
    };
    let (mut right, mut held) = (0, 0);
    for round in 0..1500 {
        let mut editor = Editor::default();
        let (mut parts, mut tab): (Vec<Piece>, Vec<Piece>) = (vec![], vec![]);
        let mut steps = Vec::new();
        for id in 0..14 {
            let step = any(11);
            steps.push(step);
            let at = any(parts.len().max(1));
            match step {
                0..=2 => {
                    // A new part, and mostly its translation, at its place among those with its label.
                    let label = ["C", "C", "B"][any(3)];
                    let at = any(parts.len() + 1);
                    parts.insert(
                        at,
                        Piece {
                            id,
                            label,
                            words: sentence(),
                        },
                    );
                    let (song, _) = editor.read(&text(&parts), &text(&tab));
                    given(&parts, &mut tab, &song);
                    if any(4) > 0 {
                        // The tab gets the song's headings first: an empty one for each part that has no words there, at
                        // its place. Nobody can tell one empty heading from another.
                        tab.retain(|t| !t.words.is_empty() || t.label != label);
                        let same: Vec<usize> = parts
                            .iter()
                            .filter(|p| p.label == label)
                            .map(|p| p.id)
                            .collect();
                        for (n, new) in same.iter().enumerate() {
                            let there = |ids: &[usize]| {
                                let at = ids
                                    .iter()
                                    .filter_map(|i| tab.iter().position(|t| t.id == *i));
                                at.collect::<Vec<_>>()
                            };
                            if !there(&[*new]).is_empty() {
                                continue;
                            }
                            let next = there(&same[n + 1..]).into_iter().min();
                            let last = there(&same[..n]).into_iter().max().map(|at| at + 1);
                            let at = next.or(last).unwrap_or(0);
                            tab.insert(
                                at,
                                Piece {
                                    id: *new,
                                    label,
                                    words: String::new(),
                                },
                            );
                        }
                        editor.read(&text(&parts), &text(&tab));
                        let own = tab.iter_mut().find(|t| t.id == id).unwrap();
                        own.words = sentence();
                    }
                }
                3 if !parts.is_empty() => {
                    let gone = parts.remove(at);
                    if any(3) == 0 {
                        editor.read(&text(&parts), &text(&tab));
                        tab.retain(|t| t.id != gone.id);
                    }
                }
                4 if !parts.is_empty() => {
                    let part = parts.remove(at);
                    parts.insert(any(parts.len() + 1), part);
                }
                5 | 6 if !parts.is_empty() => {
                    let pieces = if step == 5 || tab.is_empty() {
                        &mut parts
                    } else {
                        &mut tab
                    };
                    let at = any(pieces.len());
                    let mut words: Vec<&str> = pieces[at].words.split(' ').collect();
                    if words.len() < 5 {
                        continue;
                    }
                    let new = sentence();
                    words[any(5)] = new.split(' ').next().unwrap();
                    pieces[at].words = words.join(" ");
                }
                7 => {
                    editor.save(&text(&parts), &text(&tab));
                }
                8 => {
                    let song = editor.save(&text(&parts), &text(&tab));
                    editor.reopen();
                    // The tab as it opens: each part's own, then what is kept, which is nobody's now.
                    let mut opened: Vec<Piece> = song
                        .parts
                        .iter()
                        .zip(&parts)
                        .zip(words(&song))
                        .map(|((_, p), w)| Piece {
                            id: p.id,
                            label: p.label,
                            words: w,
                        })
                        .collect();
                    for (label, w) in song.kept.get("Dutch").into_iter().flatten() {
                        let label = if label.to_string() == "C" { "C" } else { "B" };
                        opened.push(Piece {
                            id: usize::MAX,
                            label,
                            words: w.clone(),
                        });
                    }
                    tab = opened;
                }
                9 if parts.len() > 1 => {
                    // The words of two parts change places by cut and paste, the headings stay: the parts moved.
                    let other = any(parts.len());
                    if other == at || parts[other].label != parts[at].label {
                        continue;
                    }
                    let (one, two) = (parts[at].words.clone(), parts[other].words.clone());
                    for (k, words) in [(at, ""), (other, ""), (at, &two), (other, &one)] {
                        parts[k].words = words.to_string();
                        editor.read(&text(&parts), &text(&tab));
                    }
                    let id = parts[at].id;
                    parts[at].id = std::mem::replace(&mut parts[other].id, id);
                }
                10 if !tab.is_empty() => {
                    // A translation cut out and pasted back, anywhere.
                    let cut = tab.remove(any(tab.len()));
                    let (song, _) = editor.read(&text(&parts), &text(&tab));
                    given(&parts, &mut tab, &song);
                    // What was kept may have come in its place: then nobody can tell whose this one is.
                    let taken = tab.iter().any(|t| t.id == cut.id && !t.words.is_empty());
                    let id = if taken { usize::MAX } else { cut.id };
                    tab.insert(any(tab.len() + 1), Piece { id, ..cut });
                }
                _ => {}
            }
            let (song, named) = editor.read(&text(&parts), &text(&tab));
            let has = words(&song);
            given(&parts, &mut tab, &song);
            let case = || {
                format!(
                    "round {round}, steps {steps:?}\n{}\n--\n{}\n{has:?}",
                    text(&parts),
                    text(&tab)
                )
            };
            for (part, w) in parts.iter().zip(&has).filter(|(_, w)| !w.is_empty()) {
                let of = tab.iter().find(|t| t.words == *w).unwrap();
                let there = parts.iter().any(|p| p.id == of.id);
                assert!(
                    of.id == part.id || !there,
                    "{w} is not {}'s: {}",
                    part.words,
                    case()
                );
                right += usize::from(of.id == part.id);
            }
            for t in tab
                .iter()
                .filter(|t| !t.words.is_empty() && !has.contains(&t.words))
            {
                assert!(
                    named.iter().any(|l| l == t.label),
                    "{} is not named: {}",
                    t.words,
                    case()
                );
                held += usize::from(parts.iter().any(|p| p.id == t.id));
            }
        }
    }
    // It must not hold back what it knows: few of those whose part is there are with none.
    assert!(held * 100 < right, "{held} held back, {right} right");
}
