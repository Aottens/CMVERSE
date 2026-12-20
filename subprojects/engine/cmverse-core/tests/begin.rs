//! LAY-09: what CMVERSE begins with, five layouts and two looks, so that a new user shows a song without making any.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Command, Kind, Library, Look, Service, Show};
use serde_json::{from_value, json, to_value, Value};

const LAYOUTS: [&str; 5] = [
    "full-text",
    "lower-third",
    "stage",
    "title",
    "two-languages",
];
const SCREENS: [&str; 3] = ["Room", "Stage", "Stream"];

fn begun() -> Library {
    let mut library = Library::default();
    library.begin();
    library
}

fn look<'a>(library: &'a Library, id: &str) -> &'a Look {
    library
        .looks
        .get(id)
        .unwrap_or_else(|| panic!("no look {id}"))
}

/// The layout of `screen` for an item of `kind`.
fn layout<'a>(look: &'a Look, screen: &str, kind: Kind) -> &'a str {
    look.screens[screen].layout_for(Some(kind))
}

/// The `languages` of the slide box of a layout.
fn languages(library: &Library, layout: &str) -> Value {
    let layout = to_value(&library.layouts[layout]).unwrap();
    let slide = layout["boxes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["content"] == "slide")
        .unwrap_or_else(|| panic!("no slide box in {layout}"))
        .clone();
    slide["languages"].clone()
}

#[test]
fn lay_09_an_empty_library_gets_five_layouts_and_two_looks() {
    let library = begun();
    let layouts: Vec<&str> = library.layouts.keys().map(String::as_str).collect();
    assert_eq!(layouts, LAYOUTS);
    let looks: Vec<(&str, &str)> = library
        .looks
        .values()
        .map(|l| (l.id.as_str(), l.name.as_str()))
        .collect();
    assert_eq!(
        looks,
        [("service", "Service"), ("two-languages", "Two languages")]
    );
    for (id, l) in &library.layouts {
        assert_eq!(&l.id, id);
        assert!(!l.name.is_empty() && !l.boxes.is_empty(), "{id}");
        assert_eq!((l.width, l.height), (1920.0, 1080.0), "{id}");
        for b in &l.boxes {
            assert!(
                b.x >= 0.0 && b.y >= 0.0 && b.x + b.w <= 1920.0 && b.y + b.h <= 1080.0,
                "{id}: a box outside"
            );
        }
    }
    for look in library.looks.values() {
        let screens: Vec<&str> = look.screens.keys().map(String::as_str).collect();
        assert_eq!(screens, SCREENS, "{}", look.id);
        assert_eq!(look.leading.as_deref(), Some("Room"), "{}", look.id);
        for screen in look.screens.values() {
            for id in screen.layouts() {
                assert!(
                    library.layouts.contains_key(id),
                    "{}: no layout {id}",
                    look.id
                );
            }
        }
    }
}

#[test]
fn lay_09_service_the_room_full_text_the_stream_the_lower_third_the_stage_its_own() {
    let library = begun();
    let service = look(&library, "service");
    for kind in [Kind::Song, Kind::Slides] {
        assert_eq!(layout(service, "Room", kind), "full-text");
        assert_eq!(layout(service, "Stream", kind), "lower-third");
        assert_eq!(layout(service, "Stage", kind), "stage");
    }
    assert_eq!(languages(&library, "full-text"), "first");
}

#[test]
fn lay_09_two_languages_the_room_both_under_each_other_the_stream_the_first_only() {
    let library = begun();
    let two = look(&library, "two-languages");
    for kind in [Kind::Song, Kind::Slides] {
        assert_eq!(layout(two, "Room", kind), "two-languages");
        assert_eq!(layout(two, "Stream", kind), "lower-third");
        assert_eq!(layout(two, "Stage", kind), "stage");
    }
    assert_eq!(languages(&library, "two-languages"), "under_each_other");
    assert_eq!(
        languages(&library, "lower-third"),
        "first",
        "the owner's choice: the stream in the first language"
    );
}

#[test]
fn lay_09_in_both_media_and_countdown_get_the_title_layout() {
    let library = begun();
    for id in ["service", "two-languages"] {
        for screen in SCREENS {
            for kind in [Kind::Media, Kind::Countdown] {
                assert_eq!(
                    layout(look(&library, id), screen, kind),
                    "title",
                    "{id}, {screen}, {kind:?}"
                );
            }
        }
    }
}

#[test]
fn lay_09_a_layout_or_look_of_the_library_with_the_same_id_stays_as_it_is() {
    let mut library: Library = from_value(json!({
        "layouts": {"title": {"id": "title", "name": "Our title", "width": 1280, "height": 720,
            "boxes": [{"x": 0, "y": 0, "w": 1280, "h": 720, "content": "title"}]}},
        "looks": {"service": {"id": "service", "name": "Our service", "screens": {"room": "title"}}}
    }))
    .unwrap();
    let before = library.clone();
    library.begin();
    assert_eq!(library.layouts["title"], before.layouts["title"]);
    assert_eq!(library.looks["service"], before.looks["service"]);
    assert_eq!(library.layouts.len(), 5);
    assert_eq!(library.looks.len(), 2);
    let again = library.clone();
    library.begin();
    assert_eq!(library, again, "a second start changes nothing");
}

fn song_service(look: &str) -> Service {
    from_value(json!({"id": "s", "name": "S", "look": look, "items": [{"id": "a", "kind": "song", "song": "a"}]}))
        .unwrap()
}

fn with_song(mut library: Library) -> Library {
    let song = from_value(json!({"id": "a", "title": "A", "parts": [
        {"label": "V1", "text": "Light on the hill", "translations": {"Dutch": "Licht op de heuvel"}}],
        "arrangements": {}}))
    .unwrap();
    library.songs.insert("a".to_string(), song);
    library
}

#[test]
fn lay_09_a_service_that_names_no_look_or_one_the_library_lacks_starts_with_service() {
    for named in ["", "gone"] {
        let mut show = Show::new(with_song(begun()), song_service(named)).unwrap();
        assert_eq!(show.look(), "service", "before Go, look {named:?}");
        show.apply(0, Command::Go).unwrap();
        assert_eq!(show.look(), "service", "after Go, look {named:?}");
        let room = to_value(show.scene("Room").unwrap()).unwrap();
        assert_eq!(room["slide"]["boxes"][0]["text"], "Light on the hill");
    }
}

#[test]
fn lay_09_a_service_that_names_a_look_the_library_has_keeps_it() {
    let mut show = Show::new(with_song(begun()), song_service("two-languages")).unwrap();
    show.apply(0, Command::Go).unwrap();
    assert_eq!(show.look(), "two-languages");
    let room = to_value(show.scene("Room").unwrap()).unwrap();
    let slide = room["slide"]["boxes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["text"] == "Light on the hill")
        .unwrap()
        .clone();
    assert_eq!(
        slide["second"]["text"], "Licht op de heuvel",
        "the room: both languages"
    );
    let stream = to_value(show.scene("Stream").unwrap()).unwrap();
    for b in stream["slide"]["boxes"].as_array().unwrap() {
        assert_eq!(
            b["second"],
            Value::Null,
            "the stream: the first language only"
        );
        assert_ne!(b["text"], "Licht op de heuvel");
    }
}

#[test]
fn lay_06_the_begun_stage_has_every_box_inside_the_safe_area_without_overlap() {
    let library = begun();
    let stage = &library.layouts["stage"];
    let kinds: Vec<Value> = stage
        .boxes
        .iter()
        .map(|b| to_value(&b.content).unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "title",
            "part",
            "slide",
            "next_title",
            "next_slide",
            "arrangement",
            "note"
        ]
        .map(|k| json!(k))
    );
    let rect = |b: &cmverse_core::LayoutBox| (b.x, b.y, b.x + b.w, b.y + b.h);
    for b in &stage.boxes {
        let (x0, y0, x1, y1) = rect(b);
        assert!(
            x0 >= 96.0 && y0 >= 54.0 && x1 <= 1824.0 && y1 <= 1026.0,
            "{:?} inside the safe area",
            b.content
        );
    }
    for (i, a) in stage.boxes.iter().enumerate() {
        for b in stage.boxes.iter().skip(i + 1) {
            let (a, b2) = (rect(a), rect(b));
            let apart = a.2 <= b2.0 || b2.2 <= a.0 || a.3 <= b2.1 || b2.3 <= a.1;
            assert!(apart, "{a:?} and {b2:?} overlap");
        }
    }
}

#[test]
fn lay_06_the_begun_stages_slide_and_next_slide_shrink_no_smaller_than_4_percent() {
    let library = begun();
    let stage = &library.layouts["stage"];
    for content in ["slide", "next_slide"] {
        let b = stage
            .boxes
            .iter()
            .find(|b| to_value(&b.content).unwrap() == content)
            .unwrap();
        assert_eq!(b.style.smallest, 1080.0 * 0.04, "{content}");
    }
}
