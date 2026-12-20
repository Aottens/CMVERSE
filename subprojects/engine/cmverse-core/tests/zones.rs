//! Wide pictures and zones (LAY-07, the core's half): boxes placed against a zone of a layout.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Command, Layer, Layout, Library, Service, Show};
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
