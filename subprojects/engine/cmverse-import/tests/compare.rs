//! SNG-16: new, the same or changed.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::collections::BTreeMap;
use std::time::Instant;

use cmverse_core::Song;
use cmverse_import::{read, Differs, Is, Known, Verdict};

const HARBOUR: &str = "Lamps Along the Harbour\n\n[Verse 1]\nThe [G]lamps along the harbour burn\nfor every boat\n\n[Chorus]\nCome home, come home\n";

fn song(id: &str, text: &str) -> Song {
    let mut song = read("x.txt", text.as_bytes()).unwrap().remove(0).song;
    song.id = id.into();
    song
}

fn judge(library: &[Song], new: &Song) -> Verdict {
    let songs: BTreeMap<String, Song> = library.iter().map(|s| (s.id.clone(), s.clone())).collect();
    Known::new(&songs).judge(new)
}

#[test]
fn sng_16_a_song_that_is_not_there_is_new() {
    let v = judge(
        &[song("a", HARBOUR)],
        &song("", "Bread\n\n[Verse 1]\nBread for the road and a coat\n"),
    );
    assert_eq!((v.is, v.against, v.same_title), (Is::New, None, None));
}

#[test]
fn sng_16_the_same_file_is_the_same() {
    let v = judge(&[song("a", HARBOUR)], &song("", HARBOUR));
    assert_eq!(
        (v.is, v.against.as_deref()),
        (Is::Same { nearly: false }, Some("a"))
    );
}

#[test]
fn sng_16_capitals_accents_punctuation_breaks_and_names_of_parts_make_no_difference() {
    let other = "LAMPS along the hárbour\n\n[Bridge]\nCome home... come home!\n\n[Verse 4]\nthe [G]lamps along the harbour\n\nburn for every boat\n";
    let v = judge(&[song("a", HARBOUR)], &song("", other));
    assert_eq!(
        (v.is, v.against.as_deref()),
        (Is::Same { nearly: true }, Some("a"))
    );
}

#[test]
fn sng_16_other_words_chords_and_fields_are_named() {
    let yours = song("a", HARBOUR);
    let mut new = song(
        "",
        &HARBOUR
            .replace("[G]", "[A]")
            .replace("every boat", "each small boat"),
    );
    new.key = Some("A".into());
    let v = judge(&[yours], &new);
    assert_eq!(v.against.as_deref(), Some("a"));
    assert_eq!(
        v.is,
        Is::Changed(vec![Differs::Key, Differs::Words, Differs::Chords])
    );
}

#[test]
fn sng_16_what_the_file_does_not_give_is_no_difference() {
    let mut yours = song("a", HARBOUR);
    yours.key = Some("G".into());
    yours.ccli = "9900001".into();
    yours.notes = "slowly".into();
    yours.authors = vec!["Testa Writer".into()];
    yours.other_titles = vec!["Harbour Lamps".into()];
    let named = HARBOUR
        .replace("Lamps Along the Harbour", "Harbour Lamps")
        .replace("[G]", "");
    let v = judge(&[yours], &song("", &named));
    assert_eq!(
        (v.is, v.against.as_deref()),
        (Is::Same { nearly: false }, Some("a"))
    );
}

#[test]
fn sng_16_the_number_decides_first() {
    let mut yours = song("a", HARBOUR);
    yours.ccli = "9900001".into();
    // The same number under another title.
    let mut new = song(
        "",
        &HARBOUR.replace("Lamps Along the Harbour", "Harbour Lights"),
    );
    new.ccli = "9900001".into();
    let v = judge(std::slice::from_ref(&yours), &new);
    assert_eq!((v.against.as_deref(), v.other_words), (Some("a"), false));
    assert_eq!(v.is, Is::Changed(vec![Differs::Title]));
    // The same number with other words: said.
    let mut new = song(
        "",
        "Harbour Lights\n\n[Verse 1]\nLampen langs de haven branden\n",
    );
    new.ccli = "9900001".into();
    let v = judge(std::slice::from_ref(&yours), &new);
    assert_eq!((v.against.as_deref(), v.other_words), (Some("a"), true));
    // Another number: another song, with a title that is there.
    let mut new = song("", HARBOUR);
    new.ccli = "9900002".into();
    let v = judge(&[yours], &new);
    assert_eq!((v.is, v.same_title.as_deref()), (Is::New, Some("a")));
}

#[test]
fn sng_16_a_title_alone_is_not_enough_and_five_words_are() {
    let yours = song("a", HARBOUR);
    let v = judge(
        std::slice::from_ref(&yours),
        &song(
            "",
            "Lamps Along the Harbour\n\n[Verse 1]\nQuite another song this one is\n",
        ),
    );
    assert_eq!((v.is, v.same_title.as_deref()), (Is::New, Some("a")));
    let v = judge(
        &[yours],
        &song(
            "",
            "Lamps Along the Harbour\n\n[Verse 1]\nNow the lamps along the harbour go out\n",
        ),
    );
    assert_eq!(v.against.as_deref(), Some("a"));
}

#[test]
fn sng_16_of_several_the_one_from_which_nothing_differs() {
    let near = song("a", &HARBOUR.replace("every boat", "each boat"));
    let same = song("b", HARBOUR);
    let v = judge(&[near, same], &song("", HARBOUR));
    assert_eq!(
        (v.against.as_deref(), v.others),
        (Some("b"), vec!["a".to_string()])
    );
}

#[test]
fn sng_16_order_and_translations() {
    let mut yours = song("a", HARBOUR);
    yours.arrangements.insert("Standard".into(), "V1 C".into());
    yours.arrangements.insert("Short".into(), "C V1 C".into());
    let mut new = song("", HARBOUR);
    new.arrangements
        .insert("Standard".into(), "C1 V1 C1".into());
    assert_eq!(
        judge(std::slice::from_ref(&yours), &new).is,
        Is::Same { nearly: false }
    );
    new.arrangements
        .insert("Standard".into(), "V1 C V1 C".into());
    assert_eq!(
        judge(std::slice::from_ref(&yours), &new).is,
        Is::Changed(vec![Differs::Order])
    );
    // Another word in a part is no other order; the same word and an order of its own is both.
    let mut new = song("", &HARBOUR.replace("every boat", "every ship"));
    new.arrangements.insert("Standard".into(), "V1 C".into());
    assert_eq!(
        judge(std::slice::from_ref(&yours), &new).is,
        Is::Changed(vec![Differs::Words])
    );
    new.arrangements.insert("Standard".into(), "V1 V1 C".into());
    assert_eq!(
        judge(std::slice::from_ref(&yours), &new).is,
        Is::Changed(vec![Differs::Words, Differs::Order])
    );
    let mut new = song("", HARBOUR);
    new.parts[1]
        .translations
        .insert("Dutch".into(), "Kom thuis, kom thuis".into());
    assert_eq!(
        judge(&[yours], &new).is,
        Is::Changed(vec![Differs::Translations])
    );
}

#[test]
fn sng_16_songs_of_one_import_are_compared_with_each_other() {
    let mut known = Known::default();
    assert_eq!(known.judge(&song("", HARBOUR)).is, Is::New);
    known.add(&song("0", HARBOUR));
    assert_eq!(
        known.judge(&song("", HARBOUR)).against.as_deref(),
        Some("0")
    );
}

#[test]
fn sng_18_a_thousand_songs_against_ten_thousand_are_compared_in_seconds() {
    let made = |i: usize| {
        let word = |k: usize| format!("w{}", (i * 31 + k * 17) % 5000);
        let line = |l: usize| {
            (0..8)
                .map(|k| word(l * 8 + k))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let text = (0..24).map(line).collect::<Vec<_>>().join("\n");
        song(
            &format!("s{i}"),
            &format!("Song {}\n\n[Verse 1]\n{text}\n", i % 3000),
        )
    };
    let library: BTreeMap<String, Song> = (0..10_000).map(|i| (format!("s{i}"), made(i))).collect();
    let new: Vec<Song> = (9_500..10_500).map(made).collect();
    let began = Instant::now();
    let known = Known::new(&library);
    let there = new
        .iter()
        .filter(|s| known.judge(s).against.is_some())
        .count();
    let took = began.elapsed().as_secs_f32();
    assert!(there >= 500, "{there}");
    assert!(took < 5.0, "{took} s");
}

#[test]
fn sng_16_authors_copyright_tempo_a_number_and_chords_alone() {
    let mut yours = song("a", HARBOUR);
    yours.authors = vec!["Testa Writer".into()];
    let mut new = song("", &HARBOUR.replace("[G]", "[C]"));
    new.authors = vec!["Probe Poet".into()];
    new.copyright = "2020 Example Songs".into();
    new.ccli = "9900001".into();
    new.tempo = Some(80);
    let v = judge(&[yours], &new);
    assert_eq!(
        v.is,
        Is::Changed(vec![
            Differs::Authors,
            Differs::Copyright,
            Differs::Number,
            Differs::Tempo,
            Differs::Chords
        ])
    );
}

/// An order the file states is compared, also when it is the one the text is written in; one it does not state is not.
#[test]
fn sng_16_an_order_that_is_as_written_is_compared_when_the_file_states_it() {
    let lyrics = "[V1]\n Lamps along the harbour burn for every boat\n[C]\n Come home, come home\n[V2]\n The wind may turn";
    let file = |order: &str| {
        let xml = format!("<song><title>Lamps</title>{order}<lyrics>{lyrics}</lyrics></song>");
        read("x", xml.as_bytes()).unwrap().remove(0).song
    };
    let mut yours = file("");
    yours.id = "a".into();
    let plain = yours.clone();
    yours
        .arrangements
        .insert("Standard".into(), "V1 C V2 C".into());
    let stated = file("<presentation>V1 C V2</presentation>");
    assert_eq!(
        judge(&[yours.clone()], &stated).is,
        Is::Changed(vec![Differs::Order])
    );
    assert_eq!(judge(&[plain], &stated).is, Is::Same { nearly: false });
    assert_eq!(judge(&[yours], &file("")).is, Is::Same { nearly: false });
}
