//! Chords, the core's half (SNG-13, LAY-06): what a chord is, how it is taken out, and which boxes of a scene get the
//! text with its chords. How they are drawn over their letters is measured in `cmverse-draw/tests/chords.rs`.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{chords, without_chords, Chord, Command, Library, Service, Show};
use serde_json::{from_value, json, to_value, Value};

/// Made-up words and chords.
const V1: &str = "Light [G]on the [D/F#]hill\n[Em]Morning [C]comes";
const V1_PLAIN: &str = "Light on the hill\nMorning comes";
const C: &str = "[G] [D]\nSing [*Softly]for the [Am7]day";
const C_PLAIN: &str = "Sing for the day";
const DUTCH: &str = "Licht [G]op de heuvel";
const YELLOW: [u8; 4] = [255, 214, 0, 255];

fn chord(at: usize, name: &str) -> Chord {
    Chord {
        at,
        name: name.to_string(),
    }
}

#[test]
fn sng_13_what_stands_between_brackets_on_one_line_is_a_chord_before_the_letter_after_it() {
    assert_eq!(
        chords("A[G]mazing [F#m7/C#]grace"),
        (
            "Amazing grace".to_string(),
            vec![chord(1, "G"), chord(8, "F#m7/C#")]
        )
    );
    // On the second line the place counts from the start of the whole text.
    let (text, found) = chords(V1);
    assert_eq!(text, "Light on the hill\nMorning comes");
    assert_eq!(
        found,
        vec![
            chord(6, "G"),
            chord(13, "D/F#"),
            chord(18, "Em"),
            chord(26, "C")
        ]
    );
}

#[test]
fn sng_13_a_remark_is_a_chord_without_its_star() {
    assert_eq!(
        chords("[*Coda]Sing"),
        ("Sing".to_string(), vec![chord(0, "Coda")])
    );
}

#[test]
fn sng_13_a_bracket_without_its_end_on_the_line_is_text() {
    let text = "Open [G\nclose] here";
    assert_eq!(chords(text), (text.to_string(), Vec::new()));
    assert_eq!(without_chords(text), text);
}

#[test]
fn sng_13_a_chord_with_no_letter_after_it_keeps_its_place_at_the_end_or_before_a_space() {
    assert_eq!(
        chords("Sing [G] now[D]"),
        ("Sing  now".to_string(), vec![chord(5, "G"), chord(9, "D")])
    );
    // A line of chords only stays a line, so that the chords have a row.
    assert_eq!(
        chords("[G] [D]\nSing"),
        (" \nSing".to_string(), vec![chord(0, "G"), chord(1, "D")])
    );
}

#[test]
fn sng_13_taken_out_a_chord_leaves_the_text_a_doubled_space_one_and_a_line_of_chords_none() {
    assert_eq!(without_chords("A[G]mazing grace"), "Amazing grace");
    assert_eq!(without_chords("word [G] word"), "word word");
    assert_eq!(without_chords(V1), V1_PLAIN);
    assert_eq!(without_chords(C), C_PLAIN);
    assert_eq!(without_chords("One\n[C]\nTwo"), "One\nTwo");
    assert_eq!(without_chords("One\n\nTwo"), "One\n\nTwo");
    assert_eq!(without_chords(V1_PLAIN), V1_PLAIN);
}

/// Boxes in this order: slide with chords, slide without, next slide with chords, next slide without, a second-language
/// box with chords, title, free text, note.
fn library() -> Library {
    let b = |content: Value| json!({"x": 0, "y": 0, "w": 100, "h": 50, "content": content});
    let asks = |content: Value| {
        let mut b = b(content);
        b["style"] = json!({"size": 50, "same_size": true});
        b["chords"] = json!({"size": 30, "color": YELLOW});
        b
    };
    let mut second = asks(json!("slide"));
    second["languages"] = json!("line_by_line");
    let mut plain_slide = b(json!("slide"));
    plain_slide["style"] = json!({"same_size": true});
    from_value(json!({
        "songs": {
            "a": {"id": "a", "title": "Song [A]", "parts": [
                {"label": "V1", "text": V1, "translations": {"Dutch": DUTCH}}, {"label": "C", "text": C}],
                "arrangements": {"Standard": "V1 C"}}
        },
        "layouts": {
            "stage": {"id": "stage", "name": "Stage", "width": 100, "height": 50, "boxes": [
                asks(json!("slide")), plain_slide, asks(json!("next_slide")), b(json!("next_slide")),
                second, b(json!("title")), b(json!({"text": "Band [G]"})), b(json!("note"))]}
        },
        "looks": {"l": {"id": "l", "name": "L", "screens": {"stage": "stage"}}}
    }))
    .unwrap()
}

fn service() -> Service {
    from_value(json!({"id": "s", "name": "S", "look": "l", "items": [
        {"id": "a", "kind": "song", "song": "a", "note": "[G] down after C"},
        {"id": "x", "kind": "slides", "title": "Reading", "slides": ["[John 3] for all"]}
    ]}))
    .unwrap()
}

fn boxes(show: &Show) -> Vec<Value> {
    to_value(show.scene("stage").unwrap()).unwrap()["slide"]["boxes"]
        .as_array()
        .unwrap()
        .clone()
}

fn texts(v: &Value) -> Vec<&str> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap())
        .collect()
}

fn on(index: usize) -> Show {
    let mut show = Show::new(library(), service()).unwrap();
    show.apply(
        1000,
        Command::ToSlide {
            item: "a".into(),
            index,
        },
    )
    .unwrap();
    show
}

#[test]
fn lay_06_a_layout_box_reads_and_is_saved_with_its_chord_type() {
    let layout = &library().layouts["stage"];
    let again = to_value(layout).unwrap();
    assert_eq!(again["boxes"][0]["chords"]["size"], 30.0);
    assert_eq!(again["boxes"][0]["chords"]["color"], json!(YELLOW));
    // A box that does not ask writes nothing for it.
    assert_eq!(again["boxes"][1].get("chords"), None);
}

#[test]
fn lay_06_a_slide_box_with_a_chord_type_gets_the_text_with_its_chords_and_the_type() {
    let b = boxes(&on(0));
    assert_eq!(b[0]["text"], V1);
    assert_eq!(b[0]["chords"]["size"], 30.0);
    assert_eq!(b[0]["chords"]["color"], json!(YELLOW));
    // One size for the item is found with the chords, for their rows count.
    assert_eq!(texts(&b[0]["same_size_as"]), [V1, C]);
}

#[test]
fn lay_06_the_next_slide_box_with_a_chord_type_gets_its_chords_too() {
    let b = boxes(&on(0));
    assert_eq!(b[2]["text"], C);
    assert_eq!(b[2]["chords"]["size"], 30.0);
}

#[test]
fn sng_13_a_slide_box_that_does_not_ask_shows_the_text_without_chords() {
    let b = boxes(&on(0));
    assert_eq!(b[1]["text"], V1_PLAIN);
    assert_eq!(b[1].get("chords"), None);
    assert_eq!(texts(&b[1]["same_size_as"]), [V1_PLAIN, C_PLAIN]);
    assert_eq!(b[3]["text"], C_PLAIN);
    assert_eq!(b[3].get("chords"), None);
}

#[test]
fn sng_13_a_translation_never_carries_chords_also_in_a_box_that_asks() {
    let b = boxes(&on(0));
    assert_eq!(b[4]["text"], V1);
    assert_eq!(b[4]["second"]["text"], "Licht op de heuvel");
}

#[test]
fn sng_13_titles_free_text_and_notes_are_shown_as_typed() {
    let b = boxes(&on(0));
    assert_eq!(b[5]["text"], "Song [A]");
    assert_eq!(b[6]["text"], "Band [G]");
    assert_eq!(b[7]["text"], "[G] down after C");
}

#[test]
fn sng_13_a_slide_item_is_not_a_song_and_is_shown_as_typed_without_a_chord_type() {
    let mut show = Show::new(library(), service()).unwrap();
    show.apply(
        1000,
        Command::ToSlide {
            item: "x".into(),
            index: 0,
        },
    )
    .unwrap();
    let b = boxes(&show);
    for i in [0, 1] {
        assert_eq!(b[i]["text"], "[John 3] for all");
        assert_eq!(b[i].get("chords"), None, "box {i}");
    }
    // The next slide of the song before it is still a song's.
    let show = on(1);
    let b = boxes(&show);
    assert_eq!(b[2]["text"], "[John 3] for all");
    assert_eq!(b[2].get("chords"), None);
}

#[test]
fn sng_13_the_layouts_to_begin_with_ask_for_chords_on_the_stage_only() {
    let mut library = Library::default();
    library.begin();
    for (id, layout) in &library.layouts {
        let layout = to_value(layout).unwrap();
        for b in layout["boxes"].as_array().unwrap() {
            let asks = b.get("chords").is_some();
            let should = id == "stage" && (b["content"] == "slide" || b["content"] == "next_slide");
            assert_eq!(asks, should, "{id}: {}", b["content"]);
            if should {
                // Bold, yellow, 60 % of the text's size.
                assert_eq!(b["chords"]["weight"], 700);
                assert_eq!(b["chords"]["color"], json!(YELLOW));
                let ratio =
                    b["chords"]["size"].as_f64().unwrap() / b["style"]["size"].as_f64().unwrap();
                assert!((ratio - 0.6).abs() < 1e-4, "{id}: {ratio}");
            }
        }
    }
}
