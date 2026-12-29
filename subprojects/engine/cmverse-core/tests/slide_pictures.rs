//! The scenes of slides that are not on, for their pictures (UI-08, SNG-05, LAY-10): each is what a click on that slide
//! would put on the leading screen, and asking for them changes nothing.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Command, Library, Scene, Service, Show, Shown, Song};
use serde_json::{from_value, json, Value};

fn morning() -> Value {
    json!({"id": "morning", "title": "Morning Over Water", "key": "G", "parts": [
        {"label": "V1", "text": "[G]The morning comes\nover the water", "translations": {"Dutch": "De morgen komt\nover het water"}},
        {"label": "C", "text": "Sing, for the night\n\nis behind us"},
        {"label": "V2", "text": "The harbour is waking"},
        {"label": "B", "text": "Hold on"}],
        "arrangements": {"Standard": "V1 C V2 C"}})
}

fn show() -> Show {
    let b = |content: Value| json!({"x": 100, "y": 50, "w": 1700, "h": 400, "content": content});
    let mut both = b(json!("slide"));
    both["languages"] = json!("line_by_line");
    both["style"] = json!({"same_size": true});
    let mut chords = b(json!("slide"));
    chords["chords"] = json!({"size": 0.6});
    let layout = |id: &str, boxes: Value| {
        json!({"id": id, "name": id, "width": 1920, "height": 1080, "boxes": boxes,
            "zones": [{"name": "Left", "x": 0, "y": 0, "w": 960, "h": 1080}]})
    };
    let library: Library = from_value(json!({
        "songs": {"morning": morning(), "evening": {"id": "evening", "title": "Evening", "parts": [{"label": "V1", "text": "The evening"}]}},
        "layouts": {
            "full": layout("full", json!([b(json!("slide")), b(json!("title"))])),
            "both": layout("both", json!([both])),
            "stage": layout("stage", json!([chords, b(json!("next_slide")), b(json!("next_title")), b(json!("part")), b(json!("arrangement")), b(json!("note"))]))},
        "looks": {
            "service": {"id": "service", "name": "Service", "leading": "room", "screens": {"room": "full", "stream": "both"}},
            "two": {"id": "two", "name": "Two", "leading": "room", "second_language": "Dutch", "screens": {"room": {"layout": "both", "kinds": {"slides": "full"}}}},
            "stage": {"id": "stage", "name": "Stage", "leading": "stage", "screens": {"room": "full", "stage": "stage"}},
            "zone": {"id": "zone", "name": "Zone", "leading": "side", "screens": {"room": "full", "side": {"zone": {"screen": "room", "zone": "Left"}}}},
            "none": {"id": "none", "name": "None", "leading": "room", "screens": {"room": {"layout": "full", "layers": ["background"]}}},
            "lost": {"id": "lost", "name": "Lost", "leading": "room", "screens": {"room": "gone"}}}}))
    .unwrap();
    let service: Service = from_value(json!({"id": "sunday", "name": "Sunday", "look": "service", "items": [
        {"id": "head", "kind": "heading", "title": "Before"},
        {"id": "hello", "kind": "slides", "title": "Hello", "slides": ["Good morning", "Coffee [after] the service"]},
        {"id": "song1", "kind": "song", "song": "morning", "key": "A", "note": "Softly"},
        {"id": "nothing", "kind": "blank"},
        {"id": "song2", "kind": "song", "song": "evening"}]}))
    .unwrap();
    let mut show = Show::new(library, service).unwrap();
    show.break_songs(&mut |_, _| true);
    show
}

fn look(show: &mut Show, id: &str) {
    show.apply(1, Command::ChooseLook(id.into())).unwrap();
    show.break_songs(&mut |_, _| true);
}

/// What a click on the slide puts on the leading screen.
fn clicked(show: &Show, item: &str, index: usize) -> Scene {
    let mut show = show.clone();
    let item = item.to_string();
    show.apply(9000, Command::ToSlide { item, index }).unwrap();
    let leading = show.leading().unwrap().to_string();
    show.scene(&leading).unwrap()
}

fn texts(slides: &[Shown]) -> Vec<(usize, &str)> {
    slides.iter().map(|s| (s.index, s.text.as_str())).collect()
}

#[test]
fn ui_08_a_slides_picture_is_what_a_click_on_it_would_put_on_the_leading_screen() {
    let mut show = show();
    for id in ["service", "two", "stage", "zone"] {
        look(&mut show, id);
        // Before anything is live, and with another slide on.
        for live in [false, true] {
            if live {
                show.apply(5000, Command::Go).unwrap();
            }
            for (item, n) in [("hello", 2), ("song1", 6), ("song2", 1)] {
                let all: Vec<usize> = (0..n).collect();
                let before = show.clone();
                let slides = show.item_scenes(item, &all);
                assert!(show == before, "asking changes nothing");
                assert_eq!(slides.len(), n, "{id} {item}");
                for s in &slides {
                    let wanted = clicked(&show, item, s.index);
                    assert!(wanted.slide.is_some());
                    assert_eq!(s.scene, Some(wanted), "{id} {item} {}", s.index);
                }
            }
        }
    }
}

#[test]
fn ui_08_only_slides_that_are_there_in_the_order_asked_with_the_text_the_operator_sees() {
    let show = show();
    let slides = show.item_scenes("song1", &[5, 0, 99, 2]);
    assert_eq!(
        texts(&slides),
        [
            (5, "is behind us"),
            (0, "The morning comes\nover the water"),
            (2, "is behind us")
        ]
    );
    // The same words sung again are the same scene, so one picture.
    assert_eq!(slides[0].scene, slides[2].scene);
    assert_eq!(
        texts(&show.item_scenes("hello", &[1])),
        [(1, "Coffee [after] the service")]
    );
    for none in ["head", "nobody"] {
        assert!(show.item_scenes(none, &[0]).is_empty(), "{none}");
    }
}

#[test]
fn ui_08_a_slide_that_the_leading_screen_does_not_show_has_no_picture() {
    let mut show = show();
    let blank = show.item_scenes("nothing", &[0]);
    assert_eq!(texts(&blank), [(0, "")]);
    assert_eq!(blank[0].scene, None);
    for id in ["none", "lost"] {
        look(&mut show, id);
        let slides = show.item_scenes("song1", &[0]);
        assert_eq!(slides.len(), 1);
        assert_eq!(slides[0].scene, None, "{id}");
    }
}

/// LIV-09: an edit of what is on waits. The screen keeps the old words; the slide has the new ones, as Go or a click
/// would bring them.
#[test]
fn liv_09_the_live_slide_has_its_new_words_while_the_screen_keeps_the_old() {
    let mut show = show();
    let on = Command::ToSlide {
        item: "song1".into(),
        index: 0,
    };
    show.apply(1000, on).unwrap();
    let screen = show.scene("room").unwrap();
    let mut song = morning();
    song["parts"][0]["text"] = json!("The morning stays");
    show.save_song(from_value(song).unwrap()).unwrap();
    show.break_songs(&mut |_, _| true);
    let slides = show.item_scenes("song1", &[0]);
    assert_eq!(texts(&slides), [(0, "The morning stays")]);
    assert_eq!(slides[0].scene, Some(clicked(&show, "song1", 0)));
    assert_ne!(slides[0].scene, Some(screen.clone()));
    assert_eq!(show.scene("room").unwrap(), screen);
}

/// SNG-05, SNG-15: from the song as it is typed. The library has another text under that id, or no such song.
#[test]
fn sng_05_the_slides_of_a_typed_song_are_its_own_in_the_order_of_the_text() {
    let mut show = show();
    look(&mut show, "two");
    for id in ["morning", "new"] {
        let song: Song = from_value(json!({"id": id, "title": "Typed", "parts": [
            {"label": "V1", "text": "First [G]typed", "translations": {"Dutch": "Eerst"}},
            {"label": "C", "text": "Sung\n\ntwice"},
            {"label": "C", "text": "Another chorus"}],
            "arrangements": {"Standard": "C"}}))
        .unwrap();
        let parts = show.broken(&song, &mut |_, _| true);
        let before = show.clone();
        let slides = show.typed_scenes(&song, &parts, &[3, 0, 1, 2, 4]);
        assert!(show == before, "asking changes nothing");
        assert_eq!(
            texts(&slides),
            [
                (3, "Another chorus"),
                (0, "First typed"),
                (1, "Sung"),
                (2, "twice")
            ]
        );
        let on = |i: usize| slides[i].scene.as_ref().unwrap().slide.as_ref().unwrap();
        assert_eq!(on(1).boxes[0].text, "First typed");
        assert_eq!(on(1).boxes[0].second.as_ref().unwrap().text, "Eerst");
        assert_eq!(on(0).boxes[0].text, "Another chorus");
        // The room's layout of this look: one size with the other slides of the text.
        assert_eq!(
            on(0).boxes[0].same_size_as,
            ["First typed", "Sung", "twice", "Another chorus"]
        );
    }
}
