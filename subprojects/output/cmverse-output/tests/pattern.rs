//! The test picture of an output (OUT-08), drawn in memory and measured: its name, size and rate, the grid, the safe area,
//! the grey steps and the edges of each route with its screen's name. The line that moves is the feed's (`feed.rs`).

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_draw::{Drawing, Painter};
use cmverse_output::gpu::Area;
use cmverse_output::pattern::{test_scene, EDGE, GRID, SAFE};

const W: u32 = 1920;
const H: u32 = 1080;

fn area(x: f32, y: f32, w: f32, h: f32) -> Area {
    Area { x, y, w, h }
}

fn drawn(routes: &[(String, Area)]) -> Drawing {
    let scene = test_scene("Wall", (W, H), Some(50.0), routes);
    let drawing = Painter::new().draw(&scene, W as u16, H as u16);
    assert_eq!(drawing.problems, [], "everything fits");
    drawing
}

fn whole() -> Vec<(String, Area)> {
    vec![("room".to_string(), area(0.0, 0.0, W as f32, H as f32))]
}

fn px(d: &Drawing, x: u32, y: u32) -> [u8; 3] {
    let i = ((y * u32::from(d.width) + x) * 4) as usize;
    [d.pixels[i], d.pixels[i + 1], d.pixels[i + 2]]
}

fn rgb(c: [u8; 4]) -> [u8; 3] {
    [c[0], c[1], c[2]]
}

fn near(a: [u8; 3], b: [u8; 3], by: u8) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= by)
}

/// How many pixels of the rectangle are near `colour`.
fn count(d: &Drawing, (x0, y0, x1, y1): (u32, u32, u32, u32), colour: [u8; 3], by: u8) -> usize {
    (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .filter(|&(x, y)| near(px(d, x, y), colour, by))
        .count()
}

#[test]
fn out_08_the_test_picture_has_a_grid_of_squares_of_a_ninth_of_the_height() {
    let d = drawn(&whole());
    let cell = H / 9;
    // A line of 2 pixels starts at every multiple of the cell, across and down; between them it is black. Measured at the
    // bottom right, where nothing else lies.
    let (x, y) = (14 * cell, 8 * cell);
    assert_eq!(px(&d, x + 1, y + cell / 2), rgb(GRID), "a line down");
    assert_eq!(px(&d, x + cell / 2, y + 1), rgb(GRID), "a line across");
    assert_eq!(
        px(&d, x + cell / 2, y + cell / 2),
        [0, 0, 0],
        "inside a square"
    );
}

#[test]
fn out_08_the_test_picture_shows_the_safe_area_at_5_percent() {
    let d = drawn(&whole());
    // A frame of 2 pixels whose outer edge lies 5 % in from each edge.
    let (x, y) = (W / 20, H / 20);
    assert_eq!(px(&d, x + 1, 500), rgb(SAFE), "left");
    assert_eq!(px(&d, W - x - 2, 500), rgb(SAFE), "right");
    assert_eq!(px(&d, 1000, y + 1), rgb(SAFE), "top");
    assert_eq!(px(&d, 1000, H - y - 2), rgb(SAFE), "bottom");
    assert_ne!(px(&d, x - 2, 500), rgb(SAFE), "outside");
}

#[test]
fn out_08_the_grey_steps_go_from_black_to_white_in_eleven_exact_steps() {
    let d = drawn(&whole());
    // From 15 % to 85 % of the width, the middle of each step at 67 % of the height.
    let (left, wide) = (0.15 * W as f32, 0.70 * W as f32 / 11.0);
    let y = (0.67 * H as f32) as u32;
    for i in 0..=10u32 {
        let x = (left + (i as f32 + 0.5) * wide) as u32;
        let v = ((i * 255 + 5) / 10) as u8;
        assert_eq!(px(&d, x, y), [v, v, v], "step {i}");
    }
}

#[test]
fn out_08_the_name_size_and_rate_are_written_in_the_middle() {
    let d = drawn(&whole());
    let middle = (W * 15 / 100, H * 30 / 100, W * 85 / 100, H * 55 / 100);
    let ink = count(&d, middle, [255, 255, 255], 40);
    assert!(ink > 2000, "{ink} white pixels of text in the middle");
    // Another name or size is another picture.
    let other = Painter::new().draw(
        &test_scene("Side", (W, H), Some(50.0), &whole()),
        W as u16,
        H as u16,
    );
    assert_ne!(other.pixels, d.pixels);
    let other = Painter::new().draw(
        &test_scene("Wall", (W, H), Some(60.0), &whole()),
        W as u16,
        H as u16,
    );
    assert_ne!(other.pixels, d.pixels);
}

#[test]
fn out_08_each_route_has_its_edges_and_its_screens_name() {
    let halves = vec![
        ("room".to_string(), area(0.0, 0.0, 960.0, 1080.0)),
        ("stage".to_string(), area(960.0, 0.0, 960.0, 1080.0)),
    ];
    let d = drawn(&halves);
    // A frame of 4 pixels on the inside of each place.
    for (x, y, side) in [
        (2, 540, "left of room"),
        (957, 540, "right of room"),
        (962, 540, "left of stage"),
        (1917, 540, "right of stage"),
        (480, 2, "top of room"),
        (1440, 1077, "bottom of stage"),
    ] {
        assert_eq!(px(&d, x, y), rgb(EDGE), "{side}");
    }
    // Each screen's name at the top left of its place, in the colour of the edges.
    let name = |x0: u32| count(&d, (x0 + 6, 6, x0 + 480, 180), rgb(EDGE), 40);
    assert!(name(0) > 300, "room: {}", name(0));
    assert!(name(960) > 300, "stage: {}", name(960));
    let names = |screens: [&str; 2]| {
        let routes: Vec<(String, Area)> = halves
            .iter()
            .zip(screens)
            .map(|((_, a), s)| (s.to_string(), *a))
            .collect();
        Painter::new().draw(
            &test_scene("Wall", (W, H), Some(50.0), &routes),
            W as u16,
            H as u16,
        )
    };
    assert_ne!(
        names(["room", "stage"]).pixels,
        names(["lobby", "stage"]).pixels
    );
}

#[test]
fn out_08_a_wide_output_keeps_its_squares() {
    let (w, h) = (3840u32, 1080u32);
    let routes = vec![("room".to_string(), area(0.0, 0.0, w as f32, h as f32))];
    let d = Painter::new().draw(
        &test_scene("Wall", (w, h), None, &routes),
        w as u16,
        h as u16,
    );
    assert_eq!(d.problems, []);
    let cell = h / 9;
    assert_eq!(
        px(&d, 20 * cell + 1, cell / 2),
        rgb(GRID),
        "a line at 20 cells"
    );
    assert_eq!(px(&d, cell / 2, 2 * cell + 1), rgb(GRID));
}
