//! LAY-01: boxes lie where the layout says, at every resolution.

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
use serde_json::{from_value, json};

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

#[test]
fn lay_01_nothing_live_is_a_transparent_picture() {
    let drawing = Painter::new().draw(&Scene::default(), 320, 180);
    assert_eq!((drawing.width, drawing.height), (320, 180));
    assert_eq!(drawing.pixels.len(), 320 * 180 * 4);
    assert!(drawing.pixels.iter().all(|&b| b == 0));
    assert_eq!(drawing.problems, []);
}

#[test]
fn lay_01_a_box_lies_where_the_layout_says_at_every_resolution() {
    let mut painter = Painter::new();
    let scene = scene(&[shape([100.0, 200.0, 400.0, 160.0], RED)]);
    for (w, h, scale) in [(1920, 1080, 1.0), (960, 540, 0.5), (3840, 2160, 2.0)] {
        let drawing = painter.draw(&scene, w, h);
        assert_eq!((drawing.width, drawing.height), (w, h));
        assert_eq!(
            drawing.ink(),
            [100.0, 200.0, 500.0, 360.0].map(|v| v * scale),
            "{w}"
        );
        assert_eq!(
            drawing.at((300.0 * scale) as u32, (280.0 * scale) as u32),
            RED
        );
    }
}

#[test]
fn lay_01_text_is_the_same_at_every_resolution() {
    let style = json!({"size": 90, "outline": {"width": 0.05, "color": [0, 0, 0, 255]},
        "shadow": {"x": 0.1, "y": 0.1, "blur": 0.1, "color": [0, 0, 0, 255]}});
    let words = "The morning comes over the water and every window is gold, and nobody is awake";
    let scene = scene(&[text([200.0, 100.0, 1200.0, 800.0], words, style)]);
    let mut painter = Painter::new();
    let full = painter.draw(&scene, 1920, 1080).solid();
    for (w, h, scale) in [(960, 540, 0.5), (3840, 2160, 2.0)] {
        let other = painter.draw(&scene, w, h).solid();
        for (a, b) in full.iter().zip(other) {
            near(b, a * scale, 2.0 * scale.max(1.0), &format!("{w} wide"));
        }
    }
}

#[test]
fn lay_01_a_picture_of_another_shape_shows_the_whole_canvas_in_its_middle() {
    let scene = scene(&[shape(FULL, RED)]);
    assert_eq!(
        Painter::new().draw(&scene, 1000, 1000).solid(),
        [0.0, 219.0, 1000.0, 781.0]
    );
}

#[test]
fn lay_01_a_box_over_the_edge_stays_out_of_the_bars_beside_the_canvas() {
    let scene = scene(&[shape([-500.0, -500.0, 3000.0, 2000.0], RED)]);
    let ink = Painter::new().draw(&scene, 1000, 1000).ink();
    assert_eq!(ink, [0.0, 218.0, 1000.0, 782.0]);
    let ink = Painter::new().draw(&scene, 1920, 500).ink();
    near(ink[0], (1920.0 - 500.0 * 16.0 / 9.0) / 2.0, 1.0, "left");
}

#[test]
fn lay_01_a_later_box_lies_on_top() {
    let (a, b) = (
        shape([0.0, 0.0, 200.0, 200.0], RED),
        shape([100.0, 0.0, 200.0, 200.0], BLUE),
    );
    assert_eq!(clean(&[a.clone(), b.clone()]).at(150, 100), BLUE);
    assert_eq!(clean(&[b, a]).at(150, 100), RED);
}

#[test]
fn lay_01_opacity_counts_for_the_box_as_a_whole() {
    let mut plain = shape([0.0, 0.0, 200.0, 200.0], RED);
    plain["opacity"] = json!(0.5);
    let half = clean(&[plain]).at(100, 100);
    assert_eq!(half[..3], RED[..3]);
    near(half[3].into(), 128.0, 1.0, "alpha");

    // The plate does not shine through the letters: a white letter stays white.
    let mut plate = text(
        [0.0, 0.0, 800.0, 500.0],
        "H",
        json!({"size": 300, "weight": 900, "plate": {"margin": 0.1, "color": RED}}),
    );
    plate["opacity"] = json!(0.5);
    let drawing = clean(&[plate]);
    let white = drawing
        .bounds_of(|p| p[0] == 255 && p[1] >= 250 && p[2] >= 250)
        .unwrap();
    near(white[3] - white[1], 300.0 * CAP, 3.0, "the letter");
    let most = drawing.pixels.chunks(4).map(|p| p[3]).max().unwrap();
    near(most.into(), 128.0, 1.0, "alpha");
}

#[test]
fn lay_01_corners_are_round() {
    let mut round = shape([100.0, 100.0, 400.0, 200.0], RED);
    round["radius"] = json!(50);
    let drawing = clean(&[round.clone()]);
    assert_eq!(drawing.ink(), [100.0, 100.0, 500.0, 300.0]);
    for (x, y) in [(105, 105), (494, 105), (105, 294), (494, 294)] {
        assert_eq!(drawing.at(x, y)[3], 0, "corner {x},{y}");
    }
    // 50 from the corner the circle touches the side; on the diagonal it passes at 50 − 50 / √2 = 15.
    for (x, y) in [(150, 101), (101, 150), (118, 118), (300, 200)] {
        assert_eq!(drawing.at(x, y), RED, "{x},{y}");
    }
    assert_eq!(drawing.at(112, 112)[3], 0);
    // Rounder than round is a pill.
    round["radius"] = json!(9999);
    assert_eq!(clean(&[round]).ink(), [100.0, 100.0, 500.0, 300.0]);
}

#[test]
fn lay_01_a_box_partly_off_the_canvas_is_drawn_as_far_as_it_goes() {
    let drawing = clean(&[shape([-100.0, -100.0, 200.0, 200.0], RED)]);
    assert_eq!(drawing.ink(), [0.0, 0.0, 100.0, 100.0]);
}

#[test]
fn lay_01_numbers_that_make_no_sense_stop_only_their_own_box() {
    let good = shape([0.0, 0.0, 50.0, 50.0], BLUE);
    let wild = [0.0, -1.0, 1e-30, 1e30, -1e30];
    for v in wild {
        for key in ["x", "y", "w", "h", "opacity", "radius"] {
            let mut one = text([200.0, 200.0, 600.0, 300.0], "Lanterns", json!({}));
            one["fill"] = json!(RED);
            one[key] = json!(v);
            assert_eq!(draw(&[one, good.clone()]).at(25, 25), BLUE, "{key} {v}");
        }
        for key in ["size", "smallest", "line_spacing", "letter_spacing"] {
            let mut style = json!({"fill_box": true, "size": 50});
            style[key] = json!(v);
            let one = text(
                [200.0, 200.0, 600.0, 300.0],
                "Lanterns over\nthe water",
                style,
            );
            let drawing = draw(&[one, good.clone()]);
            assert_eq!(drawing.at(25, 25), BLUE, "{key} {v}");
        }
        for style in [
            json!({"outline": {"width": v, "color": RED}}),
            json!({"shadow": {"x": v, "y": v, "blur": v, "color": RED}}),
            json!({"plate": {"margin": v, "color": RED}}),
        ] {
            let one = text([200.0, 200.0, 600.0, 300.0], "Lanterns", style.clone());
            assert_eq!(draw(&[one, good.clone()]).at(25, 25), BLUE, "{style}");
        }
        let canvas: Scene =
            from_value(json!({"slide": {"width": v, "height": v, "safe": v, "boxes": [good]}}))
                .unwrap();
        Painter::new().draw(&canvas, 64, 64);
    }
    for (w, h) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        assert_eq!(
            Painter::new()
                .draw(&scene(std::slice::from_ref(&good)), w, h)
                .pixels
                .len(),
            usize::from(w) * usize::from(h) * 4
        );
    }
}

#[test]
fn lay_01_a_text_without_any_room_is_named() {
    let off = text([2000.0, 0.0, 300.0, 300.0], "Lanterns", json!({}));
    let flat = text([0.0, 0.0, 300.0, 0.0], "Lanterns", json!({}));
    let drawing = draw(&[shape(FULL, BLUE), off, flat]);
    assert_eq!(
        drawing.problems,
        [Problem::NoRoom { place: 1 }, Problem::NoRoom { place: 2 }]
    );
    assert_eq!(
        drawing.problems[0].to_string(),
        "Box 2 of the layout has no room on the screen, so its text is not shown."
    );
    // An empty text misses nothing.
    assert_eq!(
        draw(&[text([2000.0, 0.0, 300.0, 300.0], " \n ", json!({}))]).problems,
        []
    );
}
