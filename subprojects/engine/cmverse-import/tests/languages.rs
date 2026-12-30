//! SNG-17 with SNG-02: a translation of a file stands beside its own words on a box with two languages. Songs made up.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::expect_used
)]

use cmverse_core::{Command, Library, Service, Show, Song};
use serde_json::{from_value, json};

/// An OpenLyrics song with these verses: name, language, lines.
fn song(order: &str, verses: &[(&str, &str, &[&str])]) -> Song {
    let verses: String = verses
        .iter()
        .map(|(name, lang, lines)| {
            let lines = lines.join("<br/>");
            format!("<verse name=\"{name}\" lang=\"{lang}\"><lines>{lines}</lines></verse>")
        })
        .collect();
    let xml = format!(
        "<song xmlns=\"http://openlyrics.info/namespace/2009/song\" version=\"0.9\"><properties><titles><title>T</title></titles>\
         <verseOrder>{order}</verseOrder></properties><lyrics>{verses}</lyrics></song>"
    );
    let mut all = cmverse_import::read("t.xml", xml.as_bytes()).unwrap();
    all.remove(0).song
}

/// What each Go brings on a box with English and Dutch: the words and the translation under them.
fn shown(mut song: Song) -> Vec<(String, String)> {
    song.id = "a".into();
    let mut library: Library = from_value(json!({
        "layouts": {"two": {"id": "two", "name": "Two", "width": 100, "height": 50,
            "boxes": [{"x": 0, "y": 0, "w": 100, "h": 50, "content": "slide", "languages": "under_each_other"}]}},
        "looks": {"l": {"id": "l", "name": "L", "leading": "room", "screens": {"room": "two"}, "second_language": "Dutch"}}
    }))
    .unwrap();
    library.songs.insert(song.id.clone(), song);
    let service: Service = from_value(json!({"id": "s", "name": "S", "look": "l",
        "items": [{"id": "a", "kind": "song", "song": "a"}]}))
    .unwrap();
    let mut show = Show::new(library, service).unwrap();
    show.break_songs(&mut |_, _| true);
    let count = show.slides(&show.service().items[0]).len();
    (0..count)
        .map(|i| {
            let now = 1000 * (i as u64 + 1);
            show.apply(now, Command::Go).unwrap();
            let scene = show.scene("room").unwrap();
            let b = &scene.slide.unwrap().boxes[0];
            let second = b.second.as_ref().map_or("", |s| s.text.as_str());
            (b.text.clone(), second.to_string())
        })
        .collect()
}

fn pairs(all: &[(&str, &str)]) -> Vec<(String, String)> {
    all.iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

const ONE: (&str, &str, &[&str]) = ("v1a", "en", &["First light", "on the quay"]);
const TWO: (&str, &str, &[&str]) = ("v1b", "en", &["Last boat", "to the shore"]);
const EEN: (&str, &str, &[&str]) = ("v1a", "nl", &["Eerste licht", "op de kade"]);
const TWEE: (&str, &str, &[&str]) = ("v1b", "nl", &["Laatste boot", "naar de wal"]);

/// FIX-136: halves with other languages stay apart, and each translation stays with its own words.
#[test]
fn sng_17_openlyrics_a_translation_of_one_half_stays_with_that_half() {
    for order in ["", "v1a v1b", "v1"] {
        let song_of = |verses| song(order, verses);
        let second = song_of(&[ONE, TWO, TWEE]);
        assert_eq!(second.parts.len(), 2, "{order}");
        assert_eq!(
            shown(second),
            pairs(&[
                ("First light\non the quay", ""),
                ("Last boat\nto the shore", "Laatste boot\nnaar de wal"),
            ]),
            "{order}"
        );
        let first = song_of(&[ONE, TWO, EEN]);
        assert_eq!(
            shown(first),
            pairs(&[
                ("First light\non the quay", "Eerste licht\nop de kade"),
                ("Last boat\nto the shore", ""),
            ]),
            "{order}"
        );
    }
}

/// A translation without words is none.
#[test]
fn sng_17_openlyrics_an_empty_translation_does_not_join_halves() {
    let empty = ("v1a", "nl", &[""][..]);
    let song = song("v1a v1b", &[ONE, TWO, empty, TWEE]);
    assert_eq!(
        shown(song),
        pairs(&[
            ("First light\non the quay", ""),
            ("Last boat\nto the shore", "Laatste boot\nnaar de wal"),
        ])
    );
}

#[test]
fn sng_17_openlyrics_halves_with_the_same_languages_are_one_part() {
    let long = (
        "v1a",
        "nl",
        &["Eerste licht", "op de kade", "van de haven"][..],
    );
    let song = song("v1a v1b", &[ONE, TWO, long, TWEE]);
    assert_eq!(song.parts.len(), 1);
    assert_eq!(
        shown(song),
        pairs(&[
            (
                "First light\non the quay",
                "Eerste licht\nop de kade\nvan de haven"
            ),
            ("Last boat\nto the shore", "Laatste boot\nnaar de wal"),
        ])
    );
}
