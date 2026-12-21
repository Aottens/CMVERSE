//! SNG-03: an arrangement is a line of labels; an empty one means the order of the text. An unknown label is named,
//! and so is a part that is never sung; neither stops saving. Made-up words only.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{CoreError, Library, PartLabel, Song};
use serde_json::{from_value, json};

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
