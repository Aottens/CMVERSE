//! LAY-06: the arrangement on the stage, with the live place marked in its own type. Measured on the drawn picture: the
//! text is white, the mark yellow.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use common::*;
use serde_json::{json, Value};

const BOX: [f64; 4] = [100.0, 100.0, 1700.0, 300.0];
const YELLOW: [u8; 4] = [255, 220, 0, 255];
const LINE: &str = "V1 C V2 C";

fn is_white(p: [u8; 4]) -> bool {
    p[3] >= 128 && p[2] >= 200
}

fn is_yellow(p: [u8; 4]) -> bool {
    p[3] >= 128 && p[2] < 128
}

/// The arrangement in white at size 80, left, with `start..end` marked in yellow at `size`.
fn marked(area: [f64; 4], text: &str, start: usize, end: usize, size: f64) -> Value {
    let mut b = common::text(area, text, json!({"size": 80, "align": "left"}));
    b["mark"] = json!({"start": start, "end": end,
        "style": {"weight": 400, "size": size, "align": "left", "color": YELLOW}});
    b
}

#[test]
fn lay_06_the_place_is_drawn_in_the_marks_colour_where_it_stands() {
    let all_white = clean(&[common::text(
        BOX,
        LINE,
        json!({"size": 80, "align": "left"}),
    )]);
    let drawing = clean(&[marked(BOX, LINE, 5, 7, 80.0)]);
    let yellow = drawing.bounds_of(is_yellow).expect("the mark is drawn");
    let white = drawing.bounds_of(is_white).expect("the rest is drawn");
    assert!(
        white[0] < yellow[0] && yellow[2] < white[2],
        "V2 lies between V1 C and C: white {white:?}, yellow {yellow:?}"
    );
    let ink = drawing.solid();
    let before = all_white.solid();
    for i in 0..4 {
        near(
            ink[i],
            before[i],
            1.0,
            "the mark at the same size moves nothing",
        );
    }
    let alone = clean(&[common::text(
        BOX,
        "V2",
        json!({"size": 80, "align": "left"}),
    )])
    .solid();
    near(
        yellow[2] - yellow[0],
        alone[2] - alone[0],
        2.0,
        "the width of V2",
    );
}

#[test]
fn lay_06_the_mark_has_its_own_size_in_proportion() {
    let drawing = clean(&[marked(BOX, LINE, 5, 7, 120.0)]);
    let yellow = drawing.bounds_of(is_yellow).unwrap();
    let white = drawing.bounds_of(is_white).unwrap();
    near(
        yellow[3] - yellow[1],
        CAP * 120.0,
        3.0,
        "the mark's capitals",
    );
    near(white[3] - white[1], CAP * 80.0, 3.0, "the rest's capitals");
}

#[test]
fn lay_06_the_mark_shrinks_with_the_text() {
    // Wide and low: one line, too high for the mark at 160.
    let area = [100.0, 100.0, 1700.0, 150.0];
    let drawing = clean(&[marked(area, LINE, 5, 7, 160.0)]);
    inside(&drawing, area, "everything in the box");
    let yellow = drawing.bounds_of(is_yellow).unwrap();
    let white = drawing.bounds_of(is_white).unwrap();
    let ratio = (yellow[3] - yellow[1]) / (white[3] - white[1]);
    near(ratio, 2.0, 0.1, "the mark keeps its proportion");
}

#[test]
fn lay_06_a_mark_that_does_not_fit_the_text_is_left_out() {
    for (text, start, end) in [(LINE, 20, 30), (LINE, 7, 5), ("ÜBER C", 1, 3)] {
        let drawing = clean(&[marked(BOX, text, start, end, 80.0)]);
        assert!(
            drawing.bounds_of(is_white).is_some(),
            "{text} {start}..{end}: the text is drawn"
        );
    }
    let drawing = clean(&[marked(BOX, LINE, 20, 30, 80.0)]);
    assert!(
        drawing.bounds_of(is_yellow).is_none(),
        "no mark outside the text"
    );
}
