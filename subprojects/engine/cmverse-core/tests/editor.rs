//! The layout editor's rules (LAY-08, LAY-06 overlap): what `Layout::check` refuses at *Save*.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{CoreError, Layout, Library};
use serde_json::{from_value, json, to_value, Value};

/// A layout of `w` x `h` with `boxes` and `zones`, a stage layout when `stage`.
fn layout(w: f64, h: f64, stage: bool, boxes: Value, zones: Value) -> Layout {
    from_value(
        json!({"id": "l", "name": "Singers", "width": w, "height": h, "stage": stage,
        "boxes": boxes, "zones": zones}),
    )
    .unwrap()
}

fn b(x: f64, y: f64, w: f64, h: f64) -> Value {
    json!({"x": x, "y": y, "w": w, "h": h, "content": "slide"})
}

#[test]
fn lay_08_a_layout_says_whether_it_is_a_stage_layout_and_the_begun_stage_is_one() {
    let mut library = Library::default();
    library.begin();
    assert!(library.layouts["stage"].stage);
    assert!(!library.layouts["full-text"].stage);
    // Not a stage layout: left out of the file, and a file without it reads as not one.
    let plain = layout(1920.0, 1080.0, false, json!([]), json!([]));
    assert!(to_value(&plain).unwrap().get("stage").is_none());
    let read: Layout =
        from_value(json!({"id": "l", "name": "l", "width": 1920, "height": 1080, "boxes": []}))
            .unwrap();
    assert!(!read.stage);
    let stage = layout(1920.0, 1080.0, true, json!([]), json!([]));
    assert_eq!(to_value(&stage).unwrap()["stage"], json!(true));
}

#[test]
fn lay_08_every_begun_layout_passes_the_check() {
    let mut library = Library::default();
    library.begin();
    for (id, l) in &library.layouts {
        assert_eq!(l.check(), Ok(()), "{id}");
    }
}

#[test]
fn lay_08_the_size_is_16_to_16384_units_a_side() {
    for (w, h) in [(16.0, 16.0), (16384.0, 16384.0), (5760.0, 1080.0)] {
        assert_eq!(
            layout(w, h, false, json!([]), json!([])).check(),
            Ok(()),
            "{w} x {h}"
        );
    }
    for (w, h) in [
        (15.0, 1080.0),
        (1920.0, 15.9),
        (16385.0, 1080.0),
        (1920.0, 0.0),
        (-1920.0, 1080.0),
    ] {
        assert!(
            matches!(
                layout(w, h, false, json!([]), json!([])).check(),
                Err(CoreError::LayoutSize { .. })
            ),
            "{w} x {h}"
        );
    }
}

#[test]
fn lay_08_zone_names_are_not_empty_and_unique() {
    let zones = |a: &str, b: &str| json!([{"name": a, "x": 0, "y": 0, "w": 960, "h": 1080}, {"name": b, "x": 960, "y": 0, "w": 960, "h": 1080}]);
    assert_eq!(
        layout(1920.0, 1080.0, false, json!([]), zones("Left", "Right")).check(),
        Ok(())
    );
    assert_eq!(
        layout(1920.0, 1080.0, false, json!([]), zones("Left", "Left")).check(),
        Err(CoreError::DoubleZone {
            layout: "Singers".into(),
            zone: "Left".into()
        })
    );
    for empty in ["", "  "] {
        assert_eq!(
            layout(1920.0, 1080.0, false, json!([]), zones("Left", empty)).check(),
            Err(CoreError::NoZoneName("Singers".into()))
        );
    }
}

#[test]
fn lay_08_a_zone_lies_inside_the_canvas() {
    let zone = |x: f64, y: f64, w: f64, h: f64| json!([{"name": "Centre", "x": x, "y": y, "w": w, "h": h}]);
    // Exactly the canvas, and touching its edges, is inside.
    for z in [
        zone(0.0, 0.0, 1920.0, 1080.0),
        zone(1000.0, 500.0, 920.0, 580.0),
    ] {
        assert_eq!(layout(1920.0, 1080.0, false, json!([]), z).check(), Ok(()));
    }
    for z in [
        zone(-1.0, 0.0, 100.0, 100.0),
        zone(0.0, -1.0, 100.0, 100.0),
        zone(1821.0, 0.0, 100.0, 100.0),
        zone(0.0, 981.0, 100.0, 100.0),
        zone(0.0, 0.0, 0.0, 100.0),
    ] {
        assert_eq!(
            layout(1920.0, 1080.0, false, json!([]), z.clone()).check(),
            Err(CoreError::ZoneOutside {
                layout: "Singers".into(),
                zone: "Centre".into()
            }),
            "{z}"
        );
    }
}

#[test]
fn lay_06_boxes_of_a_stage_layout_do_not_overlap_but_may_touch() {
    let touching = json!([
        b(0.0, 0.0, 100.0, 100.0),
        b(100.0, 0.0, 100.0, 100.0),
        b(0.0, 100.0, 200.0, 50.0)
    ]);
    assert_eq!(
        layout(1920.0, 1080.0, true, touching, json!([])).check(),
        Ok(())
    );
    let over = json!([
        b(0.0, 0.0, 100.0, 100.0),
        b(300.0, 0.0, 10.0, 10.0),
        b(99.0, 99.0, 100.0, 100.0)
    ]);
    assert_eq!(
        layout(1920.0, 1080.0, true, over.clone(), json!([])).check(),
        Err(CoreError::StageOverlap {
            layout: "Singers".into(),
            a: 1,
            b: 3
        })
    );
    // Not a stage layout: boxes may lie over each other.
    assert_eq!(
        layout(1920.0, 1080.0, false, over, json!([])).check(),
        Ok(())
    );
}

#[test]
fn lay_06_overlap_is_counted_on_the_canvas_with_the_boxes_zones() {
    let zones = json!([{"name": "Right", "x": 960, "y": 0, "w": 960, "h": 1080}]);
    let mut right = b(0.0, 0.0, 100.0, 100.0);
    right["zone"] = json!("Right");
    // At x 960 on the canvas: apart from a box at 0.
    let apart = json!([b(0.0, 0.0, 100.0, 100.0), right.clone()]);
    assert_eq!(
        layout(1920.0, 1080.0, true, apart, zones.clone()).check(),
        Ok(())
    );
    // Over a box at 1000 on the canvas.
    let over = json!([b(1000.0, 50.0, 100.0, 100.0), right.clone()]);
    assert_eq!(
        layout(1920.0, 1080.0, true, over, zones).check(),
        Err(CoreError::StageOverlap {
            layout: "Singers".into(),
            a: 1,
            b: 2
        })
    );
    // A zone the layout lacks: counted from the canvas, so over a box at 0.
    let lacking = json!([b(50.0, 50.0, 100.0, 100.0), right]);
    assert_eq!(
        layout(1920.0, 1080.0, true, lacking, json!([])).check(),
        Err(CoreError::StageOverlap {
            layout: "Singers".into(),
            a: 1,
            b: 2
        })
    );
}

#[test]
fn lay_08_the_checks_say_in_plain_words_what_is_wrong() {
    let size = layout(10.0, 1080.0, false, json!([]), json!([]))
        .check()
        .unwrap_err();
    assert_eq!(
        size.to_string(),
        "The layout “Singers” must be 16 to 16384 units on each side."
    );
    let over = layout(
        1920.0,
        1080.0,
        true,
        json!([b(0.0, 0.0, 10.0, 10.0), b(5.0, 5.0, 10.0, 10.0)]),
        json!([]),
    )
    .check()
    .unwrap_err();
    assert_eq!(
        over.to_string(),
        "Boxes 1 and 2 of the stage layout “Singers” lie over each other."
    );
}
