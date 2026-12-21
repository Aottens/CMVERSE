//! SNG-05, the text: a song's parts as one text and back. A line `[Verse 1]` (a part's name in brackets, English or
//! Dutch) or `V1:` (its short label and a colon) starts a part; chords typed `[G]` stay in the text (SNG-13).
//! Made-up words only.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{PartLabel, Song};
use serde_json::{from_value, json, Value};

fn song(parts: Value) -> Song {
    from_value(json!({"id": "s", "title": "Morning Over Water", "parts": parts})).unwrap()
}

/// The song's parts as (label, text), the way a test reads them best.
fn parts(song: &Song) -> Vec<(String, String)> {
    song.parts
        .iter()
        .map(|p| (p.label.to_string(), p.text.clone()))
        .collect()
}

fn typed(text: &str) -> Vec<(String, String)> {
    let mut s = song(json!([]));
    s.set_text(text);
    parts(&s)
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(l, t)| (l.to_string(), t.to_string()))
        .collect()
}

#[test]
fn sng_05_a_name_in_brackets_starts_a_part() {
    let text = "[Verse 1]\nThe morning comes\nover the water\n\n[Chorus]\nSing for the light\n\n[Bridge 2]\nHold on";
    assert_eq!(
        typed(text),
        pairs(&[
            ("V1", "The morning comes\nover the water"),
            ("C", "Sing for the light"),
            ("B2", "Hold on"),
        ])
    );
}

#[test]
fn sng_05_every_kind_has_its_english_name() {
    let text = "[Verse 3]\na\n[Chorus 2]\nb\n[Pre-chorus]\nc\n[Prechorus 2]\nd\n[Bridge]\ne\n[Tag]\nf\n[Intro]\ng\n[Ending]\nh\n[Outro 2]\ni\n[Other]\nj";
    assert_eq!(
        typed(text),
        pairs(&[
            ("V3", "a"),
            ("C2", "b"),
            ("P", "c"),
            ("P2", "d"),
            ("B", "e"),
            ("T", "f"),
            ("I", "g"),
            ("E", "h"),
            ("E2", "i"),
            ("O", "j"),
        ])
    );
}

#[test]
fn sng_05_dutch_names_start_parts() {
    let text = "[Couplet 1]\na\n[Vers 2]\nb\n[Refrein]\nc\n[Voorrefrein]\nd\n[Brug]\ne\n[Slot]\nf\n[Einde 2]\ng\n[Anders]\nh";
    assert_eq!(
        typed(text),
        pairs(&[
            ("V1", "a"),
            ("V2", "b"),
            ("C", "c"),
            ("P", "d"),
            ("B", "e"),
            ("E", "f"),
            ("E2", "g"),
            ("O", "h"),
        ])
    );
}

#[test]
fn sng_05_names_are_read_without_regard_to_capitals_spaces_or_a_missing_number() {
    let text = "  [verse]  \na\n[REFREIN 2]\nb\n[Verse3]\nc\n[ Chorus 4 ]\nd";
    assert_eq!(
        typed(text),
        pairs(&[("V1", "a"), ("C2", "b"), ("V3", "c"), ("C4", "d")])
    );
}

#[test]
fn sng_05_a_short_label_and_a_colon_starts_a_part() {
    let text = "V1:\nThe morning comes\nC:\nSing for the light\nc2:\nSing again\n  B:  \nHold on";
    assert_eq!(
        typed(text),
        pairs(&[
            ("V1", "The morning comes"),
            ("C", "Sing for the light"),
            ("C2", "Sing again"),
            ("B", "Hold on"),
        ])
    );
}

#[test]
fn sng_05_chords_are_kept_and_a_line_of_chords_is_text() {
    // `[C]` and `[E]` alone on a line are chords (SNG-13), not Chorus or Ending: only a name starts a part in brackets.
    let text =
        "[Verse 1]\n[G]      [D]\nThe [G]morning [D/F#]comes\n[C]\n[E]\nover the [*Coda]water";
    assert_eq!(
        typed(text),
        pairs(&[(
            "V1",
            "[G]      [D]\nThe [G]morning [D/F#]comes\n[C]\n[E]\nover the [*Coda]water"
        )])
    );
}

#[test]
fn sng_05_a_line_that_only_looks_like_a_label_is_text() {
    let text = "[Verse 1]\nV1: the first line\n[Chorus] once more\nRefrein\nChorus:\n[Verse 0]\n[Verse two]\n[Coda]";
    assert_eq!(
        typed(text),
        pairs(&[(
            "V1",
            "V1: the first line\n[Chorus] once more\nRefrein\nChorus:\n[Verse 0]\n[Verse two]\n[Coda]"
        )])
    );
}

#[test]
fn sng_05_blank_lines_inside_a_part_are_kept_and_at_its_ends_left_out() {
    // A blank line inside a part is the user's own slide break (SNG-06).
    let text = "\n\n[Verse 1]\n\nThe morning comes\n\nover the water\n   \n\n[Chorus]\nSing\n\n";
    assert_eq!(
        typed(text),
        pairs(&[("V1", "The morning comes\n\nover the water"), ("C", "Sing")])
    );
}

#[test]
fn sng_05_windows_line_ends_are_read_as_lines() {
    assert_eq!(
        typed("[Verse 1]\r\na\r\nb\r\n[Chorus]\r\nc\r\n"),
        pairs(&[("V1", "a\nb"), ("C", "c")])
    );
}

#[test]
fn sng_05_text_before_the_first_label_is_verse_1() {
    assert_eq!(
        typed("The morning comes\nover the water\n\n[Chorus]\nSing"),
        pairs(&[("V1", "The morning comes\nover the water"), ("C", "Sing")])
    );
    assert_eq!(
        typed("Only words\nand no label"),
        pairs(&[("V1", "Only words\nand no label")])
    );
}

#[test]
fn sng_05_no_text_is_lost_an_empty_part_and_a_label_twice_are_kept() {
    let text = "[Chorus]\n[Verse 1]\nfirst\n[Verse 1]\nsecond";
    assert_eq!(
        typed(text),
        pairs(&[("C", ""), ("V1", "first"), ("V1", "second")])
    );
}

#[test]
fn sng_05_no_text_is_no_parts() {
    assert!(typed("").is_empty());
    assert!(typed("  \n\n ").is_empty());
    assert_eq!(song(json!([])).text(), "");
}

#[test]
fn sng_05_a_song_is_written_with_english_names_and_a_blank_line_between_parts() {
    let s = song(json!([
        {"label": "V1", "text": "The [G]morning comes\nover the [D]water\n\nand the light"},
        {"label": "C", "text": "Sing for the light"},
        {"label": "C2", "text": "Sing again"},
        {"label": "V2", "text": ""},
        {"label": "P", "text": "p"},
        {"label": "B2", "text": "b"},
        {"label": "T", "text": "t"},
        {"label": "I", "text": "i"},
        {"label": "E", "text": "e"},
        {"label": "O3", "text": "o"}
    ]));
    assert_eq!(
        s.text(),
        "[Verse 1]\nThe [G]morning comes\nover the [D]water\n\nand the light\n\n[Chorus]\nSing for the light\n\n\
         [Chorus 2]\nSing again\n\n[Verse 2]\n\n[Pre-chorus]\np\n\n[Bridge 2]\nb\n\n[Tag]\nt\n\n[Intro]\ni\n\n\
         [Ending]\ne\n\n[Other 3]\no"
    );
}

#[test]
fn sng_05_a_song_to_text_and_back_is_the_same_song() {
    let original = song(json!([
        {"label": "V1", "text": "The [G]morning comes\nover the [D]water\n\nand the light"},
        {"label": "C", "text": "[G]   [C]\nSing for the light"},
        {"label": "V2", "text": ""},
        {"label": "V1", "text": "first again"},
        {"label": "E", "text": "e"}
    ]));
    let mut again = song(json!([]));
    again.set_text(&original.text());
    assert_eq!(again, original);
}

#[test]
fn sng_05_text_to_a_song_and_back_writes_the_full_names() {
    let mut s = song(json!([]));
    s.set_text("v1:\nThe morning\n[refrein]\nSing\n[Couplet 2]\nThe evening");
    assert_eq!(
        s.text(),
        "[Verse 1]\nThe morning\n\n[Chorus]\nSing\n\n[Verse 2]\nThe evening"
    );
}

#[test]
fn sng_05_new_text_keeps_a_parts_translations_by_label_and_the_rest_of_the_song() {
    let mut s: Song = from_value(json!({
        "id": "s", "title": "Morning Over Water", "authors": ["A. Maker"],
        "arrangements": {"Standard": "V1 C V1"},
        "parts": [
            {"label": "V1", "text": "The morning", "translations": {"Dutch": "De morgen"}},
            {"label": "C", "text": "Sing", "translations": {"Dutch": "Zing"}}
        ]
    }))
    .unwrap();
    s.set_text("[Verse 1]\nThe morning comes\n\n[Verse 2]\nThe evening");
    assert_eq!(s.parts[0].translations["Dutch"], "De morgen");
    assert!(s.parts[1].translations.is_empty());
    assert_eq!(s.parts.len(), 2);
    assert_eq!(s.title, "Morning Over Water");
    assert_eq!(s.authors, ["A. Maker"]);
    assert_eq!(s.arrangements["Standard"], "V1 C V1");
    assert_eq!(s.parts[1].label, "V2".parse::<PartLabel>().unwrap());
}
