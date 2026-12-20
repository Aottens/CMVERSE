//! LAY-06: chords drawn over their letters in a box that asks for them (SNG-13). Measured on the drawn picture: the text
//! is white, the chords yellow, a translation green. The core's half is `cmverse-core/tests/chords.rs`.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use cmverse_core::{Command, Library, Service, Show};
use cmverse_draw::{Drawing, Painter};
use common::*;
use serde_json::{from_value, json, Value};

const BOX: [f64; 4] = [100.0, 100.0, 1700.0, 800.0];
const SIZE: f64 = 80.0;
/// The chords' size: 60 % of the text's.
const CHORD: f64 = 48.0;
const YELLOW: [u8; 4] = [255, 214, 0, 255];
/// How far the ink of a chord's first letter may lie from that of the letter under it: their side bearings differ.
const OVER: f64 = 0.1 * SIZE;

fn is_white(p: [u8; 4]) -> bool {
    p[3] >= 128 && p[0] >= 200 && p[2] >= 200
}

fn is_yellow(p: [u8; 4]) -> bool {
    p[3] >= 128 && p[0] >= 200 && p[2] < 128
}

fn is_green(p: [u8; 4]) -> bool {
    p[3] >= 128 && p[0] < 128 && p[1] >= 200
}

/// White text at `SIZE`, left and top, with yellow chords at `CHORD`.
fn chorded(area: [f64; 4], text: &str) -> Value {
    let mut b = common::text(
        area,
        text,
        json!({"size": SIZE, "align": "left", "vertical": "top"}),
    );
    b["chords"] = json!({"weight": 400, "size": CHORD, "color": YELLOW});
    b
}

fn plain(area: [f64; 4], text: &str) -> Value {
    common::text(
        area,
        text,
        json!({"size": SIZE, "align": "left", "vertical": "top"}),
    )
}

/// The left edges of the runs of columns that hold a pixel of `wanted`, runs closer than `gap` taken as one.
fn runs(d: &Drawing, wanted: impl Fn([u8; 4]) -> bool, gap: u32) -> Vec<(f64, f64)> {
    let mut found: Vec<(u32, u32)> = Vec::new();
    for x in 0..u32::from(d.width) {
        if (0..u32::from(d.height)).any(|y| wanted(d.at(x, y))) {
            match found.last_mut() {
                Some(run) if x <= run.1 + gap => run.1 = x + 1,
                _ => found.push((x, x + 1)),
            }
        }
    }
    found
        .into_iter()
        .map(|(a, b)| (f64::from(a), f64::from(b)))
        .collect()
}

/// The bounds of `wanted` within the rows `y0..y1`.
fn bounds_in(
    d: &Drawing,
    wanted: impl Fn([u8; 4]) -> bool,
    (y0, y1): (f64, f64),
) -> Option<Bounds> {
    let mut found: Option<Bounds> = None;
    for y in y0 as u32..y1 as u32 {
        for x in 0..u32::from(d.width) {
            if wanted(d.at(x, y)) {
                let (x, y) = (f64::from(x), f64::from(y));
                let f = found.get_or_insert([x, y, x + 1.0, y + 1.0]);
                *f = [
                    f[0].min(x),
                    f[1].min(y),
                    f[2].max(x + 1.0),
                    f[3].max(y + 1.0),
                ];
            }
        }
    }
    found
}

#[test]
fn lay_06_a_chord_sits_on_a_row_above_its_line_over_the_letter_after_it() {
    let drawing = clean(&[chorded(BOX, "oooo[G]Hooo")]);
    let yellow = drawing.bounds_of(is_yellow).expect("the chord is drawn");
    let white = drawing.bounds_of(is_white).expect("the text is drawn");
    assert!(
        yellow[3] <= white[1],
        "no pixel of the chord on a letter: chord to {}, text from {}",
        yellow[3],
        white[1]
    );
    // The H's place: the same line with the H marked in green, without chords.
    let mut marked = plain(BOX, "ooooHooo");
    marked["mark"] = json!({"start": 4, "end": 5, "style": {"weight": 400, "size": SIZE, "color": [0, 255, 0, 255]}});
    let h = clean(&[marked]).bounds_of(is_green).expect("the H");
    near(
        yellow[0],
        h[0],
        OVER,
        "the left of the chord at the left of the H",
    );
    near(
        yellow[3] - yellow[1],
        CAP * CHORD,
        3.0,
        "the chord at 60 % of the text",
    );
}

#[test]
fn lay_06_a_box_that_asks_draws_a_text_without_chords_as_any_box() {
    let text = "Light on the hill\nMorning comes";
    let asked = clean(&[chorded(BOX, text)]);
    let not = clean(&[plain(BOX, text)]);
    assert_eq!(asked.pixels, not.pixels);
}

#[test]
fn lay_06_a_line_without_chords_gets_no_row() {
    let gaps = |d: &Drawing| {
        let rows = d.rows();
        rows.windows(2).map(|w| w[1].0 - w[0].1).collect::<Vec<_>>()
    };
    let without = gaps(&clean(&[plain(BOX, "HIHI\nHIHI")]));
    let with = gaps(&clean(&[chorded(BOX, "[G]HIHI\nHIHI")]));
    assert_eq!(with.len(), 2, "the chord, the first line, the second");
    near(
        with[1],
        without[0],
        1.0,
        "the second line follows the first as without chords",
    );
}

#[test]
fn lay_06_two_chords_never_touch_the_text_pushed_apart_so_each_stays_over_its_letter() {
    let wide = "Gmaj7/B";
    let first = clean(&[chorded(BOX, &format!("[{wide}]I"))])
        .bounds_of(is_yellow)
        .unwrap();
    let width = first[2] - first[0];
    let drawing = clean(&[chorded(BOX, &format!("[{wide}]I[Dsus4/A]I"))]);
    let stems = runs(&drawing, is_white, 0);
    assert_eq!(stems.len(), 2, "two letters I: {stems:?}");
    let yellow = drawing.bounds_of(is_yellow).unwrap();
    near(
        yellow[0],
        stems[0].0,
        OVER,
        "the first chord over the first I",
    );
    // The second chord: the first yellow after the first chord's width.
    let after = runs(&drawing, is_yellow, 0)
        .into_iter()
        .find(|r| r.0 >= yellow[0] + width)
        .expect("a second chord after the first");
    assert!(
        after.0 > yellow[0] + width,
        "the chords touch: the first ends at {}, the second begins at {}",
        yellow[0] + width,
        after.0
    );
    near(
        after.0,
        stems[1].0,
        OVER,
        "the second chord over the second I",
    );
}

#[test]
fn lay_06_a_chord_with_no_letter_after_it_sits_where_it_is_written() {
    let drawing = clean(&[chorded(BOX, "Sing[G]")]);
    let white = drawing.bounds_of(is_white).unwrap();
    let yellow = drawing.bounds_of(is_yellow).unwrap();
    assert!(
        yellow[0] >= white[2] - 1.0 && yellow[0] <= white[2] + 0.2 * SIZE,
        "after the last letter: text to {}, chord from {}",
        white[2],
        yellow[0]
    );
    // Before a space: between the words.
    let drawing = clean(&[chorded(BOX, "Sing [G] now")]);
    let words = runs(&drawing, is_white, (0.15 * SIZE) as u32);
    assert_eq!(words.len(), 2, "two words: {words:?}");
    let yellow = drawing.bounds_of(is_yellow).unwrap();
    assert!(
        yellow[0] > words[0].1 && yellow[0] < words[1].0,
        "the chord between the words: {words:?}, chord from {}",
        yellow[0]
    );
}

#[test]
fn lay_06_a_line_of_chords_only_is_a_row_of_chords_with_a_space_between_and_no_empty_line() {
    let alone = clean(&[chorded(BOX, "[G] [D]\nHIHI")]);
    let rows = alone.rows();
    assert_eq!(rows.len(), 2, "the chords and the line: {rows:?}");
    let over = clean(&[chorded(BOX, "[G]HIHI")]).rows();
    near(
        rows[1].0 - rows[0].1,
        over[1].0 - over[0].1,
        0.1 * SIZE,
        "the line under a row of chords as under a chord",
    );
    let chords = runs(&alone, is_yellow, 0);
    assert_eq!(chords.len(), 2, "G and D: {chords:?}");
    assert!(
        chords[1].0 - chords[0].1 >= 0.15 * CHORD,
        "a space between them: {chords:?}"
    );
}

#[test]
fn lay_06_a_line_that_wraps_takes_its_chord_along_with_its_letter() {
    // Room for one word per line.
    let hold = clean(&[plain(BOX, "Hold")]).bounds_of(is_white).unwrap();
    let area = [BOX[0], BOX[1], hold[2] - BOX[0] + 0.3 * SIZE, BOX[3]];
    let drawing = clean(&[chorded(area, "Hold [G]It")]);
    let rows = drawing.rows();
    assert_eq!(rows.len(), 3, "Hold, the chord, It: {rows:?}");
    let yellow = drawing.bounds_of(is_yellow).unwrap();
    near(yellow[1], rows[1].0, 1.0, "the chord is the second row");
    let it = bounds_in(&drawing, is_white, rows[2]).expect("It on the last row");
    near(yellow[0], it[0], OVER, "the chord at the left of It");
}

#[test]
fn lay_06_the_chord_rows_count_in_the_fit_and_the_chords_shrink_with_the_text() {
    let text = "[G]HIHI\n[D]HIHI";
    // Rows: chord, line, chord, line; a chord's height against a line's capitals.
    let ratio = |d: &Drawing| {
        let rows = d.rows();
        assert_eq!(rows.len(), 4, "{rows:?}");
        (rows[0].1 - rows[0].0) / (rows[1].1 - rows[1].0)
    };
    let large = clean(&[chorded(BOX, text)]);
    near(ratio(&large), 0.6, 0.05, "the chords at 60 % of the text");
    // Too low for the text at its size with its chord rows.
    let low = [BOX[0], BOX[1], BOX[2], 2.6 * SIZE];
    let small = clean(&[chorded(low, text)]);
    inside(&small, low, "the text and its chords in the box");
    near(
        ratio(&small),
        0.6,
        0.05,
        "the chords shrink by the same part",
    );
    let height = |d: &Drawing| d.rows()[1].1 - d.rows()[1].0;
    assert!(
        height(&small) < height(&large) - 1.0,
        "the text got smaller"
    );
}

#[test]
fn lay_06_with_two_languages_the_chords_stand_over_the_first_only() {
    for line_by_line in [true, false] {
        let make = |text: &str, chords: bool| {
            let mut b = if chords {
                chorded(BOX, text)
            } else {
                plain(BOX, text)
            };
            b["second"] = json!({"text": "HOHO", "line_by_line": line_by_line,
                "style": {"weight": 400, "size": SIZE, "color": [0, 255, 0, 255]}});
            b
        };
        let with = clean(&[make("[G]HIHI", true)]);
        let without = clean(&[make("HIHI", false)]);
        let gap =
            |d: &Drawing| d.bounds_of(is_green).unwrap()[1] - d.bounds_of(is_white).unwrap()[3];
        near(
            gap(&with),
            gap(&without),
            1.0,
            &format!("no chord row over the translation (line by line {line_by_line})"),
        );
        let yellow = with.bounds_of(is_yellow).unwrap();
        assert!(yellow[3] <= with.bounds_of(is_white).unwrap()[1]);
    }
}

#[test]
fn lay_06_the_begun_stage_draws_a_song_with_chords_inside_its_boxes() {
    let verse = "The [G]morning comes [D/F#]over the [Em]water\nand [C]every window is [G]gold\n[Am7] [D]\nthe [G]harbour is waking in [C]silence";
    let mut library = Library::default();
    library.begin();
    library.songs.insert(
        "m".to_string(),
        from_value(json!({"id": "m", "title": "Morning", "parts": [
            {"label": "V1", "text": verse}, {"label": "C", "text": verse}], "arrangements": {}}))
        .unwrap(),
    );
    let service: Service = from_value(json!({"id": "s", "name": "S", "look": "service",
        "items": [{"id": "m", "kind": "song", "song": "m"}]}))
    .unwrap();
    let mut show = Show::new(library, service).unwrap();
    show.apply(0, Command::Go).unwrap();
    let mut painter = Painter::new();
    let stage = painter.draw(&show.scene("Stage").unwrap(), 1920, 1080);
    assert_eq!(stage.problems, []);
    // The slide box, from 140 to 620: the arrangement's mark is yellow too, lower down.
    assert!(
        bounds_in(&stage, is_yellow, (140.0, 620.0)).is_some(),
        "yellow chords in the stage's slide box"
    );
    inside(&stage, [96.0, 54.0, 1728.0, 972.0], "the stage");
    let room = painter.draw(&show.scene("Room").unwrap(), 1920, 1080);
    assert_eq!(room.problems, []);
    assert!(room.bounds_of(is_yellow).is_none(), "no chord in the room");
}

#[test]
fn lay_06_a_chord_in_the_middle_of_a_word_does_not_break_the_word() {
    // Room for "aa Ho" but not for "aa Hold": the line breaks at the space, not at the chord.
    let short = clean(&[plain(BOX, "aa Ho")]).bounds_of(is_white).unwrap();
    let area = [BOX[0], BOX[1], short[2] - BOX[0] + 0.1 * SIZE, BOX[3]];
    let drawing = clean(&[chorded(area, "aa Ho[G]ld")]);
    let words = drawing.rows();
    let whole = clean(&[chorded(area, "aa\nHo[G]ld")]);
    assert_eq!(
        drawing.pixels, whole.pixels,
        "Hold stays one word: {words:?}"
    );
}

#[test]
fn lay_06_a_chord_at_the_start_of_a_word_stays_with_its_word() {
    // Room for "Light" only: the chord goes to the next line with Morning.
    let short = clean(&[plain(BOX, "Light")]).bounds_of(is_white).unwrap();
    let area = [BOX[0], BOX[1], short[2] - BOX[0] + 0.1 * SIZE, BOX[3]];
    let drawing = clean(&[chorded(area, "Light [G]Morning")]);
    let whole = clean(&[chorded(area, "Light\n[G]Morning")]);
    assert_eq!(drawing.pixels, whole.pixels);
}

#[test]
fn lay_06_a_line_of_chords_only_takes_no_translation_line_by_line() {
    // FIX-23: the row of chords, then each line with its own translation under it.
    let mut b = chorded(BOX, "[G] [D]\nHIHI\nHIHI");
    b["second"] = json!({"text": "HOHO\nHOHO", "line_by_line": true,
        "style": {"weight": 400, "size": SIZE, "color": [0, 255, 0, 255]}});
    let drawing = clean(&[b]);
    let rows = drawing.rows();
    assert_eq!(rows.len(), 5, "chords, then two pairs: {rows:?}");
    let colour = |(y0, y1): (f64, f64)| {
        if bounds_in(&drawing, is_yellow, (y0, y1)).is_some() {
            "chords"
        } else if bounds_in(&drawing, is_green, (y0, y1)).is_some() {
            "second"
        } else {
            "first"
        }
    };
    let order: Vec<&str> = rows.into_iter().map(colour).collect();
    assert_eq!(order, ["chords", "first", "second", "first", "second"]);
}
