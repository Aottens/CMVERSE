//! LAY-03: text always fits. Every pixel counts, outline, shadow and plate too.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use cmverse_core::Scene;
use cmverse_draw::{Painter, Problem};
use common::*;
use serde_json::{from_value, json, Value};

const BOX: [f64; 4] = [300.0, 200.0, 1200.0, 600.0];
const LINE: &str = "The harbour is waking in silence and the boats are coming home";

fn lines(n: usize) -> String {
    vec!["HHHH"; n].join("\n")
}

/// Everything that takes room around a letter.
fn dressed(mut style: Value) -> Value {
    style["outline"] = json!({"width": 0.06, "color": [0, 0, 0, 255]});
    style["shadow"] = json!({"x": 0.08, "y": 0.08, "blur": 0.1, "color": [0, 0, 0, 220]});
    style["plate"] = json!({"per_line": true, "margin": 0.15, "color": [0, 0, 120, 160]});
    style
}

#[test]
fn lay_03_text_that_fits_keeps_the_size_that_was_set() {
    let rows = clean(&[text(BOX, &lines(3), json!({"size": 120}))]).rows();
    assert_eq!(rows.len(), 3);
    near(rows[0].1 - rows[0].0, 120.0 * CAP, 1.0, "a capital");
}

#[test]
fn lay_03_text_that_does_not_fit_gets_smaller_and_no_smaller_than_needed() {
    let drawing = clean(&[text(BOX, &lines(12), json!({"size": 120}))]);
    inside(&drawing, BOX, "twelve lines");
    let rows = drawing.rows();
    assert_eq!(rows.len(), 12, "every line is there");
    // Twelve lines of 1.2 in 600: 41.7.
    near(rows[0].1 - rows[0].0, 41.7 * CAP, 1.5, "a capital");
}

#[test]
fn lay_03_a_word_is_never_broken_nor_cut() {
    let word = "H".repeat(56);
    let drawing = clean(&[text(BOX, &word, json!({"size": 120}))]);
    inside(&drawing, BOX, "one long word");
    assert_eq!(drawing.rows().len(), 1);
    let b = drawing.solid();
    assert!(b[2] - b[0] > 1150.0, "as wide as the box lets it: {b:?}");
    // An H has two legs, and none is missing.
    let y = (b[1] + (b[3] - b[1]) / 4.0) as u32;
    let legs = (1..1920)
        .filter(|&x| drawing.at(x, y)[3] >= 128 && drawing.at(x - 1, y)[3] < 128)
        .count();
    assert_eq!(legs, 112);
}

#[test]
fn lay_03_a_line_breaks_before_the_text_gets_smaller() {
    let rows = clean(&[text(BOX, LINE, json!({"size": 120, "capitals": true}))]).rows();
    assert!(rows.len() >= 3, "{rows:?}");
}

/// The owner's case (2026-12-17): a box made for two lines, and one typed line.
#[test]
fn lay_03_in_a_box_two_lines_high_a_long_line_breaks_before_it_shrinks() {
    let two_high = [300.0, 200.0, 1200.0, 250.0];
    let rows = |words: usize| {
        let line = vec!["HHHH"; words].join(" ");
        let drawing = clean(&[text(two_high, &line, json!({"size": 100}))]);
        inside(&drawing, two_high, &line);
        drawing.rows()
    };
    let capital = |rows: &[(f64, f64)]| rows[0].1 - rows[0].0;
    // Three words are as much as goes on a line at this size.
    let (one, two, more) = (rows(3), rows(6), rows(9));
    assert_eq!((one.len(), two.len(), more.len()), (1, 2, 2));
    near(capital(&one), 100.0 * CAP, 1.0, "fits on one line");
    near(
        capital(&two),
        100.0 * CAP,
        1.0,
        "two lines, at the size that was set",
    );
    let smaller = capital(&more);
    assert!(smaller < 90.0 * CAP && smaller > 60.0 * CAP, "{smaller}");
}

#[test]
fn lay_03_fill_the_box_grows_until_it_is_full() {
    let grown = |words: &str| clean(&[text(BOX, words, json!({"size": 20, "fill_box": true}))]);
    let wide = grown("HHHHHHHH");
    inside(&wide, BOX, "one word");
    let b = wide.solid();
    assert!(b[2] - b[0] > 1120.0, "as wide as the box: {b:?}");
    let tall = grown(&lines(4));
    inside(&tall, BOX, "four lines");
    // Four lines of 1.2 in 600 is 125.
    near(
        tall.rows()[0].1 - tall.rows()[0].0,
        125.0 * CAP,
        2.0,
        "a capital",
    );
    // It still gets smaller when it has to.
    let many = clean(&[text(
        BOX,
        &lines(12),
        json!({"size": 120, "fill_box": true}),
    )]);
    inside(&many, BOX, "twelve lines");
    assert_eq!(many.rows().len(), 12);
}

#[test]
fn lay_03_accents_and_tails_outside_the_line_stay_inside_the_box() {
    for vertical in ["top", "middle", "bottom"] {
        for spacing in [0.6, 1.0] {
            let style = json!({"size": 400, "line_spacing": spacing, "vertical": vertical, "fill_box": true});
            for words in ["Ǻ", "ǺẾǛ", "Ǻgjpq\nǺgjpq", "jffjf"] {
                let drawing = clean(&[text(BOX, words, style.clone())]);
                inside(&drawing, BOX, &format!("{words:?} {vertical} {spacing}"));
            }
        }
    }
}

#[test]
fn lay_03_outline_shadow_and_plate_stay_inside_the_box() {
    for align in ["left", "center", "right"] {
        for vertical in ["top", "middle", "bottom"] {
            for words in ["Hold on", LINE, &lines(9)] {
                let style = dressed(json!({"size": 200, "align": align, "vertical": vertical}));
                let drawing = clean(&[text(BOX, words, style)]);
                inside(&drawing, BOX, &format!("{words:?} {align} {vertical}"));
            }
        }
    }
}

#[test]
fn lay_03_nothing_runs_outside_the_safe_area() {
    let safe = |safe: f64, [x, y, w, h]: [f64; 4], vertical: &str| {
        let words = text(
            [x, y, w, h],
            &lines(20),
            json!({"size": 90, "vertical": vertical, "align": "left"}),
        );
        let scene: Scene = from_value(
            json!({"slide": {"width": 1920, "height": 1080, "safe": safe, "boxes": [words]}}),
        )
        .unwrap();
        Painter::new().draw(&scene, 1920, 1080)
    };
    for vertical in ["top", "bottom"] {
        // 5 % is 96 beside and 54 above and below.
        let drawing = safe(0.05, FULL, vertical);
        assert_eq!(drawing.problems, []);
        assert_eq!(drawing.rows().len(), 20);
        inside(&drawing, [96.0, 54.0, 1728.0, 972.0], vertical);
        // A box that hangs over the edge of the canvas: without a safe area the canvas itself is the limit.
        let over = [-200.0, -200.0, 1000.0, 1000.0];
        let drawing = safe(0.0, over, vertical);
        assert_eq!(drawing.rows().len(), 20);
        inside(&drawing, [0.0, 0.0, 800.0, 800.0], vertical);
    }
    // All of it in the margin: shown where it is, because text that is gone is worse, and named.
    let margin = [100.0, 1030.0, 800.0, 40.0];
    let drawing = safe(0.05, margin, "middle");
    assert_eq!(drawing.problems, [Problem::OutsideSafeArea { place: 0 }]);
    assert_eq!(
        drawing.problems[0].to_string(),
        "Box 1 of the layout lies outside the safe area of the screen."
    );
    inside(&drawing, margin, "in the margin");
}

#[test]
fn lay_03_one_size_for_a_whole_item() {
    let capital = |words: &str, all: &[&str], style: Value| {
        let mut one = text(BOX, words, style);
        one["same_size_as"] = json!(all);
        let drawing = clean(&[one]);
        inside(&drawing, BOX, words);
        let rows = drawing.rows();
        rows[0].1 - rows[0].0
    };
    let (short, full) = ("H", lines(12));
    let item = [short, "HH\nHH", full.as_str()];
    for style in [
        json!({"size": 120}),
        json!({"size": 120, "fill_box": true}),
        dressed(json!({"size": 120})),
    ] {
        // With a plate behind it a capital cannot be seen by its alpha.
        let mut style = style;
        style["plate"] = Value::Null;
        let alone = capital(&full, &[], style.clone());
        for words in item {
            near(
                capital(words, &item, style.clone()),
                alone,
                1.0,
                "the size of the fullest slide",
            );
        }
        assert!(
            capital(short, &[], style) > alone * 2.0,
            "by itself it is larger"
        );
    }
    // A part from aside that is fuller than any slide still fits.
    let aside = lines(20);
    let mut one = text(BOX, &aside, json!({"size": 120}));
    one["same_size_as"] = json!(item);
    let drawing = clean(&[one]);
    inside(&drawing, BOX, "a part from aside");
    assert_eq!(drawing.rows().len(), 20);
}

/// A slide without end is a fault of its own, named when it comes on. It may not take the others with it.
#[test]
fn lay_03_a_slide_that_fits_at_no_size_leaves_the_others_as_they_are() {
    let endless = "x".repeat(5000);
    let style = json!({"size": 120});
    let alone = clean(&[text(BOX, "Hold on", style.clone())]);
    let mut one = text(BOX, "Hold on", style.clone());
    one["same_size_as"] = json!(["Hold on", endless]);
    assert!(clean(&[one]).pixels == alone.pixels);
    assert_eq!(
        draw(&[text(BOX, &endless, style)]).problems,
        [Problem::NoRoom { place: 0 }]
    );
}

#[test]
fn lay_03_a_size_set_below_the_smallest_is_no_text_that_does_not_fit() {
    clean(&[text(BOX, "Hold on", json!({"size": 40, "smallest": 60}))]);
}

#[test]
fn lay_03_text_below_the_smallest_size_is_shown_and_named() {
    let at = |smallest: f64| {
        draw(&[text(
            BOX,
            &lines(12),
            json!({"size": 120, "smallest": smallest}),
        )])
    };
    assert_eq!(at(41.0).problems, []);
    let drawing = at(50.0);
    let [Problem::TooSmall {
        place: 0,
        size,
        smallest,
    }] = drawing.problems[..]
    else {
        panic!("{:?}", drawing.problems)
    };
    near(size.into(), 41.7, 0.7, "the size it has");
    assert_eq!(smallest, 50.0);
    assert_eq!(
        Problem::TooSmall {
            place: 0,
            size: 41.6,
            smallest: 50.0
        }
        .to_string(),
        "The text in box 1 of the layout only fits at size 41, and its smallest size is 50."
    );
    inside(&drawing, BOX, "still whole");
    assert_eq!(drawing.rows().len(), 12);
}

#[test]
fn lay_03_empty_lines_and_line_ends_of_windows() {
    let plain = clean(&[text(BOX, "H\n\nH", json!({"size": 100}))]);
    let rows = plain.rows();
    assert_eq!(rows.len(), 2);
    near(
        rows[1].0 - rows[0].0,
        240.0,
        1.0,
        "an empty line takes its room",
    );
    let windows = clean(&[text(BOX, "H\r\n\r\nH", json!({"size": 100}))]);
    assert!(windows.pixels == plain.pixels);
    for nothing in ["", " ", "\n\n"] {
        assert!(clean(&[text(BOX, nothing, json!({}))])
            .pixels
            .iter()
            .all(|&p| p == 0));
    }
}

/// 120 boxes, texts and styles by a fixed recipe: whatever the mix, nothing is outside its box.
#[test]
fn lay_03_whatever_the_layout_says_nothing_is_outside_its_box() {
    let mut seed = 7_u32;
    let mut pick = |n: u32| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) % n
    };
    let words: Vec<&str> =
        "the morning comes over Ǻlesund and every window is gold; Überraschungsvoll, één jaar!"
            .split(' ')
            .collect();
    let mut painter = Painter::new();
    for case in 0..120 {
        let area = [pick(900), pick(400), 60 + pick(1000), 30 + pick(600)].map(f64::from);
        let part = |n: u32| f64::from(n) / 100.0;
        let mut said = String::new();
        for _ in 0..=pick(40) {
            said += words[pick(words.len() as u32) as usize];
            said += if pick(6) == 0 { "\n" } else { " " };
        }
        let mut style = json!({
            "weight": 100 + 100 * pick(9), "size": 10 + pick(300), "fill_box": pick(2) == 0, "capitals": pick(3) == 0,
            "line_spacing": 0.6 + part(pick(150)), "letter_spacing": part(pick(40)) - 0.08,
            "align": (["left", "center", "right"][pick(3) as usize]),
            "vertical": (["top", "middle", "bottom"][pick(3) as usize])
        });
        if pick(2) == 0 {
            style["outline"] = json!({"width": part(pick(15)), "color": [0, 0, 0, 255]});
        }
        if pick(2) == 0 {
            style["shadow"] = json!({"x": part(pick(60)) - 0.3, "y": part(pick(60)) - 0.3, "blur": part(pick(40)),
                "color": [0, 0, 0, 255]});
        }
        if pick(2) == 0 {
            style["plate"] = json!({"per_line": pick(2) == 0, "margin": part(pick(50)), "color": [0, 0, 90, 128]});
        }
        let one = text(area, &said, style);
        let drawing = painter.draw(&scene(std::slice::from_ref(&one)), 1920, 1080);
        assert_eq!(drawing.problems, [], "case {case}: {one}");
        let [x, y, w, h] = area;
        let on = [x, y, w.min(1920.0 - x), h.min(1080.0 - y)];
        inside(&drawing, on, &format!("case {case}: {one}"));
        // Also in a small preview, where a pixel is four units.
        let small = painter.draw(&scene(std::slice::from_ref(&one)), 480, 270);
        inside(
            &small,
            on.map(|v| v / 4.0),
            &format!("case {case}, small: {one}"),
        );
    }
}

/// The same on every system (ADR-004): with the same font a line is as long and breaks at the same word. The numbers are
/// those of the Mac of 2026-12-17.
#[test]
fn lay_03_a_line_breaks_at_the_same_word_on_every_system() {
    let style = json!({"size": 110, "weight": 700, "align": "left", "vertical": "top"});
    let drawing = clean(&[text(BOX, LINE, style)]);
    let ends: Vec<f64> = drawing
        .rows()
        .iter()
        .map(|&(from, to)| {
            let x = (0..1920)
                .rev()
                .find(|&x| (from as u32..to as u32).any(|y| drawing.at(x, y)[3] >= 128));
            f64::from(x.unwrap())
        })
        .collect();
    let mac = [1487.0, 1233.0, 1219.0, 597.0];
    assert_eq!(ends.len(), mac.len(), "{ends:?}");
    for (got, want) in ends.iter().zip(mac) {
        near(*got, want, 1.0, &format!("{ends:?}"));
    }
}

/// Emoji are pictures in a font of the system, so only their place can be measured.
#[test]
fn lay_03_emoji_and_signs_that_are_not_letters() {
    for words in ["🎄", "🎄🕯️\n👨‍👩‍👧‍👦 Ǻ"] {
        for style in [
            json!({"size": 400, "line_spacing": 0.7, "fill_box": true}),
            dressed(json!({"size": 400, "fill_box": true})),
        ] {
            inside(&draw(&[text(BOX, words, style)]), BOX, words);
        }
    }
    // A tab, a soft hyphen, a joiner, a hard space and line ends from a word processor: no letter is missing.
    clean(&[text(
        BOX,
        "Hold\ton\u{ad}\u{200d}\u{a0}and\u{2028}on\u{b}and\u{feff} on",
        json!({}),
    )]);
}

/// SNG-06: the slides are broken with the answer of `fits`, so it must be that of the drawing. The size the drawing takes
/// is read from what it says of a text below its smallest size.
#[test]
fn sng_06_fits_says_what_the_drawing_does() {
    let twice = format!("{LINE}\n{LINE}");
    let mut two = text(BOX, &twice, json!({"size": 120, "smallest": 120}));
    two["second"] = json!({"text": twice, "style": {"size": 60}, "line_by_line": true});
    let mut chords = text(
        BOX,
        &twice.replace("har", "[G]har"),
        json!({"size": 120, "smallest": 120}),
    );
    chords["chords"] = json!({"size": 72});
    let plain = json!({"size": 120, "smallest": 120});
    for b in [
        text(BOX, &twice, plain.clone()),
        text(BOX, &lines(12), dressed(plain)),
        two,
        chords,
    ] {
        let scene = scene(&[b]);
        let mut painter = Painter::new();
        let drawing = painter.draw(&scene, 480, 270);
        let Some(Problem::TooSmall { size, .. }) = drawing.problems.first() else {
            panic!("it should not fit at 120: {:?}", drawing.problems);
        };
        let layer = scene.slide.as_ref().unwrap();
        assert!(painter.fits(layer, size - 0.05), "at {size}");
        assert!(!painter.fits(layer, size + 0.5), "above {size}");
    }
    // A box without room fits nothing, one without text everything.
    let mut painter = Painter::new();
    let outside = scene(&[text([-500.0, 0.0, 100.0, 100.0], "a", json!({}))]);
    assert!(!painter.fits(outside.slide.as_ref().unwrap(), 10.0));
    let empty = scene(&[text(BOX, " ", json!({}))]);
    assert!(painter.fits(empty.slide.as_ref().unwrap(), 4000.0));
}
