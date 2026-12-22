//! LAY-01..03, the core's half: what a layout says about boxes and type travels to the scene. The drawing is tested
//! in `subprojects/output`.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{
    scene, Air, Align, Command, Layer, Layout, Library, LiveSlide, LiveState, Look, Service, Show,
    TextStyle, VerticalAlign,
};
use serde_json::{from_value, json, to_value, Value};

/// What the room shows for a slide of a song with three parts, of which the arrangement leaves B out.
fn layer(layout: Value, live: LiveSlide) -> Layer {
    let mut layout = layout;
    layout["id"] = json!("full");
    layout["name"] = json!("Full");
    let library: Library = from_value(json!({
        "layouts": {"full": layout},
        "songs": {"s": {"id": "s", "title": "Lanterns", "arrangements": {"Standard": "V1 C V1"}, "parts": [
            {"label": "V1", "text": "one"}, {"label": "C", "text": "two"}, {"label": "B", "text": "three"}]}}
    }))
    .unwrap();
    let service: Service = from_value(json!({"id": "svc", "name": "Sunday", "look": "l",
        "items": [{"id": "i", "kind": "song", "song": "s"}]}))
    .unwrap();
    let look: Look =
        from_value(json!({"id": "l", "name": "Service", "screens": {"room": "full"}})).unwrap();
    let live: LiveState = from_value(json!({ "slide": live })).unwrap();
    scene(&library, &service, &look, &live, "room")
        .unwrap()
        .slide
        .unwrap()
}

fn first() -> LiveSlide {
    LiveSlide {
        item: "i".into(),
        index: 0,
        aside: None,
        piece: 0,
    }
}

fn layout(boxes: Value) -> Value {
    json!({"width": 1920, "height": 1080, "boxes": boxes})
}

#[test]
fn lay_01_every_kind_of_box_travels_in_its_order() {
    let boxes = json!([
        {"x": 0, "y": 900, "w": 1920, "h": 180, "content": {"shape": [10, 20, 30, 128]}, "opacity": 0.5, "radius": 12},
        {"x": 1, "y": 2, "w": 3, "h": 4, "content": "slide"},
        {"x": 5, "y": 6, "w": 7, "h": 8, "content": "title"},
        {"x": 9, "y": 10, "w": 11, "h": 12, "content": {"text": "Coffee after the service"}}
    ]);
    let layer = layer(layout(boxes), first());
    let texts: Vec<&str> = layer.boxes.iter().map(|b| b.text.as_str()).collect();
    assert_eq!(texts, ["", "one", "Lanterns", "Coffee after the service"]);
    let shape = &layer.boxes[0];
    assert_eq!(
        (shape.fill, shape.opacity, shape.radius),
        (Some([10, 20, 30, 128]), 0.5, 12.0)
    );
    for text in &layer.boxes[1..] {
        assert_eq!((text.fill, text.opacity, text.radius), (None, 1.0, 0.0));
    }
}

#[test]
fn lay_02_the_type_travels_with_the_box() {
    let style = json!({
        "font": "Georgia", "weight": 400, "size": 96.0, "smallest": 40.0, "fill_box": true, "same_size": false,
        "line_spacing": 1.1, "letter_spacing": 0.05, "capitals": true, "color": [255, 240, 200, 255],
        "align": "left", "vertical": "bottom",
        "outline": {"width": 0.05, "color": [0, 0, 0, 255]},
        "shadow": {"x": 0.04, "y": 0.06, "blur": 0.1, "color": [0, 0, 0, 200]},
        "plate": {"per_line": true, "margin": 0.2, "color": [0, 0, 80, 160]}
    });
    let boxes = json!([{"x": 1, "y": 2, "w": 3, "h": 4, "content": "slide", "style": style}]);
    let got = layer(layout(boxes), first());
    assert_eq!(
        got.boxes[0].style,
        from_value::<TextStyle>(style.clone()).unwrap()
    );
    // Nothing is lost on the way to the output.
    assert_eq!(
        from_value::<TextStyle>(to_value(&got.boxes[0].style).unwrap()).unwrap(),
        got.boxes[0].style
    );
}

#[test]
fn lay_02_a_layout_without_type_still_loads() {
    let old = json!({"id": "full", "name": "Full", "width": 1920, "height": 1080,
        "boxes": [{"x": 160, "y": 140, "w": 1600, "h": 800, "content": "slide"}]});
    let style = from_value::<Layout>(old).unwrap().boxes[0].style.clone();
    assert_eq!(style, TextStyle::default());
    assert_eq!(style.font, "", "the app's own");
    assert_eq!(style.color, [255, 255, 255, 255]);
    assert_eq!(
        (style.align, style.vertical),
        (Align::Center, VerticalAlign::Middle)
    );
    assert!(!style.fill_box && !style.same_size && !style.capitals);
    assert!(style.size > 0.0 && style.line_spacing > 1.0);
}

#[test]
fn lay_03_the_safe_area_is_the_layouts() {
    // EBU R 95: 5 % at every edge for text, unless the layout says otherwise.
    assert_eq!(layer(layout(json!([])), first()).safe, 0.05);
    let mut wide = layout(json!([]));
    wide["safe"] = json!(0.0);
    assert_eq!(layer(wide, first()).safe, 0.0);
}

#[test]
fn lay_03_one_size_for_an_item_brings_the_texts_of_all_its_slides() {
    let boxes = |same: bool| {
        layout(json!([
            {"x": 1, "y": 2, "w": 3, "h": 4, "content": "slide", "style": {"same_size": same}},
            {"x": 1, "y": 2, "w": 3, "h": 4, "content": "title", "style": {"same_size": same}}
        ]))
    };
    let on = layer(boxes(true), first());
    // Each text once, and not the part the arrangement leaves out: it is no slide of this item.
    assert_eq!(on.boxes[0].same_size_as, ["one", "two"]);
    // A title is the same on every slide.
    assert!(on.boxes[1].same_size_as.is_empty());
    assert!(layer(boxes(false), first()).boxes[0]
        .same_size_as
        .is_empty());
    // A part from aside counts for itself as well: its own text is drawn, so it has to fit.
    let mut aside = first();
    aside.aside = Some("B".parse().unwrap());
    let aside = layer(boxes(true), aside);
    assert_eq!(aside.boxes[0].text, "three");
    assert_eq!(aside.boxes[0].same_size_as, ["one", "two"]);
}

/// What is on is saved as JSON (ENG-08): the type comes back from it to the last digit.
#[test]
fn lay_02_the_type_survives_saving() {
    let library: Library = from_value(json!({
        "layouts": {"full": {"id": "full", "name": "Full", "width": 1920, "height": 1080, "safe": 0.02, "boxes": [
            {"x": 1, "y": 2, "w": 3, "h": 4, "content": {"shape": [1, 2, 3, 4]}, "opacity": 0.3, "radius": 1.1},
            {"x": 1, "y": 2, "w": 3, "h": 4, "content": "slide", "style": {"size": 96.1, "same_size": true,
                "outline": {"width": 0.03, "color": [0, 0, 0, 255]}}}]}},
        "looks": {"l": {"id": "l", "name": "Service", "screens": {"room": "full"}}}
    }))
    .unwrap();
    let service: Service = from_value(json!({"id": "svc", "name": "Sunday", "look": "l",
        "items": [{"id": "i", "kind": "slides", "title": "Welcome", "slides": ["one", "two"]}]}))
    .unwrap();
    let mut show = Show::new(library, service).unwrap();
    show.apply(0, Command::Go).unwrap();
    // By way of a value, as the daemon writes it.
    let text = to_value(show.air()).unwrap().to_string();
    let air: Air = serde_json::from_str(&text).unwrap();
    assert_eq!(&air, show.air());
    assert_eq!(air.scene("room"), show.scene("room"));
    let boxes = air.scene("room").unwrap().slide.unwrap().boxes;
    assert_eq!(boxes[1].same_size_as, ["one", "two"]);
}
