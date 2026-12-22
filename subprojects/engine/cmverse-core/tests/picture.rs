//! The picture of a layout being edited (LAY-08, the picture): the slide of the open service with the most characters,
//! or one the builder chooses, else a made-up text, drawn in the layout as it is edited and never on a screen.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Command, Layout, Library, LiveSlide, Scene, Service, Show};
use serde_json::{from_value, json, Value};

/// A library with one song and the layout `full`, and a service of a slides item and that song.
fn show(items: Value) -> Show {
    let library: Library = from_value(json!({
        "songs": {"morning": {"id": "morning", "title": "Morning Over Water", "parts": [
            {"label": "V1", "text": "[G]The morning comes over the [D]water\nand every window is gold"},
            {"label": "C", "text": "Sing, for the night is behind us"},
            {"label": "V2", "text": "The harbour is waking"}],
            "arrangements": {"Standard": "V1 C V2 C"}}},
        "layouts": {"full": layout(160.0)},
        "looks": {"service": {"id": "service", "name": "Service", "screens": {"room": "full"}}}}))
    .unwrap();
    let service: Service =
        from_value(json!({"id": "sunday", "name": "Sunday", "look": "service", "items": items}))
            .unwrap();
    Show::new(library, service).unwrap()
}

fn items() -> Value {
    json!([
        {"id": "welcome", "kind": "slides", "title": "Welcome",
         "slides": ["Good morning", "Coffee after the service"]},
        {"id": "song1", "kind": "song", "song": "morning"}])
}

/// The room's layout with its slide box at `x` and a title box.
fn layout(x: f64) -> Value {
    json!({"id": "full", "name": "Full text", "width": 1920, "height": 1080,
        "boxes": [{"x": x, "y": 140, "w": 1600, "h": 800, "content": "slide"},
                  {"x": 0, "y": 1000, "w": 1920, "h": 80, "content": "title"}]})
}

fn edited(x: f64) -> Layout {
    from_value(layout(x)).unwrap()
}

/// The texts of the scene's boxes, in order.
fn texts(scene: &Scene) -> Vec<String> {
    let layer = scene.slide.as_ref().expect("a slide layer");
    layer.boxes.iter().map(|b| b.text.clone()).collect()
}

#[test]
fn lay_08_the_fullest_slide_is_the_one_of_the_open_service_with_the_most_characters() {
    let show = show(items());
    // V1 has the most characters, also without its chord marks; it is the first slide of the song.
    assert_eq!(
        show.fullest(),
        Some(LiveSlide {
            item: "song1".into(),
            index: 0,
            aside: None,
            piece: 0,
        })
    );
}

#[test]
fn lay_08_chord_marks_do_not_count_and_the_first_of_two_equal_slides_wins() {
    let show = show(json!([
        {"id": "a", "kind": "slides", "title": "A", "slides": ["[G]abcde[D]fghij[C]klmnopqrst", "abcdefghijklmnopqrstuv"]},
        {"id": "b", "kind": "slides", "title": "B", "slides": ["vutsrqponmlkjihgfedcba"]}]));
    let fullest = show.fullest().unwrap();
    // Chord marks count only in a song; in a slides item they are text as typed.
    assert_eq!((fullest.item.as_str(), fullest.index), ("a", 0));
    let song = self::show(json!([
        {"id": "a", "kind": "slides", "title": "A", "slides": ["abcdefghijklmnopqrstuvwxyz abcdefghijklmnopqrstuvwxyz abcdef"]},
        {"id": "song1", "kind": "song", "song": "morning"}]));
    // The song's V1 is 57 characters without its chords and 63 with: the slide of 60 is the fullest.
    let fullest = song.fullest().unwrap();
    assert_eq!((fullest.item.as_str(), fullest.index), ("a", 0));
    let equal = self::show(json!([
        {"id": "a", "kind": "slides", "title": "A", "slides": ["abc", "xyz"]},
        {"id": "b", "kind": "slides", "title": "B", "slides": ["123"]}]));
    let fullest = equal.fullest().unwrap();
    assert_eq!((fullest.item.as_str(), fullest.index), ("a", 0));
}

#[test]
fn lay_08_a_service_without_slides_has_no_fullest_slide() {
    let show = show(json!([{"id": "h", "kind": "heading", "title": "Before the service"}]));
    assert_eq!(show.fullest(), None);
}

#[test]
fn lay_08_the_picture_has_the_fullest_slide_in_the_layout_as_edited() {
    let show = show(items());
    let scene = show.edited(&edited(400.0), None).unwrap();
    let layer = scene.slide.as_ref().unwrap();
    assert_eq!((layer.width, layer.height), (1920.0, 1080.0));
    // The layout as edited, not the one in the library.
    assert_eq!(layer.boxes[0].x, 400.0);
    assert_eq!(
        texts(&scene),
        [
            "The morning comes over the water\nand every window is gold",
            "Morning Over Water"
        ]
    );
}

#[test]
fn lay_08_the_picture_has_the_slide_the_builder_chooses() {
    let show = show(items());
    let chosen = LiveSlide {
        item: "welcome".into(),
        index: 1,
        aside: None,
        piece: 0,
    };
    let scene = show.edited(&edited(160.0), Some(&chosen)).unwrap();
    assert_eq!(texts(&scene), ["Coffee after the service", "Welcome"]);
    // A slide the service does not have (any more) gives the fullest.
    let gone = LiveSlide {
        item: "welcome".into(),
        index: 9,
        aside: None,
        piece: 0,
    };
    let scene = show.edited(&edited(160.0), Some(&gone)).unwrap();
    assert_eq!(
        texts(&scene)[0],
        "The morning comes over the water\nand every window is gold"
    );
}

#[test]
fn lay_08_without_a_slide_in_the_service_the_picture_has_a_made_up_text() {
    let show = show(json!([{"id": "h", "kind": "heading", "title": "Before the service"}]));
    let scene = show.edited(&edited(160.0), None).unwrap();
    let text = &texts(&scene)[0];
    assert!(text.lines().count() >= 2, "{text:?}");
    assert!(text.chars().count() >= 40, "{text:?}");
}

#[test]
fn lay_08_the_picture_changes_nothing_in_the_library_or_on_the_screens() {
    let mut show = show(items());
    show.apply(0, Command::Go).unwrap();
    let (air, layouts) = (
        show.air().clone(),
        show.layouts().cloned().collect::<Vec<_>>(),
    );
    let room = show.scene("room").unwrap();
    let mut new = edited(400.0);
    new.id = "new".into();
    show.edited(&new, None).unwrap();
    show.edited(&edited(400.0), None).unwrap();
    assert_eq!(show.air(), &air);
    assert_eq!(show.layouts().cloned().collect::<Vec<_>>(), layouts);
    assert_eq!(show.scene("room").unwrap(), room);
}
