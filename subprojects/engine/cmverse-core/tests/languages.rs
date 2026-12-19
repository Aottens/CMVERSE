//! Two languages, the core's half: a part's translation per language (SNG-02), which one the look names and what a text box
//! of the scene gets of it (LAY-04). The drawing is measured in `cmverse-draw/tests/languages.rs`.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{scene, Library, LiveState, Look, Part, Scene, Service};
use serde_json::{from_value, json, to_value, Value};

/// Made-up words: a first language and two translations, named by their language.
const V1: &str = "Light on the hill\nand the long road home";
const V1_DUTCH: &str = "Licht op de heuvel\nen de lange weg naar huis";
const V1_GERMAN: &str = "Licht auf dem Hügel\nund der lange Weg nach Haus";
const C: &str = "Sing for the morning";

fn part() -> Value {
    json!({"label": "V1", "text": V1, "translations": {"German": V1_GERMAN, "Dutch": V1_DUTCH}})
}

/// One slide box of each way of showing languages, in this order: first, second, line by line, under each other.
fn library(second: Value) -> Library {
    let b = |languages: &str| json!({"x": 0, "y": 0, "w": 100, "h": 50, "content": "slide", "languages": languages});
    let mut both = b("under_each_other");
    both["second"] = second;
    from_value(json!({
        "songs": {"a": {"id": "a", "title": "A", "parts": [part(), {"label": "C", "text": C}],
            "arrangements": {"Standard": "V1 C"}}},
        "layouts": {"all": {"id": "all", "name": "All", "width": 100, "height": 50,
            "boxes": [b("first"), b("second"), b("line_by_line"), both]}},
        "looks": {"l": {"id": "l", "name": "L", "screens": {"room": "all"}}}
    }))
    .unwrap()
}

fn service() -> Service {
    from_value(json!({"id": "s", "name": "S", "look": "l", "items": [{"id": "a", "kind": "song", "song": "a"}]}))
        .unwrap()
}

/// The boxes of the room as JSON, with `look` naming `language`, the part at `index` live.
fn boxes(library: &Library, language: &str, index: usize, aside: Option<&str>) -> Vec<Value> {
    let mut look = library.looks["l"].clone();
    look.second_language = language.to_string();
    let live: LiveState =
        from_value(json!({"slide": {"item": "a", "index": index, "aside": aside}})).unwrap();
    let scene: Scene = scene(library, &service(), &look, &live, "room").unwrap();
    to_value(&scene).unwrap()["slide"]["boxes"]
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn sng_02_a_part_carries_a_translation_per_language() {
    let read: Part = from_value(part()).unwrap();
    assert_eq!(read.text, V1);
    assert_eq!(read.translations.len(), 2);
    assert_eq!(read.translations["Dutch"], V1_DUTCH);
    assert_eq!(read.translations["German"], V1_GERMAN);
    let again: Part = from_value(to_value(&read).unwrap()).unwrap();
    assert_eq!(again, read, "saved and read again");
}

#[test]
fn sng_02_a_part_without_translations_reads_and_is_saved_as_before() {
    let read: Part = from_value(json!({"label": "C", "text": C})).unwrap();
    assert!(read.translations.is_empty());
    assert_eq!(to_value(&read).unwrap(), json!({"label": "C", "text": C}));
}

#[test]
fn lay_04_a_look_and_a_layout_of_before_read_and_are_saved_as_before() {
    let look = json!({"id": "l", "name": "L", "screens": {"room": "all"}});
    let read: Look = from_value(look.clone()).unwrap();
    assert_eq!(read.second_language, "");
    assert_eq!(to_value(&read).unwrap()["second_language"], Value::Null);
    let layout: Value = to_value(&library(Value::Null).layouts["all"]).unwrap();
    assert_eq!(layout["boxes"][0]["languages"], "first");
    let old: Library = from_value(
        json!({"layouts": {"x": {"id": "x", "name": "X", "width": 100, "height": 50,
        "boxes": [{"x": 0, "y": 0, "w": 100, "h": 50, "content": "slide"}]}}}),
    )
    .unwrap();
    assert_eq!(
        to_value(&old.layouts["x"]).unwrap()["boxes"][0]["languages"],
        "first"
    );
}

#[test]
fn lay_04_the_look_names_the_second_language() {
    let boxes = boxes(&library(Value::Null), "German", 0, None);
    assert_eq!(boxes[0]["text"], V1, "the first language");
    assert_eq!(boxes[0]["second"], Value::Null);
    assert_eq!(boxes[1]["text"], V1_GERMAN, "the second only");
    assert_eq!(boxes[1]["second"], Value::Null);
    for b in &boxes[2..] {
        assert_eq!(b["text"], V1);
        assert_eq!(b["second"]["text"], V1_GERMAN);
    }
    assert_eq!(boxes[2]["second"]["line_by_line"], true);
    assert_eq!(boxes[3]["second"]["line_by_line"], false);
}

#[test]
fn lay_04_a_look_that_names_none_takes_the_first_translation_by_the_name_of_its_language() {
    let boxes = boxes(&library(Value::Null), "", 0, None);
    assert_eq!(boxes[1]["text"], V1_DUTCH, "Dutch before German");
    assert_eq!(boxes[3]["second"]["text"], V1_DUTCH);
}

#[test]
fn lay_04_a_part_without_that_translation_shows_the_first_language_also_in_a_box_for_the_second() {
    let library = library(Value::Null);
    for (language, index) in [("French", 0), ("German", 1), ("", 1)] {
        let boxes = boxes(&library, language, index, None);
        let first = if index == 0 { V1 } else { C };
        for b in &boxes {
            assert_eq!(b["text"], first, "{language}, slide {index}");
            assert_eq!(b["second"], Value::Null, "{language}, slide {index}");
        }
    }
}

#[test]
fn lay_04_a_blank_translation_is_no_translation() {
    let mut library = library(Value::Null);
    let song = library.songs.get_mut("a").unwrap();
    song.parts[0]
        .translations
        .insert("Dutch".to_string(), " \n ".to_string());
    let boxes = boxes(&library, "Dutch", 0, None);
    assert_eq!(boxes[1]["text"], V1);
    assert_eq!(boxes[3]["second"], Value::Null);
}

#[test]
fn lay_04_a_part_from_aside_brings_its_own_translation() {
    let boxes = boxes(&library(Value::Null), "Dutch", 1, Some("V1"));
    assert_eq!(boxes[1]["text"], V1_DUTCH);
    assert_eq!(boxes[3]["text"], V1);
    assert_eq!(boxes[3]["second"]["text"], V1_DUTCH);
}

#[test]
fn lay_04_the_second_has_its_own_type_or_else_that_of_the_box() {
    let own = json!({"font": "Georgia", "weight": 400, "size": 40, "color": [255, 220, 0, 255], "capitals": true});
    let boxes = boxes(&library(own), "", 0, None);
    let second = &boxes[3]["second"]["style"];
    assert_eq!(second["font"], "Georgia");
    assert_eq!(second["weight"], 400);
    assert_eq!(second["size"], 40.0);
    assert_eq!(second["color"], json!([255, 220, 0, 255]));
    assert_eq!(second["capitals"], true);
    assert_eq!(
        boxes[3]["style"]["size"], 80.0,
        "the first keeps the box's type"
    );
    assert_eq!(
        boxes[2]["second"]["style"], boxes[2]["style"],
        "no type of its own: the box's"
    );
}

#[test]
fn lay_04_one_size_for_an_item_counts_both_languages_of_every_slide() {
    let mut library = library(Value::Null);
    let layout = library.layouts.get_mut("all").unwrap();
    layout.boxes[3].style.same_size = true;
    let boxes = boxes(&library, "Dutch", 0, None);
    assert_eq!(boxes[3]["same_size_as"], json!([V1, C]));
    assert_eq!(
        boxes[3]["second"]["same_size_as"],
        json!([V1_DUTCH, ""]),
        "C has no Dutch"
    );
}

/// FIX-22: on a slide without a translation the others' translations still count, so the text does not jump.
#[test]
fn lay_04_one_size_for_an_item_counts_the_translations_also_on_a_slide_without_one() {
    let mut library = library(Value::Null);
    let layout = library.layouts.get_mut("all").unwrap();
    layout.boxes[3].style.same_size = true;
    let boxes = boxes(&library, "Dutch", 1, None);
    assert_eq!(boxes[3]["text"], C);
    assert_eq!(boxes[3]["same_size_as"], json!([V1, C]));
    assert_eq!(
        boxes[3]["second"]["text"], "",
        "C has no Dutch: no second text"
    );
    assert_eq!(boxes[3]["second"]["same_size_as"], json!([V1_DUTCH, ""]));
    assert_eq!(
        boxes[2]["second"],
        Value::Null,
        "without one size nothing changes"
    );
}

#[test]
fn lay_04_a_box_with_one_language_goes_to_the_output_as_before() {
    let boxes = boxes(&library(Value::Null), "German", 0, None);
    let keys: Vec<&String> = boxes[0].as_object().unwrap().keys().collect();
    assert!(!keys.iter().any(|k| *k == "second"), "{keys:?}");
}
