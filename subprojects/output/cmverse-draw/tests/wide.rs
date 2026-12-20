//! LAY-07 in the drawing: a layer seen through a view is drawn as those pixels of the whole, at the view's size.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Rect, Scene};
use cmverse_draw::Painter;
use serde_json::{from_value, json};

/// A room of 5760 x 1080: shapes in each third, a text in the middle and one that lies over the edge of the middle.
fn room() -> Scene {
    from_value(json!({"slide": {"width": 5760, "height": 1080, "boxes": [
        {"x": 0, "y": 0, "w": 1920, "h": 1080, "text": "", "fill": [200, 30, 30, 255]},
        {"x": 1920, "y": 0, "w": 1920, "h": 1080, "text": "", "fill": [30, 120, 30, 255]},
        {"x": 3840, "y": 0, "w": 1920, "h": 1080, "text": "", "fill": [30, 30, 200, 255]},
        {"x": 2100, "y": 100, "w": 1560, "h": 500, "text": "Amazing grace how sweet the sound"},
        {"x": 1500, "y": 700, "w": 900, "h": 300, "text": "Over the edge"}]}}))
    .unwrap()
}

#[test]
fn lay_07_a_layer_seen_through_a_view_is_the_same_pixels_as_that_part_of_the_whole() {
    let mut painter = Painter::new();
    let whole = painter.draw(&room(), 5760, 1080);
    let mut seen = room();
    seen.slide.as_mut().unwrap().view = Some(Rect {
        x: 1920.0,
        y: 0.0,
        w: 1920.0,
        h: 1080.0,
    });
    let part = painter.draw(&seen, 1920, 1080);
    assert!(part.problems.is_empty(), "{:?}", part.problems);
    let mut worst = 0u8;
    for y in 0..1080usize {
        for x in 0..1920usize {
            let a = &part.pixels[(y * 1920 + x) * 4..][..4];
            let b = &whole.pixels[(y * 5760 + x + 1920) * 4..][..4];
            for (a, b) in a.iter().zip(b) {
                worst = worst.max(a.abs_diff(*b));
            }
        }
    }
    assert!(worst <= 2, "the view differs from the whole by {worst}");
    // Text is there, and so is the piece of the box over the edge.
    let lit = |x: usize, y: usize| part.pixels[(y * 1920 + x) * 4] > 150;
    assert!((100..600).any(|y| (180..1740).any(|x| lit(x, y))));
    assert!((700..1000).any(|y| (0..480).any(|x| lit(x, y))));
}
