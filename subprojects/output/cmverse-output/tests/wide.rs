//! LAY-07: the size a screen is drawn at, one canvas unit a pixel, and smaller in its shape over 8K's pixels or the card.

#![allow(clippy::panic, clippy::unwrap_used)]

use cmverse_output::paint::size;

const CARD: u32 = 16384;
const EIGHT_K: u64 = 7680 * 4320;

fn pixels((w, h): (u16, u16)) -> u64 {
    u64::from(w) * u64::from(h)
}

fn shape((w, h): (u16, u16)) -> f64 {
    f64::from(w) / f64::from(h)
}

#[test]
fn lay_07_a_screen_is_drawn_at_its_layouts_size_one_unit_a_pixel() {
    assert_eq!(size(1920.0, 1080.0, CARD), (1920, 1080));
    assert_eq!(size(5760.0, 1080.0, CARD), (5760, 1080));
    assert_eq!(size(7680.0, 4320.0, CARD), (7680, 4320));
    assert_eq!(size(16384.0, 16.0, CARD), (16384, 16));
}

#[test]
fn lay_07_over_8k_pixels_a_screen_is_drawn_smaller_in_its_shape() {
    for (w, h) in [(16384.0, 2160.0), (16384.0, 16384.0), (8000.0, 8000.0)] {
        let drawn = size(w, h, CARD);
        assert!(pixels(drawn) <= EIGHT_K, "{w} x {h}: {drawn:?}");
        assert!(
            pixels(drawn) > EIGHT_K * 99 / 100,
            "{w} x {h}: {drawn:?} is smaller than it needs"
        );
        assert!(
            (shape(drawn) / f64::from(w / h) - 1.0).abs() < 0.005,
            "{w} x {h}: {drawn:?}"
        );
    }
}

#[test]
fn lay_07_wider_than_the_card_holds_a_screen_is_drawn_smaller_in_its_shape() {
    assert_eq!(size(8192.0, 1080.0, 4096), (4096, 540));
    assert_eq!(size(1080.0, 8192.0, 4096), (540, 4096));
}

#[test]
fn lay_07_a_canvas_with_no_size_is_drawn_at_one_pixel_at_least() {
    for (w, h) in [
        (0.0, 0.0),
        (f32::NAN, 1080.0),
        (-5.0, 1080.0),
        (1920.0, f32::INFINITY),
    ] {
        let (dw, dh) = size(w, h, CARD);
        assert!(
            dw >= 1 && dh >= 1 && u32::from(dw) <= CARD && u32::from(dh) <= CARD,
            "{w} x {h}: {dw} x {dh}"
        );
    }
}
