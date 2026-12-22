//! SNG-13: chords moved to the key of the service item, seen in the scene of a box that asks for chords.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Command, Library, Service, Show};
use serde_json::{from_value, json, Value};

/// The boxes on the stage: the slide with chords, the slide without, the next slide with chords.
fn boxes(text: &str, song_key: Value, item_key: Value) -> Vec<Value> {
    let slide = |content: &str| json!({"x": 0, "y": 0, "w": 100, "h": 50, "content": content, "style": {"same_size": true}, "chords": {"size": 30}});
    let mut plain = slide("slide");
    plain.as_object_mut().unwrap().remove("chords");
    let library: Library = from_value(json!({
        "songs": {"a": {"id": "a", "title": "A", "key": song_key, "parts": [{"label": "V1", "text": text}]}},
        "layouts": {"stage": {"id": "stage", "name": "Stage", "width": 100, "height": 50,
            "boxes": [slide("slide"), plain, slide("next_slide")]}},
        "looks": {"l": {"id": "l", "name": "L", "screens": {"stage": "stage"}}}
    }))
    .unwrap();
    let service: Service = from_value(json!({"id": "s", "name": "S", "look": "l", "items": [
        {"id": "one", "kind": "song", "song": "a", "key": item_key},
        {"id": "two", "kind": "song", "song": "a"}]}))
    .unwrap();
    let mut show = Show::new(library, service).unwrap();
    show.apply(0, Command::Go).unwrap();
    let scene = serde_json::to_value(show.scene("stage").unwrap()).unwrap();
    scene["slide"]["boxes"].as_array().unwrap().clone()
}

/// The chords of `line`, typed in the key `from`, as the item in the key `to` shows them.
fn moved(line: &str, from: &str, to: &str) -> String {
    let typed: Vec<String> = line.split(' ').map(|c| format!("[{c}]")).collect();
    let b = boxes(&typed.join("x "), json!(from), json!(to));
    let text = b[0]["text"].as_str().unwrap();
    text.replace("x ", " ").replace(['[', ']'], "")
}

const TWELVE: &str = "C C# D D# E F F# G G# A A# B";

#[test]
fn sng_13_chords_move_to_the_key_of_the_item() {
    assert_eq!(moved("G C D Em", "G", "A"), "A D E F#m");
    assert_eq!(moved("G C D Em", "G", "F"), "F Bb C Dm");
    assert_eq!(moved("A D E F#m", "A", "G"), "G C D Em");
}

#[test]
fn sng_13_the_twelve_notes_have_sharps_in_a_key_with_sharps_and_flats_in_one_with_flats() {
    // From C, so that each key gives the twelve notes from its own.
    for (key, notes) in [
        ("G", "G G# A A# B C C# D D# E F F#"),
        ("D", "D D# E F F# G G# A A# B C C#"),
        ("A", "A A# B C C# D D# E F F# G G#"),
        ("E", "E F F# G G# A A# B C C# D D#"),
        ("B", "B C C# D D# E F F# G G# A A#"),
        ("F", "F Gb G Ab A Bb B C Db D Eb E"),
        ("Bb", "Bb B C Db D Eb E F Gb G Ab A"),
        ("Eb", "Eb E F Gb G Ab A Bb B C Db D"),
        ("Ab", "Ab A Bb B C Db D Eb E F Gb G"),
        ("Db", "Db D Eb E F Gb G Ab A Bb B C"),
        ("C#", "C# D D# E F F# G G# A A# B C"),
        // A key that may be F# or Gb is F#.
        ("F#", "F# G G# A A# B C C# D D# E F"),
        ("Gb", "F# G G# A A# B C C# D D# E F"),
    ] {
        assert_eq!(moved(TWELVE, "C", key), notes, "in {key}");
    }
}

#[test]
fn sng_13_in_c_and_a_minor_the_black_notes_have_their_usual_names() {
    let usual = "C Db D Eb E F F# G Ab A Bb B";
    let from_g = "G G# A A# B C C# D D# E F F#";
    assert_eq!(moved(from_g, "G", "C"), usual);
    assert_eq!(moved(from_g, "Em", "Am"), usual);
}

#[test]
fn sng_13_a_minor_key_is_spelled_as_its_relative_major() {
    for (key, want) in [
        ("Em", "Em Am B D#"),   // G
        ("Bm", "Bm Em F# A#"),  // D
        ("F#m", "F#m Bm C# F"), // A
        ("C#m", "C#m F#m G# C"),
        ("G#m", "G#m C#m D# G"),
        ("Dm", "Dm Gm A Db"), // F
        ("Gm", "Gm Cm D Gb"),
        ("Cm", "Cm Fm G B"),
        ("Fm", "Fm Bbm C E"),
        ("Bbm", "Bbm Ebm F A"),  // Db
        ("Ebm", "D#m G#m A# D"), // Gb is F#
        ("D#m", "D#m G#m A# D"),
    ] {
        assert_eq!(moved("Am Dm E G#", "Am", key), want, "in {key}");
    }
}

#[test]
fn sng_13_the_bass_of_a_slash_chord_moves_too() {
    assert_eq!(
        moved("D/F# C/E G/B Am7/G", "G", "Bb"),
        "F/A Eb/G Bb/D Cm7/Bb"
    );
    // A bass alone, as it is typed after its chord.
    assert_eq!(moved("G /F# /E", "G", "A"), "A /G# /F#");
}

#[test]
fn sng_13_what_a_chord_is_besides_its_root_stays_as_typed() {
    let kinds = [
        "m", "m7", "maj7", "M7", "min7", "-7", "7", "6", "9", "11", "13", "5", "2", "6/9", "sus",
        "sus2", "sus4", "7sus4", "add9", "madd9", "add2", "dim", "dim7", "°7", "aug", "+", "ø7",
        "m7b5", "7#9", "7(b9)", "7b9#5", "Δ7", "no3", "(no3)", "7alt", "maj7#11", "mmaj7",
        "(add9)", "m(maj7)", "omit3",
    ];
    for kind in kinds {
        assert_eq!(moved(&format!("G{kind}"), "G", "A"), format!("A{kind}"));
        assert_eq!(
            moved(&format!("Bb{kind}/D"), "Bb", "C"),
            format!("C{kind}/E")
        );
    }
    // The signs ♯ and ♭ are read as well.
    assert_eq!(moved("B♭ F♯m E♭/G", "B♭", "C"), "C Abm F/A");
}

#[test]
fn sng_13_what_is_no_chord_stays_as_typed() {
    for no in [
        "N.C.", "*Coda", "*A", "*G/B", "Bridge", "Coda", "Fine", "Ad", "Down", "Go", "H", "am",
        "g", "x2", "1", "%", "|", "-", "/", "G/", "G/H", "G//B", "Gx", "E.", "D.C.", "D.S.",
        "Eind", "Band", "Capo2", "",
    ] {
        assert_eq!(moved(no, "G", "A"), no, "{no}");
    }
    // Several in one pair of brackets, or a remark with spaces.
    let b = boxes(
        "[G C]sing [* 2 times]and [N.C. all]stop",
        json!("G"),
        json!("A"),
    );
    assert_eq!(b[0]["text"], "[G C]sing [* 2 times]and [N.C. all]stop");
}

#[test]
fn sng_13_without_two_keys_that_are_read_or_in_the_same_key_all_stays_as_typed() {
    let line = "[A#]a [Bb]b [G]c";
    for (from, to) in [
        (json!("G"), Value::Null),
        (Value::Null, json!("A")),
        (json!("G"), json!("G")),
        (json!("G"), json!("")),
        (json!("G"), json!("loud")),
        (json!("open"), json!("A")),
        (json!("F#"), json!("Gb")),
        (json!("Em"), json!("G")),
    ] {
        assert_eq!(
            boxes(line, from.clone(), to.clone())[0]["text"],
            line,
            "{from} to {to}"
        );
    }
}

#[test]
fn sng_13_a_key_is_read_as_it_was_typed() {
    for key in ["A", " A ", "A major", "A maj", "A Major", "Amaj"] {
        assert_eq!(moved("G", "G", key), "A", "{key}");
    }
    for key in ["Bm", "B minor", "B min", "Bmin", "b minor", "bm"] {
        assert_eq!(moved("Em", "Em", key), "Bm", "{key}");
    }
    assert_eq!(moved("E♭ B♭", "E♭", "D"), "D A");
    assert_eq!(moved("D A", "D", "E♭"), "Eb Bb");
}

#[test]
fn sng_13_only_the_item_with_the_key_and_only_a_box_that_asks() {
    let text = "[G]The morning comes [D/F#]over\n[C]   [G]\nthe [*Coda]water, [B";
    let b = boxes(text, json!("G"), json!("A"));
    assert_eq!(
        b[0]["text"],
        "[A]The morning comes [E/G#]over\n[D]   [A]\nthe [*Coda]water, [B"
    );
    assert_eq!(b[0]["same_size_as"], json!([b[0]["text"]]));
    assert_eq!(b[1]["text"], "The morning comes over\nthe water, [B");
    // The next item is the same song in its own key.
    assert_eq!(b[2]["text"], text);
}
