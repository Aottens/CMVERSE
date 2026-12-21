//! SNG-01: a song with every field, only the title needed, and an id that never changes and is never used again.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{CoreError, Library, Service, Show, Song};
use serde_json::{from_value, json, to_value};

fn song(id: &str, title: &str) -> Song {
    from_value(json!({"id": id, "title": title})).unwrap()
}

#[test]
fn sng_01_a_song_needs_only_its_title() {
    let one = song("s1", "Morning Over Water");
    assert_eq!(one.title, "Morning Over Water");
    assert!(one.parts.is_empty() && one.arrangements.is_empty());
    assert!(one.other_titles.is_empty() && one.authors.is_empty() && one.tags.is_empty());
    assert_eq!(
        (
            one.copyright.as_str(),
            one.ccli.as_str(),
            one.language.as_str()
        ),
        ("", "", "")
    );
    assert_eq!((one.key, one.tempo, one.layout), (None, None, None));
    assert_eq!(one.notes, "");
    // What is empty is left out when it is written, so a song stays as small as it was typed.
    assert_eq!(
        to_value(song("s1", "Morning Over Water")).unwrap(),
        json!({"id": "s1", "title": "Morning Over Water"})
    );
}

#[test]
fn sng_01_every_field_is_kept() {
    let all = json!({
        "id": "s2",
        "title": "Harbour Light",
        "other_titles": ["The Light on the Harbour"],
        "authors": ["A. Maker", "B. Writer"],
        "copyright": "2026 Made-up Music",
        "ccli": "1234567",
        "language": "en",
        "key": "Bb",
        "tempo": 72,
        "tags": ["evening", "quiet"],
        "notes": "Slow the last chorus.",
        "layout": "lower-third",
        "parts": [{"label": "V1", "text": "A light on the harbour"}],
        "arrangements": {"Standard": "V1"}
    });
    let song: Song = from_value(all.clone()).unwrap();
    assert_eq!(song.other_titles, ["The Light on the Harbour"]);
    assert_eq!(song.authors, ["A. Maker", "B. Writer"]);
    assert_eq!(song.ccli, "1234567");
    assert_eq!(song.tempo, Some(72));
    assert!(song.tags.contains("quiet"));
    assert_eq!(song.layout.as_deref(), Some("lower-third"));
    assert_eq!(to_value(&song).unwrap(), all);
}

#[test]
fn sng_01_a_song_without_a_title_is_refused() {
    assert!(from_value::<Song>(json!({"id": "s3"})).is_err());
    let mut library = Library::default();
    for blank in ["", "   "] {
        assert_eq!(library.add_song(song("s3", blank)), Err(CoreError::NoTitle));
    }
    assert!(library.songs.is_empty());
}

#[test]
fn sng_01_an_id_is_never_used_again() {
    let mut library = Library::default();
    library.add_song(song("s4", "First")).unwrap();
    assert_eq!(
        library.add_song(song("s4", "Second")),
        Err(CoreError::IdUsed("s4".into())),
        "an id that is there"
    );
    assert_eq!(library.songs["s4"].title, "First");
    library.remove_song("s4");
    assert!(library.songs.is_empty());
    assert!(library.gone.contains("s4"));
    assert_eq!(
        library.add_song(song("s4", "Third")),
        Err(CoreError::IdUsed("s4".into())),
        "an id that was there"
    );
    // What is gone is written with the library, so it is known after a start.
    let back: Library = from_value(to_value(&library).unwrap()).unwrap();
    assert!(back.gone.contains("s4"));
    // A library that never lost anything writes no `gone`.
    assert!(to_value(Library::default()).unwrap().get("gone").is_none());
}

#[test]
fn lay_08_a_removed_layout_cmverse_begins_with_is_not_begun_again() {
    let mut library = Library::default();
    library.begin();
    library.looks.clear(); // no look uses a layout now, so each may go
    let mut show = Show::new(library, Service::default()).unwrap();
    show.delete_layout("full-text").unwrap();
    let mut library = show.library().clone();
    assert!(library.gone.contains("full-text"));
    library.begin();
    assert!(!library.layouts.contains_key("full-text"));
    // A layout saved again under that id is there once more (LAY-08), and no longer gone.
    let mut show = Show::new(library, Service::default()).unwrap();
    let layout = show.library().layouts["title"].clone();
    show.save_layout(cmverse_core::Layout {
        id: "full-text".into(),
        ..layout
    })
    .unwrap();
    assert!(!show.library().gone.contains("full-text"));
    assert!(show.library().layouts.contains_key("full-text"));
}
