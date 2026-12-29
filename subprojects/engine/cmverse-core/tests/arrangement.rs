//! SNG-03: an arrangement is a line of labels; an empty one means the order of the text. An unknown label is named,
//! and so is a part that is never sung; neither stops saving. Made-up words only.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{CoreError, Library, PartLabel, Song};
use serde_json::{from_value, json, Value};

fn song(arrangement: &str) -> Song {
    from_value(json!({"id": "s", "title": "Morning Over Water",
        "parts": [
            {"label": "V1", "text": "The morning"},
            {"label": "C", "text": "Sing"},
            {"label": "V2", "text": "The evening"},
            {"label": "B", "text": "Hold on"}
        ],
        "arrangements": {"Standard": arrangement}}))
    .unwrap()
}

fn label(s: &str) -> PartLabel {
    s.parse().unwrap()
}

#[test]
fn sng_03_a_line_with_every_part_names_nothing() {
    assert!(song("").check_arrangement("V1 C V2 C B C C").is_empty());
    assert!(song("").check_arrangement("v1 c v2 b").is_empty());
}

#[test]
fn sng_03_an_empty_line_is_the_order_of_the_text_and_names_nothing() {
    assert!(song("").check_arrangement("").is_empty());
    assert!(song("").check_arrangement("   ").is_empty());
}

#[test]
fn sng_03_an_unknown_label_is_named() {
    assert_eq!(
        song("").check_arrangement("V1 C V2 V3 B hello"),
        [
            CoreError::NoPart(label("V3")),
            CoreError::NotALabel("hello".to_string())
        ]
    );
}

#[test]
fn sng_03_a_part_never_sung_is_named() {
    let named = song("").check_arrangement("V1 C V1 C");
    assert_eq!(
        named,
        [
            CoreError::NeverSung(label("V2")),
            CoreError::NeverSung(label("B"))
        ]
    );
    assert_eq!(named[0].to_string(), "V2 is not sung in this arrangement.");
}

#[test]
fn sng_03_each_is_named_once_unknown_labels_first() {
    assert_eq!(
        song("").check_arrangement("V1 X C X V9 V2 V9"),
        [
            CoreError::NotALabel("X".to_string()),
            CoreError::NoPart(label("V9")),
            CoreError::NeverSung(label("B"))
        ]
    );
}

#[test]
fn sng_03_neither_stops_saving_and_the_line_is_kept_as_typed() {
    let s = song("V1 V9 C");
    assert!(!s.check_arrangement(&s.arrangements["Standard"]).is_empty());
    let mut library = Library::default();
    library.add_song(s).unwrap();
    assert_eq!(library.songs["s"].arrangements["Standard"], "V1 V9 C");
}

/// A song whose text has the chorus twice, `later` the second time.
fn twice(first: Value, later: Value) -> Song {
    let part = |label: &str, mut p: Value| {
        p["label"] = json!(label);
        p
    };
    from_value(json!({"id": "s", "title": "Morning Over Water", "parts": [
        {"label": "V1", "text": "The morning"},
        part("C", first),
        {"label": "V2", "text": "The evening"},
        part("C", later)
    ]}))
    .unwrap()
}

fn later(label_: &str, name: &str, free: &str) -> CoreError {
    CoreError::LaterPart {
        label: label(label_),
        name: name.into(),
        free: label(free),
    }
}

/// FIX-110: a label means the first part with it; the later one with other words is not sung, and that is said.
#[test]
fn sng_03_a_later_part_with_the_label_and_other_words_is_named() {
    let song = twice(json!({"text": "Sing"}), json!({"text": "Sing again"}));
    let named = song.check_arrangement("V1 C V2 C");
    assert_eq!(named, [later("C", "Chorus 2", "C2")]);
    assert_eq!(
        named[0].to_string(),
        "A later C with other words is not sung: give it its own label, such as Chorus 2, sung with C2."
    );
    // The order of the text sings both.
    assert!(song.check_arrangement("").is_empty());
    assert!(song.check_arrangement("  ").is_empty());
    // A label that is not in the line is not sung at all: that is one note, not two.
    assert_eq!(
        song.check_arrangement("V1 V2"),
        [CoreError::NeverSung(label("C"))]
    );
    // With the label that the note gave, both are sung.
    let mut renamed = song.clone();
    renamed.set_text("[Verse 1]\na\n[Chorus]\nSing\n[Verse 2]\nb\n[Chorus 2]\nSing again");
    assert!(renamed.check_arrangement("V1 C V2 C2").is_empty());
}

/// What counts as other words: words of the later part that the first does not have, in any language, as the search compares them.
#[test]
fn sng_03_other_words_are_words_not_chords_breaks_or_capitals() {
    let first =
        json!({"text": "[G]Sing, for the night\nis behind us", "translations": {"Dutch": "Zing"}});
    let same = [
        json!({"text": "Sing, for the night\nis behind us", "translations": {"Dutch": "Zing"}}),
        json!({"text": "[D]sing for [A]the night\n\nis behind us!"}),
        json!({"text": "Sing for\n/\nthe night is behind us\n[*2x]", "translations": {"Dutch": "[C]zing."}}),
        // A label alone says the same part again.
        json!({"text": ""}),
        json!({"text": "[G] [D]", "translations": {"Dutch": ""}}),
    ];
    for part in same {
        let song = twice(first.clone(), part.clone());
        assert!(song.check_arrangement("V1 C V2 C").is_empty(), "{part}");
    }
    let other = [
        json!({"text": "Sing, for the night is behind me"}),
        json!({"text": "Sing, for the night"}),
        json!({"text": "Sing, for the night is behind us", "translations": {"Dutch": "Zing nu"}}),
        // A translation the first does not have would be on no screen.
        json!({"text": "Sing, for the night is behind us", "translations": {"Frisian": "Sjong"}}),
        json!({"text": "", "translations": {"Dutch": "Zing nu"}}),
    ];
    for part in other {
        let song = twice(first.clone(), part.clone());
        assert_eq!(
            song.check_arrangement("V1 C V2 C"),
            [later("C", "Chorus 2", "C2")],
            "{part}"
        );
    }
}

/// The label given is free: no part has it and no translation is kept under it. Each label is named once, after the other notes.
#[test]
fn sng_03_the_label_given_to_a_later_part_is_free() {
    let mut song = twice(json!({"text": "Sing"}), json!({"text": "Sing again"}));
    song.set_text(
        "[Verse 1]\na\n[Chorus]\nb\n[Chorus]\nc\n[Chorus]\nd\n[Chorus 2]\ne\n[Verse 1]\nf\n[Verse 2]\ng",
    );
    song.set_translation_text("Dutch", "[Chorus 3]\nWeg");
    assert_eq!(
        song.check_arrangement("V1 C C2 V9"),
        [
            CoreError::NoPart(label("V9")),
            CoreError::NeverSung(label("V2")),
            later("V1", "Verse 3", "V3"),
            later("C", "Chorus 4", "C4")
        ]
    );
}
