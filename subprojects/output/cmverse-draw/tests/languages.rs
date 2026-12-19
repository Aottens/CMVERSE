//! LAY-04: two languages in one box, each with its own type, shrinking together. Measured on the drawn picture: the first
//! language is white, the second yellow, so every row of ink says which one it is.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use cmverse_draw::Drawing;
use common::*;
use serde_json::{json, Value};

const BOX: [f64; 4] = [160.0, 140.0, 1600.0, 800.0];
const YELLOW: [u8; 4] = [255, 220, 0, 255];

/// Capitals without round letters, so that a row of ink is as high as a capital.
const ONE: &str = "THE HILL";
const OTHER: &str = "THE INLET";

#[derive(Debug, PartialEq, Clone, Copy)]
enum Lang {
    First,
    Second,
}

fn is_white(p: [u8; 4]) -> bool {
    p[3] >= 128 && p[2] >= 200
}

fn is_yellow(p: [u8; 4]) -> bool {
    p[3] >= 128 && p[2] < 128
}

/// A box with both languages: the first in white at `size`, the second in yellow in `second`'s type.
fn both(
    area: [f64; 4],
    first: &str,
    size: f64,
    second: &str,
    style: Value,
    line_by_line: bool,
) -> Value {
    let mut b = text(area, first, json!({"size": size}));
    let mut st = json!({"weight": 400, "color": YELLOW});
    st.as_object_mut()
        .unwrap()
        .extend(style.as_object().unwrap().clone());
    b["second"] = json!({"text": second, "style": st, "line_by_line": line_by_line});
    b
}

/// Each row of ink, top down, with the language most of its pixels have.
fn languages(drawing: &Drawing) -> Vec<(Lang, f64)> {
    drawing
        .rows()
        .into_iter()
        .map(|(y0, y1)| {
            let (mut white, mut yellow) = (0, 0);
            for y in y0 as u32..y1 as u32 {
                for x in 0..u32::from(drawing.width) {
                    let p = drawing.at(x, y);
                    white += usize::from(is_white(p));
                    yellow += usize::from(is_yellow(p));
                }
            }
            assert!(white + yellow > 0, "a row from {y0} to {y1} with neither");
            let lang = if white >= yellow {
                Lang::First
            } else {
                Lang::Second
            };
            (lang, y1 - y0)
        })
        .collect()
}

fn order(drawing: &Drawing) -> Vec<Lang> {
    languages(drawing).into_iter().map(|(l, _)| l).collect()
}

#[test]
fn lay_04_under_each_other_the_second_is_a_block_below_the_first() {
    let first = format!("{ONE}\n{ONE}");
    let second = format!("{OTHER}\n{OTHER}");
    let drawing = clean(&[both(BOX, &first, 80.0, &second, json!({"size": 40}), false)]);
    let white = drawing.bounds_of(is_white).unwrap();
    let yellow = drawing.bounds_of(is_yellow).unwrap();
    assert!(
        white[3] <= yellow[1],
        "white ends at {}, yellow begins at {}",
        white[3],
        yellow[1]
    );
    use Lang::*;
    assert_eq!(order(&drawing), [First, First, Second, Second]);
    inside(&drawing, BOX, "both languages");
}

#[test]
fn lay_04_line_by_line_each_line_then_its_translation() {
    let first = format!("{ONE}\n{ONE}");
    let second = format!("{OTHER}\n{OTHER}");
    let drawing = clean(&[both(BOX, &first, 80.0, &second, json!({"size": 40}), true)]);
    use Lang::*;
    assert_eq!(order(&drawing), [First, Second, First, Second]);
}

#[test]
fn lay_04_line_by_line_with_more_lines_in_one_language_pairs_from_the_top_and_the_rest_comes_after()
{
    use Lang::*;
    let three = |s: &str| format!("{s}\n{s}\n{s}");
    let more_first = clean(&[both(
        BOX,
        &three(ONE),
        80.0,
        OTHER,
        json!({"size": 40}),
        true,
    )]);
    assert_eq!(order(&more_first), [First, Second, First, First]);
    let more_second = clean(&[both(
        BOX,
        ONE,
        80.0,
        &three(OTHER),
        json!({"size": 40}),
        true,
    )]);
    assert_eq!(order(&more_second), [First, Second, Second, Second]);
}

#[test]
fn lay_04_the_second_has_its_own_size_colour_and_capitals() {
    let drawing = clean(&[both(BOX, ONE, 80.0, OTHER, json!({"size": 40}), false)]);
    let rows = languages(&drawing);
    near(rows[0].1, 80.0 * CAP, 1.5, "a capital of the first");
    near(rows[1].1, 40.0 * CAP, 1.5, "a capital of the second");
    // Small letters without ascenders: only capitals make them as high as a capital.
    let low = clean(&[both(
        BOX,
        "mnuvw",
        80.0,
        "mnuvw",
        json!({"size": 80, "capitals": true}),
        false,
    )]);
    let rows = languages(&low);
    assert!(
        rows[1].1 > rows[0].1 * 1.2,
        "capitals in the second only: {rows:?}"
    );
}

#[test]
fn lay_04_both_get_smaller_by_the_same_part() {
    // 80 and 40 with a line spacing of 1.2 need 144 units; the box has 100.
    let area = [160.0, 500.0, 1600.0, 100.0];
    let drawing = clean(&[both(area, ONE, 80.0, OTHER, json!({"size": 40}), false)]);
    inside(&drawing, area, "both languages");
    let rows = languages(&drawing);
    assert_eq!(rows.len(), 2, "{rows:?}");
    let (first, second) = (rows[0].1, rows[1].1);
    assert!(first < 80.0 * CAP - 10.0, "the first got smaller: {first}");
    near(first, 100.0 / 1.8 * CAP, 2.5, "a capital of the first");
    near(second / first, 0.5, 0.05, "the second to the first");
}

#[test]
fn lay_04_one_size_for_an_item_counts_the_second_language_of_every_slide() {
    let area = [160.0, 300.0, 1600.0, 400.0];
    let alone = clean(&[both(area, ONE, 80.0, OTHER, json!({"size": 40}), false)]);
    let mut b = both(area, ONE, 80.0, OTHER, json!({"size": 40}), false);
    b["style"]["same_size"] = json!(true);
    // The other slide is short in the first language and long in the second.
    let long = [OTHER; 10].join("\n");
    b["same_size_as"] = json!([ONE, ONE]);
    b["second"]["same_size_as"] = json!([OTHER, long]);
    let together = clean(&[b]);
    let (alone, together) = (languages(&alone), languages(&together));
    assert!(
        together[0].1 < alone[0].1 - 5.0,
        "smaller for the other slide: {together:?}, {alone:?}"
    );
    near(
        together[1].1 / together[0].1,
        0.5,
        0.05,
        "the second to the first",
    );
}

/// FIX-22: a slide without a translation is drawn in the first language alone, at the size the translated slides need.
#[test]
fn lay_04_one_size_for_an_item_holds_on_a_slide_without_a_translation() {
    let area = [160.0, 300.0, 1600.0, 400.0];
    let alone = clean(&[text(area, ONE, json!({"size": 80}))]);
    let mut b = both(area, ONE, 80.0, "", json!({"size": 40}), false);
    b["style"]["same_size"] = json!(true);
    let long = [OTHER; 10].join("\n");
    b["same_size_as"] = json!([ONE, ONE]);
    b["second"]["same_size_as"] = json!(["", long]);
    let drawing = clean(&[b]);
    let rows = languages(&drawing);
    assert!(
        rows.iter().all(|(l, _)| *l == Lang::First),
        "no second: {rows:?}"
    );
    let alone = languages(&alone);
    assert!(
        rows[0].1 < alone[0].1 - 5.0,
        "smaller for the other slide: {rows:?}, {alone:?}"
    );
}

#[test]
fn lay_04_without_a_second_text_the_box_draws_as_before() {
    let plain = clean(&[text(BOX, ONE, json!({"size": 80}))]);
    let mut b = text(BOX, ONE, json!({"size": 80}));
    b["second"] = Value::Null;
    let same = clean(&[b]);
    assert_eq!(plain.pixels, same.pixels);
}
