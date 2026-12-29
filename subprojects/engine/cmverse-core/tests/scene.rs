//! ENG-01: what is on a screen is a pure function of the library, the service, the look and the live state.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{
    scene, CoreError, Library, LiveSlide, LiveState, Look, PartLabel, Service, Song,
};
use serde_json::{from_value, json};

fn song(arrangements: serde_json::Value) -> Song {
    from_value(json!({
        "id": "s", "title": "Lanterns",
        "parts": [{"label": "V1", "text": "one"}, {"label": "C", "text": "two"}, {"label": "V2", "text": "three"}],
        "arrangements": arrangements
    }))
    .unwrap()
}

fn world(song: Song, arrangement: Option<&str>) -> (Library, Service, Look) {
    let mut library: Library = from_value(json!({
        "layouts": {"full": {"id": "full", "name": "Full", "width": 100, "height": 50,
            "boxes": [{"x": 1.5, "y": 2, "w": 90, "h": 40, "content": "slide"}]}}
    }))
    .unwrap();
    library.songs.insert(song.id.clone(), song);
    let service = from_value(
        json!({"id": "svc", "name": "Sunday", "look": "l", "items": [
            {"id": "h", "kind": "heading", "title": "Part one"},
            {"id": "i", "kind": "song", "song": "s", "arrangement": arrangement}
        ]}),
    )
    .unwrap();
    let look =
        from_value(json!({"id": "l", "name": "Service", "screens": {"room": "full"}})).unwrap();
    (library, service, look)
}

fn live(item: &str, index: usize) -> LiveState {
    LiveState {
        slide: Some(LiveSlide {
            item: item.into(),
            index,
            aside: None,
            piece: 0,
        }),
        taken: Vec::new(),
        after: None,
    }
}

/// The texts the room shows for slide 0, 1, 2 … of the song, until there is none.
fn sung(song: Song, arrangement: Option<&str>) -> Vec<String> {
    let (library, service, look) = world(song, arrangement);
    (0..)
        .map_while(|i| scene(&library, &service, &look, &live("i", i), "room").ok())
        .map(|s| s.slide.unwrap().boxes[0].text.clone())
        .collect()
}

#[test]
fn eng_01_the_same_input_gives_the_same_scene() {
    let (library, service, look) = world(song(json!({"Standard": "V1 C"})), None);
    let first = scene(&library, &service, &look, &live("i", 1), "room").unwrap();
    assert_eq!(first.slide.as_ref().unwrap().boxes[0].text, "two");
    for _ in 0..3 {
        assert_eq!(
            scene(&library, &service, &look, &live("i", 1), "room").unwrap(),
            first
        );
    }
}

#[test]
fn eng_01_the_arrangement_gives_the_order() {
    assert_eq!(
        sung(song(json!({"Standard": "V1 C V2 C"})), None),
        ["one", "two", "three", "two"]
    );
    let two = json!({"Standard": "V1 C V2 C", "Short": "C V1"});
    assert_eq!(sung(song(two), Some("Short")), ["two", "one"]);
}

#[test]
fn eng_01_without_a_usable_arrangement_the_order_of_the_text_counts() {
    let text = ["one", "two", "three"];
    assert_eq!(sung(song(json!({})), None), text);
    assert_eq!(sung(song(json!({"Standard": "  "})), None), text);
    // No label in it that the song has.
    assert_eq!(sung(song(json!({"Standard": "B7 ??"})), None), text);
}

#[test]
fn eng_01_an_arrangement_that_is_gone_becomes_standard() {
    assert_eq!(
        sung(song(json!({"Standard": "C V1"})), Some("Gone")),
        ["two", "one"]
    );
}

#[test]
fn eng_01_an_unknown_label_is_passed_over() {
    assert_eq!(
        sung(song(json!({"Standard": "V1 V9 Q1 é C"})), None),
        ["one", "two"]
    );
}

#[test]
fn eng_01_a_label_is_a_letter_and_a_number() {
    let label = |s: &str| s.parse::<PartLabel>();
    assert_eq!(label("C"), label("C1"));
    assert_eq!(label("v2"), label("V2"));
    assert_ne!(label("C"), label("C2"));
    for (typed, shown) in [
        ("V", "V1"),
        ("V1", "V1"),
        ("C1", "C"),
        ("C2", "C2"),
        ("b", "B"),
    ] {
        assert_eq!(label(typed).unwrap().to_string(), shown);
    }
    for letter in ["V", "C", "P", "B", "T", "I", "E", "O"] {
        assert!(label(letter).is_ok(), "{letter}");
    }
    for wrong in [
        "",
        "Q1",
        "V0",
        "1",
        "VV",
        "V-1",
        "V+1",
        "V1a",
        "é1",
        "V99999999999",
    ] {
        assert_eq!(
            label(wrong),
            Err(CoreError::NotALabel(wrong.into())),
            "{wrong}"
        );
    }
}

#[test]
fn eng_01_what_does_not_exist_is_an_error_in_words() {
    let (library, service, look) = world(song(json!({})), None);
    let at = |live: LiveState| scene(&library, &service, &look, &live, "room").unwrap_err();
    assert_eq!(at(live("gone", 0)), CoreError::NoItem);
    assert_eq!(at(live("i", 3)), CoreError::NoSlide);
    assert_eq!(at(live("i", usize::MAX)), CoreError::NoSlide);
    assert_eq!(at(live("h", 0)), CoreError::NoSlide);
    let b: PartLabel = "B".parse().unwrap();
    let aside = LiveSlide {
        item: "i".into(),
        index: 0,
        aside: Some(b),
        piece: 0,
    };
    let error = at(LiveState {
        slide: Some(aside),
        taken: Vec::new(),
        after: None,
    });
    assert_eq!(error, CoreError::NoPart(b));
    assert_eq!(error.to_string(), "This song has no B.");
}

#[test]
fn eng_01_a_song_that_is_gone_has_no_slides() {
    let (mut library, service, look) = world(song(json!({})), None);
    library.songs.clear();
    assert_eq!(
        scene(&library, &service, &look, &live("i", 0), "room"),
        Err(CoreError::NoSlide)
    );
}

#[test]
fn eng_01_a_song_survives_a_round_trip() {
    let song = song(json!({"Standard": "V1 C V2 C", "Typo": "V1 Q"}));
    let text = serde_json::to_string(&song).unwrap();
    assert_eq!(serde_json::from_str::<Song>(&text).unwrap(), song);
}
