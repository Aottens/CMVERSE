//! OUT-01 and OUT-05 on the GPU, measured in pictures that are drawn to memory. No display is needed, a GPU is.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_draw::Drawing;
use cmverse_output::gpu::{Area, Gpu, Route};

fn drawing(width: u16, height: u16, at: impl Fn(usize, usize) -> [u8; 4]) -> Drawing {
    let mut pixels = Vec::new();
    for y in 0..usize::from(height) {
        for x in 0..usize::from(width) {
            pixels.extend(at(x, y));
        }
    }
    Drawing {
        width,
        height,
        pixels,
        problems: vec![],
    }
}

/// Red, green, blue of a pixel in a picture of `width`.
fn at(pixels: &[u8], width: usize, x: usize, y: usize) -> [u8; 3] {
    let i = (y * width + x) * 4;
    [pixels[i], pixels[i + 1], pixels[i + 2]]
}

fn lab(c: [u8; 3]) -> [f64; 3] {
    let l = c.map(|v| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let f = |r: f64, g: f64, b: f64, white: f64| {
        let t = (r * l[0] + g * l[1] + b * l[2]) / white;
        if t > 0.008856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let (x, y, z) = (
        f(0.4124, 0.3576, 0.1805, 0.9505),
        f(0.2126, 0.7152, 0.0722, 1.0),
        f(0.0193, 0.1192, 0.9505, 1.089),
    );
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

fn delta_e(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (a, b) = (lab(a), lab(b));
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

#[test]
fn out_05_a_screen_of_the_displays_own_size_arrives_pixel_for_pixel() {
    let gpu = Gpu::new().unwrap();
    // Single pixels, the hardest thing to keep sharp.
    let sent = drawing(640, 360, |x, y| {
        let v = if (x + y) % 2 == 0 { 255 } else { 0 };
        [v, (x % 256) as u8, (y % 256) as u8, 255]
    });
    let picture = gpu.picture(&sent).unwrap();
    let route = Route::whole((640, 360), (640, 360));
    let got = gpu.to_memory((640, 360), &route, &[&picture]).unwrap();
    assert_eq!(got, sent.pixels);
}

#[test]
fn out_05_colours_stay_what_they_are_in_srgb() {
    let gpu = Gpu::new().unwrap();
    let colours: Vec<[u8; 3]> = (0..125u8)
        .map(|i| [i / 25 * 63, i / 5 % 5 * 63, i % 5 * 63])
        .collect();
    // Blocks of 16 pixels, shown twice as large.
    let sent = drawing(2000, 16, |x, _| {
        let [r, g, b] = colours[x / 16];
        [r, g, b, 255]
    });
    let picture = gpu.picture(&sent).unwrap();
    let route = Route::whole((2000, 16), (4000, 32));
    let got = gpu.to_memory((4000, 32), &route, &[&picture]).unwrap();
    for (i, want) in colours.iter().enumerate() {
        let seen = at(&got, 4000, i * 32 + 16, 16);
        let off = delta_e(*want, seen);
        assert!(off <= 2.0, "{want:?} became {seen:?}, ΔE {off:.1}");
    }
}

#[test]
fn out_01_a_screen_of_another_shape_is_whole_in_the_middle_with_black_beside_it() {
    let route = Route::whole((1920, 1080), (2560, 1600));
    assert_eq!(
        route.place,
        Area {
            x: 0.0,
            y: 80.0,
            w: 2560.0,
            h: 1440.0
        }
    );
    let gpu = Gpu::new().unwrap();
    let white = gpu.picture(&drawing(160, 90, |_, _| [255; 4])).unwrap();
    let route = Route::whole((160, 90), (400, 400));
    let got = gpu.to_memory((400, 400), &route, &[&white]).unwrap();
    for (y, want) in [(0, 0), (86, 0), (88, 255), (311, 255), (313, 0), (399, 0)] {
        assert_eq!(at(&got, 400, 200, y), [want; 3], "row {y}");
    }
    // Nothing to show is black, not see-through: the desktop is under it.
    let empty = gpu.to_memory((8, 8), &route, &[]).unwrap();
    assert!(empty.chunks(4).all(|p| p == [0, 0, 0, 255]));
}

#[test]
fn out_01_a_route_takes_a_part_of_the_screen_to_a_place_on_the_output() {
    let gpu = Gpu::new().unwrap();
    // Left half red, right half green.
    let halves = drawing(200, 100, |x, _| {
        if x < 100 {
            [255, 0, 0, 255]
        } else {
            [0, 255, 0, 255]
        }
    });
    let picture = gpu.picture(&halves).unwrap();
    let route = Route {
        screen: (200, 100),
        part: Area {
            x: 100.0,
            y: 0.0,
            w: 100.0,
            h: 100.0,
        },
        place: Area {
            x: 50.0,
            y: 20.0,
            w: 100.0,
            h: 100.0,
        },
    };
    let got = gpu.to_memory((300, 200), &route, &[&picture]).unwrap();
    let wanted = |x: usize, y: usize| {
        if (50..150).contains(&x) && (20..120).contains(&y) {
            [0, 255, 0]
        } else {
            [0; 3]
        }
    };
    for (x, y) in [
        (50, 20),
        (149, 119),
        (100, 70),
        (49, 70),
        (150, 70),
        (100, 19),
        (100, 120),
    ] {
        assert_eq!(at(&got, 300, x, y), wanted(x, y), "at {x}, {y}");
    }
}

#[test]
fn out_01_a_slide_lies_over_what_is_under_it() {
    let gpu = Gpu::new().unwrap();
    let under = gpu
        .picture(&drawing(64, 64, |_, _| [0, 0, 200, 255]))
        .unwrap();
    // Premultiplied: half a white, and nothing.
    let over = drawing(64, 64, |x, _| if x < 32 { [128; 4] } else { [0; 4] });
    let over = gpu.picture(&over).unwrap();
    let route = Route::whole((64, 64), (64, 64));
    let got = gpu.to_memory((64, 64), &route, &[&under, &over]).unwrap();
    let mixed = at(&got, 64, 10, 10);
    assert!(delta_e(mixed, [128, 128, 228]) < 1.0, "{mixed:?}");
    assert_eq!(at(&got, 64, 50, 10), [0, 0, 200]);
}

#[test]
fn out_01_a_picture_the_gpu_cannot_hold_is_refused_in_words() {
    let gpu = Gpu::new().unwrap();
    let mut wrong = drawing(64, 64, |_, _| [0; 4]);
    wrong.pixels.truncate(100);
    assert!(gpu.picture(&wrong).is_err());
    let none = drawing(0, 0, |_, _| [0; 4]);
    assert!(gpu.picture(&none).is_err());
    let wide = drawing(u16::MAX, 1, |_, _| [0; 4]);
    let said = gpu.picture(&wide).err().map(|e| e.to_string());
    assert!(said.is_some_and(|s| s.contains("too large")));
}

/// FIX-76, measured: two screens on an output of 384 × 108, on a display of 256 × 144. The square on each is a square.
#[test]
fn out_01_two_screens_on_a_display_of_another_proportion_stay_in_shape_with_black_around() {
    let gpu = Gpu::new().unwrap();
    // A white square of 60 × 60 in the middle of a coloured screen.
    let screen = |colour: [u8; 4]| {
        gpu.picture(&drawing(192, 108, |x, y| {
            let square = (66..126).contains(&x) && (24..84).contains(&y);
            if square {
                [255; 4]
            } else {
                colour
            }
        }))
        .unwrap()
    };
    let pictures = [screen([200, 0, 0, 255]), screen([0, 0, 200, 255])];
    let routes: Vec<(Route, Vec<&_>)> = (pictures.iter().zip([0.0, 192.0]))
        .map(|(picture, x)| {
            let route = cmverse_core::Route {
                screen: "room".into(),
                part: None,
                place: Some(cmverse_core::Rect {
                    x,
                    y: 0.0,
                    w: 192.0,
                    h: 108.0,
                }),
            };
            let placed = Route::of(&route, (192, 108), (384, 108), (256, 144));
            (placed, vec![picture])
        })
        .collect();
    let given: Vec<(Route, &[&_])> = routes.iter().map(|(r, p)| (*r, p.as_slice())).collect();
    let target = gpu.target((256, 144)).unwrap();
    gpu.draw_routes(&target, &given);
    let pixels = gpu.read(&target).unwrap();
    let (red, blue, black) = ([200, 0, 0], [0, 0, 200], [0, 0, 0]);
    for x in [2, 125, 130, 253] {
        let colour = if x < 128 { red } else { blue };
        for (y, wanted) in [
            (2, black),
            (33, black),
            (38, colour),
            (105, colour),
            (110, black),
        ] {
            assert_eq!(at(&pixels, 256, x, y), wanted, "at {x}, {y}");
        }
    }
    // 60 of 192 across is 40 pixels of the 256; as many down.
    for (middle, from) in [(64, 0), (192, 128)] {
        let white = |p: [u8; 3]| p[1] > 128;
        let across = (from..from + 128).filter(|&x| white(at(&pixels, 256, x, 72)));
        let down = (0..144).filter(|&y| white(at(&pixels, 256, middle, y)));
        assert_eq!((across.count(), down.count()), (40, 40));
    }
}
