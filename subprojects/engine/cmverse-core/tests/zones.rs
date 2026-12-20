//! Wide pictures and zones (LAY-07, the core's half): boxes placed against a zone of a layout.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Command, Layer, Layout, Library, Look, Rect, Scene, Service, Show};
use serde_json::{from_value, json, to_value, Value};

/// A room of 5760 x 1080 in three zones, its slide box `x` from the corner of `zone` (none: of the canvas).
fn wide(centre_x: f64, zone: Value) -> Value {
    let mut slide = json!({"x": 100, "y": 50, "w": 1720, "h": 980, "content": "slide"});
    if !zone.is_null() {
        slide["zone"] = zone;
    }
    json!({"id": "wide", "name": "Wide", "width": 5760, "height": 1080, "safe": 0.05,
        "zones": [
            {"name": "Left", "x": 0, "y": 0, "w": 1920, "h": 1080},
            {"name": "Centre", "x": centre_x, "y": 0, "w": 1920, "h": 1080},
            {"name": "Right", "x": 3840, "y": 0, "w": 1920, "h": 1080}],
        "boxes": [slide, {"x": 10, "y": 20, "w": 300, "h": 40, "content": "title"}]})
}

/// The room's slide layer after Go, with `layout` as its layout.
fn room(layout: Value) -> Layer {
    let library: Library = from_value(json!({
        "layouts": {"wide": layout},
        "looks": {"service": {"id": "service", "name": "Service", "leading": "room", "screens": {"room": "wide"}}}
    }))
    .unwrap();
    let service: Service = from_value(json!({"id": "s", "name": "s", "look": "service", "items": [
        {"id": "hello", "kind": "slides", "title": "Hello", "slides": ["hello 1"]}]}))
    .unwrap();
    let mut show = Show::new(library, service).unwrap();
    show.apply(1000, Command::Go).unwrap();
    show.scene("room").unwrap().slide.unwrap()
}

fn place(layer: &Layer, i: usize) -> [f32; 4] {
    let b = &layer.boxes[i];
    [b.x, b.y, b.w, b.h]
}

#[test]
fn lay_07_a_box_against_a_zone_is_counted_from_the_zones_top_left_corner() {
    let layer = room(wide(1920.0, json!("Centre")));
    assert_eq!(place(&layer, 0), [2020.0, 50.0, 1720.0, 980.0]);
    // The box without a zone stays where it is.
    assert_eq!(place(&layer, 1), [10.0, 20.0, 300.0, 40.0]);
}

#[test]
fn lay_07_a_moved_zone_takes_its_boxes_along() {
    let layer = room(wide(2000.0, json!("Centre")));
    assert_eq!(place(&layer, 0), [2100.0, 50.0, 1720.0, 980.0]);
}

#[test]
fn lay_07_without_a_zone_or_against_one_the_layout_lacks_a_box_is_counted_from_the_canvas() {
    for zone in [Value::Null, json!("Nowhere")] {
        let layer = room(wide(1920.0, zone.clone()));
        assert_eq!(place(&layer, 0), [100.0, 50.0, 1720.0, 980.0], "{zone}");
    }
}

#[test]
fn lay_07_the_safe_area_and_the_size_are_the_canvases_not_a_zones() {
    let layer = room(wide(1920.0, json!("Centre")));
    assert_eq!(
        (layer.width, layer.height, layer.safe),
        (5760.0, 1080.0, 0.05)
    );
}

#[test]
fn lay_07_a_layout_keeps_its_zones_and_one_without_reads_and_writes_as_before() {
    let with: Layout = from_value(wide(1920.0, json!("Centre"))).unwrap();
    let written = to_value(&with).unwrap();
    assert_eq!(
        written["zones"][1],
        json!({"name": "Centre", "x": 1920.0, "y": 0.0, "w": 1920.0, "h": 1080.0})
    );
    assert_eq!(written["boxes"][0]["zone"], "Centre");
    assert!(written["boxes"][1].get("zone").is_none(), "{written}");
    let plain: Layout = from_value(
        json!({"id": "full", "name": "Full", "width": 1920, "height": 1080,
        "boxes": [{"x": 0, "y": 0, "w": 1920, "h": 1080, "content": "slide"}]}),
    )
    .unwrap();
    let written = to_value(&plain).unwrap();
    assert!(written.get("zones").is_none(), "{written}");
    assert!(written["boxes"][0].get("zone").is_none(), "{written}");
}

/// A show whose look has the room on `wide` (zones) for songs and on `plain` (none) for slides, and `stream` as given.
fn zoned(stream: Value) -> Show {
    let plain = json!({"id": "plain", "name": "Plain", "width": 5760, "height": 1080,
        "boxes": [{"x": 100, "y": 50, "w": 5560, "h": 980, "content": "slide"}]});
    let library: Library = from_value(json!({
        "songs": {"a": {"id": "a", "title": "A", "parts": [
            {"label": "V1", "text": "a V1"}, {"label": "C", "text": "a C"}],
            "arrangements": {"Standard": "V1 C"}}},
        "layouts": {"wide": wide(1920.0, json!("Centre")), "plain": plain},
        "looks": {
            "service": {"id": "service", "name": "Service", "leading": "room", "screens": {
                "room": {"layout": "wide", "kinds": {"slides": "plain"}}, "stream": stream}},
            "missing": {"id": "missing", "name": "Missing", "leading": "room", "screens": {
                "room": "wide", "stream": {"zone": {"screen": "hall", "zone": "Centre"}}}},
            "chain": {"id": "chain", "name": "Chain", "leading": "room", "screens": {
                "room": "wide", "lobby": {"zone": {"screen": "room", "zone": "Centre"}},
                "stream": {"zone": {"screen": "lobby", "zone": "Centre"}}}}
        }
    }))
    .unwrap();
    let service: Service = from_value(json!({"id": "s", "name": "s", "look": "service", "items": [
        {"id": "a", "kind": "song", "song": "a"},
        {"id": "hello", "kind": "slides", "title": "Hello", "slides": ["hello 1"]}]}))
    .unwrap();
    Show::new(library, service).unwrap()
}

fn centre_of_room() -> Value {
    json!({"zone": {"screen": "room", "zone": "Centre"}})
}

/// The room's scene as the stream sees it: the same, through `view`.
fn through(show: &Show, view: Option<Rect>) -> Scene {
    let mut scene = show.scene("room").unwrap();
    if let Some(layer) = scene.slide.as_mut() {
        layer.view = view;
    }
    scene
}

fn centre() -> Option<Rect> {
    Some(Rect {
        x: 1920.0,
        y: 0.0,
        w: 1920.0,
        h: 1080.0,
    })
}

#[test]
fn lay_07_a_screen_that_shows_a_zone_is_the_other_screens_scene_seen_through_it() {
    let mut show = zoned(centre_of_room());
    show.apply(1000, Command::Go).unwrap();
    assert_eq!(show.scene("room").unwrap().slide.unwrap().view, None);
    assert_eq!(show.scene("stream").unwrap(), through(&show, centre()));
}

#[test]
fn lay_07_a_screen_that_shows_a_zone_changes_with_the_same_go() {
    let mut show = zoned(centre_of_room());
    show.apply(1000, Command::Go).unwrap();
    let before = show.scene("stream").unwrap();
    show.apply(2000, Command::Go).unwrap();
    let after = show.scene("stream").unwrap();
    assert_ne!(before, after);
    assert_eq!(after, through(&show, centre()));
}

#[test]
fn lay_07_where_the_layout_of_the_moment_has_no_such_zone_the_other_screen_is_shown_whole() {
    let mut show = zoned(centre_of_room());
    for t in 1..=3 {
        show.apply(t * 1000, Command::Go).unwrap();
    }
    // The slides item: the room is on `plain`, which has no zones.
    assert_eq!(
        show.scene("room").unwrap().slide.unwrap().boxes[0].text,
        "hello 1"
    );
    assert_eq!(show.scene("stream").unwrap(), through(&show, None));
}

#[test]
fn lay_07_a_look_whose_zone_screen_names_a_screen_it_lacks_or_one_that_shows_a_zone_is_refused_when_chosen(
) {
    for (look, other) in [("missing", "hall"), ("chain", "lobby")] {
        let mut show = zoned(centre_of_room());
        let refused = show
            .apply(1000, Command::ChooseLook(look.into()))
            .unwrap_err()
            .to_string();
        assert!(
            refused.contains("stream") && refused.contains(other),
            "{look}: {refused}"
        );
    }
}

#[test]
fn lay_07_a_look_with_a_screen_that_shows_a_zone_reads_and_writes_as_it_was() {
    let look: Look = from_value(json!({"id": "l", "name": "L", "screens": {
        "room": "wide", "stream": {"zone": {"screen": "room", "zone": "Centre"}}}}))
    .unwrap();
    let written = to_value(&look).unwrap();
    assert_eq!(
        written["screens"]["stream"]["zone"],
        json!({"screen": "room", "zone": "Centre"})
    );
    assert_eq!(from_value::<Look>(written).unwrap(), look);
}

#[test]
fn lay_07_a_zone_screen_that_cannot_be_shown_fails_alone_and_the_other_screens_go_on() {
    // A service may open with such a look: only that screen says why.
    let mut show = zoned(json!({"zone": {"screen": "hall", "zone": "Centre"}}));
    show.apply(1000, Command::Go).unwrap();
    assert!(show.scene("room").unwrap().slide.is_some());
    let said = show.scene("stream").unwrap_err().to_string();
    assert!(said.contains("stream") && said.contains("hall"), "{said}");
}
