//! LAY-02: the type, measured on the drawn pixels. The app's own font is in the program, so that the numbers are the
//! same on every system.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use cmverse_draw::Problem;
use common::*;
use serde_json::{json, Value};

const BLACK: [u8; 4] = [0, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const BOX: [f64; 4] = [300.0, 200.0, 1200.0, 600.0];

/// How much of the picture is letter.
fn weight_of(style: Value) -> u64 {
    let drawing = clean(&[text(BOX, "Lanterns", style)]);
    drawing.pixels.chunks(4).map(|p| u64::from(p[3])).sum()
}

#[test]
fn lay_02_a_missing_font_is_named_and_replaced_by_our_own() {
    let own = clean(&[text(BOX, "Lanterns", json!({}))]);
    let gone = text(BOX, "Lanterns", json!({"font": "No Such Font 7"}));
    let drawing = draw(std::slice::from_ref(&gone));
    assert_eq!(
        drawing.problems,
        [Problem::MissingFont("No Such Font 7".into())]
    );
    assert_eq!(
        drawing.problems[0].to_string(),
        "The font “No Such Font 7” is not on this computer. CMVERSE uses its own, Inter, in its place."
    );
    assert!(drawing.pixels == own.pixels, "drawn in our own font");
    // Once, however many boxes ask for it.
    assert_eq!(draw(&[gone.clone(), gone]).problems.len(), 1);
    // Our own by its name, also where it is not installed.
    assert!(clean(&[text(BOX, "Lanterns", json!({"font": "inter"}))]).pixels == own.pixels);
}

#[test]
fn lay_02_fonts_come_from_the_computer() {
    // On every Mac and every Windows.
    if cfg!(any(target_os = "macos", target_os = "windows")) {
        let own = clean(&[text(BOX, "Lanterns", json!({}))]);
        let georgia = clean(&[text(BOX, "Lanterns", json!({"font": "Georgia"}))]);
        assert!(georgia.pixels != own.pixels);
    }
}

#[test]
fn lay_02_letters_that_no_font_has_are_named() {
    let drawing = draw(&[text(BOX, "Lanterns \u{10FFFD}", json!({}))]);
    assert_eq!(
        drawing.problems,
        [Problem::MissingLetters { place: 0, count: 1 }]
    );
    assert_eq!(
        drawing.problems[0].to_string(),
        "1 letter in box 1 of the layout is in no font on this computer."
    );
}

#[test]
fn lay_02_weight() {
    let ink: Vec<u64> = [100, 400, 700, 900]
        .map(|w| weight_of(json!({"weight": w})))
        .into();
    assert!(ink.windows(2).all(|w| w[1] > w[0] * 11 / 10), "{ink:?}");
}

#[test]
fn lay_02_size() {
    for size in [40.0, 100.0, 333.0] {
        let b = clean(&[text(BOX, "H", json!({"size": size}))]).solid();
        near(b[3] - b[1], size * CAP, 1.0, "height of a capital");
    }
}

#[test]
fn lay_02_line_spacing() {
    for spacing in [0.9, 1.2, 2.0] {
        let drawing = clean(&[text(
            BOX,
            "H\nH\nH",
            json!({"size": 100, "line_spacing": spacing}),
        )]);
        let rows = drawing.rows();
        assert_eq!(rows.len(), 3);
        near(
            rows[1].0 - rows[0].0,
            100.0 * spacing,
            1.0,
            "from line to line",
        );
        near(
            rows[2].0 - rows[1].0,
            100.0 * spacing,
            1.0,
            "from line to line",
        );
    }
}

#[test]
fn lay_02_letter_spacing() {
    let wide = |spacing: f64| {
        let b = clean(&[text(
            BOX,
            "HHH",
            json!({"size": 100, "letter_spacing": spacing}),
        )])
        .solid();
        // However far apart, the letters that are there stand in the middle.
        near((b[0] + b[2]) / 2.0, 900.0, 1.5, "the middle");
        b[2] - b[0]
    };
    near(wide(0.3) - wide(0.0), 60.0, 1.0, "two gaps of 30");
    near(wide(-0.05) - wide(0.0), -10.0, 1.0, "two gaps of −5");
}

#[test]
fn lay_02_capitals() {
    let capitals = clean(&[text(BOX, "Straße één", json!({"capitals": true}))]);
    let typed = clean(&[text(BOX, "STRASSE ÉÉN", json!({}))]);
    assert!(capitals.pixels == typed.pixels);
}

#[test]
fn lay_02_colour() {
    let drawing = clean(&[text(
        BOX,
        "H",
        json!({"size": 300, "weight": 900, "color": [255, 200, 40, 255]}),
    )]);
    let b = drawing.solid();
    assert_eq!(drawing.at(b[0] as u32 + 10, 500), [255, 200, 40, 255]);
    // Half transparent type.
    let faint = clean(&[text(
        BOX,
        "H",
        json!({"size": 300, "weight": 900, "color": [255, 200, 40, 100]}),
    )]);
    assert_eq!(faint.pixels.chunks(4).map(|p| p[3]).max(), Some(100));
}

#[test]
fn lay_02_alignment_in_both_directions() {
    let size = 100.0;
    for (align, vertical) in [("left", "top"), ("center", "middle"), ("right", "bottom")] {
        // An I has the same room on both sides.
        let style = json!({"size": size, "align": align, "vertical": vertical});
        let b = clean(&[text(BOX, "I", style)]).solid();
        let (left, right) = (b[0] - BOX[0], BOX[0] + BOX[2] - b[2]);
        let (above, below) = (b[1] - BOX[1], BOX[1] + BOX[3] - b[3]);
        match align {
            "left" => assert!(
                (0.0..15.0).contains(&left) && right > 1000.0,
                "{left} {right}"
            ),
            "right" => assert!(
                (0.0..15.0).contains(&right) && left > 1000.0,
                "{left} {right}"
            ),
            _ => near(left, right, 2.0, "left and right"),
        }
        match vertical {
            "top" => assert!(
                (0.0..40.0).contains(&above) && below > 400.0,
                "{above} {below}"
            ),
            "bottom" => assert!(
                (0.0..40.0).contains(&below) && above > 400.0,
                "{above} {below}"
            ),
            // The line is in the middle, and a capital nearly.
            _ => near(above, below, size * 0.08, "above and below"),
        }
    }
    // Every line by itself.
    let drawing = clean(&[text(
        BOX,
        "HHHH\nH",
        json!({"size": size, "align": "right"}),
    )]);
    let right_of = |from: f64, to: f64| {
        (0..1920)
            .rev()
            .find(|&x| (from as u32..to as u32).any(|y| drawing.at(x, y)[3] >= 128))
    };
    let rows = drawing.rows();
    assert_eq!(
        right_of(rows[0].0, rows[0].1),
        right_of(rows[1].0, rows[1].1)
    );
}

#[test]
fn lay_02_outline() {
    let style = |outline: Value| json!({"size": 200, "weight": 700, "outline": outline});
    let plain = clean(&[text(BOX, "H", style(Value::Null))]);
    let lined = clean(&[text(BOX, "H", style(json!({"width": 0.05, "color": BLUE})))]);
    let (p, l) = (plain.solid(), lined.solid());
    // 5 % of 200 is 10 outside the letter, on every side.
    for (side, grown) in [p[0] - l[0], p[1] - l[1], l[2] - p[2], l[3] - p[3]]
        .into_iter()
        .enumerate()
    {
        near(grown, 10.0, 1.0, &format!("side {side}"));
    }
    assert_eq!(lined.at(l[0] as u32 + 4, 500), BLUE);
    // The letter keeps its own thickness.
    let white = lined.bounds_of(|c| c[3] == 255 && c[0] >= 128).unwrap();
    for (a, b) in white.iter().zip(p) {
        near(*a, b, 1.0, "the letter itself");
    }
}

#[test]
fn lay_02_shadow() {
    let style = |blur: f64| json!({"size": 200, "shadow": {"x": 0.1, "y": 0.05, "blur": blur, "color": BLUE}});
    let plain = clean(&[text(BOX, "H", json!({"size": 200}))]).solid();
    let hard = clean(&[text(BOX, "H", style(0.0))]);
    let white = hard.bounds_of(|c| c[3] >= 128 && c[0] >= 128).unwrap();
    let blue = hard.bounds_of(|c| c == BLUE).unwrap();
    for (a, b) in white.iter().zip(plain) {
        near(*a, b, 1.0, "the letter lies on top, where it was");
    }
    near(blue[2] - plain[2], 20.0, 1.0, "10 % to the right");
    near(blue[3] - plain[3], 10.0, 1.0, "5 % down");
    // A soft one reaches further and is fainter there.
    let soft = clean(&[text(BOX, "H", style(0.1))]);
    let reach = soft.ink();
    assert!(
        reach[2] > blue[2] + 5.0 && reach[2] < blue[2] + 60.0,
        "{reach:?} {blue:?}"
    );
    assert!(soft.at(reach[2] as u32 - 1, 500)[3] < 40);
}

#[test]
fn lay_02_a_plate_behind_the_block_or_behind_each_line() {
    let style = |per_line: bool, margin: f64| {
        json!({"size": 100, "line_spacing": 1.2, "color": [255, 255, 255, 255],
            "plate": {"per_line": per_line, "margin": margin, "color": [0, 0, 255, 128]}})
    };
    let words = "HHHHHHHH\nH";
    let letters = clean(&[text(BOX, words, json!({"size": 100}))]);
    let (b, rows) = (letters.solid(), letters.rows());
    let last = (rows[1].0 as u32 + rows[1].1 as u32) / 2;

    let block = clean(&[text(BOX, words, style(false, 0.2))]);
    let plate = block.ink();
    // The margin is 20, and a letter has some room of its own beside it.
    for (side, out) in [b[0] - plate[0], plate[2] - b[2]].into_iter().enumerate() {
        assert!((20.0..40.0).contains(&out), "side {side}: {out}");
    }
    assert!(plate[1] < b[1] - 20.0 && plate[3] > b[3] + 20.0);
    assert_eq!(
        block.at(plate[0] as u32 + 5, last),
        [0, 0, 255, 128],
        "as wide as the widest line"
    );

    let lines = clean(&[text(BOX, words, style(true, 0.2))]);
    assert_eq!(lines.ink()[0], plate[0], "the widest line is the same");
    assert_eq!(
        lines.at(plate[0] as u32 + 5, last)[3],
        0,
        "the short line has a short plate"
    );
    // Where two plates meet the colour is not laid twice.
    let faint = lines
        .pixels
        .chunks(4)
        .filter(|p| p[0] == 0)
        .map(|p| p[3])
        .max();
    assert_eq!(faint, Some(128));

    // With a round corner, and nothing behind no text.
    let mut round = text(BOX, words, style(false, 0.2));
    round["radius"] = json!(30);
    assert_eq!(
        clean(&[round]).at(plate[0] as u32 + 3, plate[1] as u32 + 3)[3],
        0
    );
    assert!(clean(&[text(BOX, " ", style(false, 0.2))])
        .pixels
        .iter()
        .all(|&p| p == 0));
}

#[test]
fn lay_02_a_black_outline_a_shadow_and_a_plate_lie_in_their_order() {
    let style = json!({"size": 200, "weight": 700, "outline": {"width": 0.05, "color": BLACK},
        "shadow": {"x": 0.1, "y": 0.1, "blur": 0, "color": BLUE}, "plate": {"margin": 0.3, "color": [255, 0, 0, 255]}});
    let drawing = clean(&[text(BOX, "H", style)]);
    let b = drawing.bounds_of(|c| c == [255, 255, 255, 255]).unwrap();
    let (right, middle) = (b[2] as u32, 520);
    let along: Vec<[u8; 4]> = [right - 5, right + 5, right + 20, right + 45]
        .map(|x| drawing.at(x, middle))
        .into();
    assert_eq!(along, [[255, 255, 255, 255], BLACK, BLUE, [255, 0, 0, 255]]);
}
