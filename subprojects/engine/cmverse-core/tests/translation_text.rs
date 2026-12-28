//! SNG-02, the text: a language's text has the song's labels, and a part's translation is the text under its label
//! there. A label the song lacks is named and does not stop saving, and what is under it is kept. The tab per language is the editor's (VSA-04f).
//! Made-up words only.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{CoreError, PartLabel, Song};
use serde_json::{from_value, json, to_value};

fn song() -> Song {
    from_value(json!({"id": "s", "title": "Morning Over Water", "parts": [
        {"label": "V1", "text": "The morning comes\nover the water", "translations": {"German": "Der Morgen kommt"}},
        {"label": "C", "text": "Sing for the light"},
        {"label": "V2", "text": "The evening falls"}
    ]}))
    .unwrap()
}

fn label(s: &str) -> PartLabel {
    s.parse().unwrap()
}

/// The part's translation in that language, or "" when it has none.
fn of(song: &Song, part: usize, language: &str) -> String {
    song.parts[part]
        .translations
        .get(language)
        .cloned()
        .unwrap_or_default()
}

#[test]
fn sng_02_the_text_under_a_label_is_that_parts_translation() {
    let mut s = song();
    let named = s.set_translation_text(
        "Dutch",
        "[Couplet 1]\nDe morgen komt\nover het water\n\nC:\nZing voor het licht",
    );
    assert!(named.is_empty());
    assert_eq!(of(&s, 0, "Dutch"), "De morgen komt\nover het water");
    assert_eq!(of(&s, 1, "Dutch"), "Zing voor het licht");
    assert!(!s.parts[2].translations.contains_key("Dutch"));
    // Another language stays as it was, and so does the song's own text.
    assert_eq!(of(&s, 0, "German"), "Der Morgen kommt");
    assert_eq!(s.parts[0].text, "The morning comes\nover the water");
}

#[test]
fn sng_02_a_label_the_song_lacks_is_named_and_the_rest_is_kept() {
    let mut s = song();
    let named = s.set_translation_text(
        "Dutch",
        "[Refrein]\nZing voor het licht\n\n[Bridge]\nHoud vol\n\n[Verse 3]\nNog een\n\n[Brug]\nNog eens",
    );
    // Each label once, in the order typed.
    assert_eq!(
        named,
        [
            CoreError::NoPart(label("B")),
            CoreError::NoPart(label("V3"))
        ]
    );
    assert_eq!(named[0].to_string(), "This song has no B.");
    assert_eq!(of(&s, 1, "Dutch"), "Zing voor het licht");
}

#[test]
fn sng_02_a_language_typed_again_replaces_what_it_had() {
    let mut s = song();
    s.set_translation_text("Dutch", "[Verse 1]\nDe morgen\n\n[Chorus]\nZing");
    s.set_translation_text("Dutch", "[Chorus]\nZing nu");
    assert!(!s.parts[0].translations.contains_key("Dutch"));
    assert_eq!(of(&s, 1, "Dutch"), "Zing nu");
    // A label with no text under it is no translation.
    s.set_translation_text("Dutch", "[Chorus]\n\n[Verse 2]\n  ");
    assert!(s
        .parts
        .iter()
        .all(|p| !p.translations.contains_key("Dutch")));
    assert_eq!(of(&s, 0, "German"), "Der Morgen kommt");
}

#[test]
fn sng_02_chords_and_blank_lines_in_a_translation_are_kept() {
    let mut s = song();
    s.set_translation_text("Dutch", "[Verse 1]\nDe [G]morgen komt\n\nover het [D]water");
    assert_eq!(of(&s, 0, "Dutch"), "De [G]morgen komt\n\nover het [D]water");
}

#[test]
fn sng_02_a_languages_text_has_every_label_of_the_song() {
    let mut s = song();
    s.set_translation_text(
        "Dutch",
        "[Verse 1]\nDe morgen komt\nover het water\n\n[Verse 2]\nDe avond valt",
    );
    assert_eq!(
        s.translation_text("Dutch"),
        "[Verse 1]\nDe morgen komt\nover het water\n\n[Chorus]\n\n[Verse 2]\nDe avond valt"
    );
    assert_eq!(
        s.translation_text("French"),
        "[Verse 1]\n\n[Chorus]\n\n[Verse 2]"
    );
}

#[test]
fn sng_02_a_languages_text_and_back_is_the_same_song() {
    let mut s = song();
    s.set_translation_text(
        "Dutch",
        "[Verse 1]\nDe [G]morgen\n\nkomt\n\n[Verse 2]\nDe avond valt",
    );
    let before = s.clone();
    let named = s.set_translation_text("Dutch", &before.translation_text("Dutch"));
    assert!(named.is_empty());
    assert_eq!(s, before);
}

#[test]
fn sng_02_a_label_typed_twice_goes_to_the_parts_with_it_in_order() {
    let mut s: Song = from_value(json!({"id": "s", "title": "Morning Over Water", "parts": [
        {"label": "V1", "text": "first"},
        {"label": "C", "text": "Sing"},
        {"label": "V1", "text": "first again"}
    ]}))
    .unwrap();
    let named = s.set_translation_text(
        "Dutch",
        "[Verse 1]\neerst\n\n[Verse 1]\nweer eerst\n\n[Verse 1]\nte veel",
    );
    assert_eq!(of(&s, 0, "Dutch"), "eerst");
    assert_eq!(of(&s, 2, "Dutch"), "weer eerst");
    // A third, where the song has two, is named: its text has no part to go to.
    assert_eq!(named, [CoreError::NoPart(label("V1"))]);
    // It is kept all the same, and named again each time.
    let before = s.clone();
    assert_eq!(
        s.set_translation_text("Dutch", &before.translation_text("Dutch")),
        named
    );
    assert_eq!(s, before);
}

#[test]
fn sng_02_new_song_text_keeps_the_translations_of_a_label_twice_in_order() {
    let mut s: Song = from_value(json!({"id": "s", "title": "Morning Over Water", "parts": [
        {"label": "V1", "text": "first", "translations": {"Dutch": "eerst"}},
        {"label": "V1", "text": "first again", "translations": {"Dutch": "weer eerst"}}
    ]}))
    .unwrap();
    let before = s.clone();
    s.set_text(&before.text());
    assert_eq!(s, before);
}

/// The song with its second verse called a bridge, whose Dutch is still under the old label.
fn renamed() -> Song {
    let mut s = song();
    s.set_translation_text("Dutch", "[Verse 1]\nDe morgen\n\n[Verse 2]\nDe avond valt");
    s.set_text(&s.text().replace("[Verse 2]", "[Bridge]"));
    s
}

#[test]
fn sng_02_a_translation_whose_label_is_gone_is_kept_and_is_no_parts() {
    let s = renamed();
    let dutch: Vec<String> = (0..3).map(|n| of(&s, n, "Dutch")).collect();
    assert_eq!(dutch, ["De morgen", "", ""]);
    assert_eq!(
        s.translation_text("Dutch"),
        "[Verse 1]\nDe morgen\n\n[Chorus]\n\n[Bridge]\n\n[Verse 2]\nDe avond valt"
    );
    // Another language has none, and what a new one begins with neither.
    assert_eq!(
        s.translation_text("French"),
        "[Verse 1]\n\n[Chorus]\n\n[Bridge]"
    );
    assert_eq!(of(&s, 0, "German"), "Der Morgen kommt");
    // It stays named, however often it is typed and saved.
    let mut again = s.clone();
    let named = again.set_translation_text("Dutch", &s.translation_text("Dutch"));
    assert_eq!(named, [CoreError::NoPart(label("V2"))]);
    assert_eq!(again, s);
}

#[test]
fn sng_02_a_kept_translation_is_the_parts_again_when_its_label_is_back() {
    let mut s = renamed();
    s.set_text(&s.text().replace("[Bridge]", "[Couplet 2]"));
    assert_eq!(of(&s, 2, "Dutch"), "De avond valt");
    assert_eq!(
        s.translation_text("Dutch"),
        "[Verse 1]\nDe morgen\n\n[Chorus]\n\n[Verse 2]\nDe avond valt"
    );
}

/// The text of a language has the new label too, still empty: the old label changed into it is that part's.
#[test]
fn sng_02_a_kept_translation_given_the_new_label_is_that_parts() {
    let mut s = renamed();
    let text = s.translation_text("Dutch").replace("[Verse 2]", "[Bridge]");
    assert!(
        text.contains("[Bridge]\n\n[Bridge]\nDe avond valt"),
        "{text}"
    );
    assert!(s.set_translation_text("Dutch", &text).is_empty());
    assert_eq!(of(&s, 2, "Dutch"), "De avond valt");
    assert_eq!(
        s.translation_text("Dutch"),
        "[Verse 1]\nDe morgen\n\n[Chorus]\n\n[Bridge]\nDe avond valt"
    );
}

#[test]
fn sng_02_a_kept_translation_goes_when_the_user_takes_it_away() {
    let mut s = renamed();
    assert!(s
        .set_translation_text("Dutch", "[Verse 1]\nDe morgen")
        .is_empty());
    assert_eq!(
        s.translation_text("Dutch"),
        "[Verse 1]\nDe morgen\n\n[Chorus]\n\n[Bridge]"
    );
    // A label with nothing under it leaves nothing to keep.
    s.set_translation_text("Dutch", "[Verse 1]\nDe morgen\n\n[Verse 9]\n ");
    assert_eq!(
        s.translation_text("Dutch"),
        "[Verse 1]\nDe morgen\n\n[Chorus]\n\n[Bridge]"
    );
}

/// A repeated part that is taken out: its own words are kept, and never shown with the part that is left.
#[test]
fn sng_02_the_translation_of_a_second_part_with_the_label_is_kept_as_well() {
    let mut s: Song = from_value(json!({"id": "s", "title": "Morning Over Water", "parts": [
        {"label": "C", "text": "Sing", "translations": {"Dutch": "Zing"}},
        {"label": "C", "text": "Sing again", "translations": {"Dutch": "Zing weer"}}
    ]}))
    .unwrap();
    s.set_text("[Chorus]\nSing");
    assert_eq!(of(&s, 0, "Dutch"), "Zing");
    assert_eq!(
        s.translation_text("Dutch"),
        "[Chorus]\nZing\n\n[Chorus]\nZing weer"
    );
    s.set_text("[Chorus]\nSing\n\n[Chorus]\nSing again");
    assert_eq!(of(&s, 1, "Dutch"), "Zing weer");
}

/// As it is in the library: whole again after it is read back, and nothing new in a song that keeps none.
#[test]
fn sng_02_a_kept_translation_is_saved_and_songs_from_before_still_open() {
    let s = renamed();
    let saved = to_value(&s).unwrap();
    assert_eq!(from_value::<Song>(saved.clone()).unwrap(), s);
    let plain = to_value(song()).unwrap();
    let names = |v: &serde_json::Value| v.as_object().unwrap().len();
    assert_eq!(names(&plain), 3, "id, title and parts: {plain}");
    assert_eq!(names(&saved), 4, "{saved}");
}
