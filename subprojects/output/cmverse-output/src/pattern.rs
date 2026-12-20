//! The test picture of an output (OUT-08), a scene of one layer as large as the output, in pixels, with no safe area.
//! From the bottom up: black; a grid of lines 2 px wide at every multiple of a ninth of the height, across and down, so
//! that the squares stay square on any output; the safe area, a frame 2 px wide whose outer edge lies 5 % in from each
//! edge; 11 grey steps from 15 % to 85 % of the width and 62 % to 72 % of the height, of value `(i * 255 + 5) / 10`;
//! white text in the middle (15 % to 85 % of the width, 30 % to 55 % of the height): the name, and under it the size
//! and, when the display has one, its rate; then, per route, a frame 4 px wide on the inside of its place and its
//! screen's name at the top left of it.

use cmverse_core::{Align, Layer, Scene, TextBox, TextStyle, VerticalAlign};

use crate::gpu::Area;

/// Colours of the picture, opaque.
pub const GRID: [u8; 4] = [110, 110, 110, 255];
pub const SAFE: [u8; 4] = [220, 40, 40, 255];
pub const EDGE: [u8; 4] = [255, 176, 0, 255];

fn boxed(x: f32, y: f32, w: f32, h: f32) -> TextBox {
    TextBox {
        x,
        y,
        w,
        h,
        text: String::new(),
        opacity: 1.0,
        radius: 0.0,
        style: TextStyle::default(),
        fill: None,
        same_size_as: vec![],
        second: None,
        mark: None,
        chords: None,
    }
}

fn shape(x: f32, y: f32, w: f32, h: f32, colour: [u8; 4]) -> TextBox {
    TextBox {
        fill: Some(colour),
        ..boxed(x, y, w, h)
    }
}

/// A frame of `line` pixels on the inside of the rectangle.
fn frame(x: f32, y: f32, w: f32, h: f32, line: f32, colour: [u8; 4]) -> [TextBox; 4] {
    [
        shape(x, y, w, line, colour),
        shape(x, y + h - line, w, line, colour),
        shape(x, y, line, h, colour),
        shape(x + w - line, y, line, h, colour),
    ]
}

pub fn test_scene(
    name: &str,
    size: (u32, u32),
    rate: Option<f64>,
    routes: &[(String, Area)],
) -> Scene {
    let (w, h) = (size.0 as f32, size.1 as f32);
    let mut boxes = vec![shape(0.0, 0.0, w, h, [0, 0, 0, 255])];
    let cell = (h / 9.0).round().max(1.0);
    let mut at = 0.0;
    while at < w {
        boxes.push(shape(at, 0.0, 2.0, h, GRID));
        at += cell;
    }
    at = 0.0;
    while at < h {
        boxes.push(shape(0.0, at, w, 2.0, GRID));
        at += cell;
    }
    let (inx, iny) = ((w * 0.05).round(), (h * 0.05).round());
    boxes.extend(frame(inx, iny, w - 2.0 * inx, h - 2.0 * iny, 2.0, SAFE));
    let step = 0.7 * w / 11.0;
    for i in 0..=10u32 {
        let v = ((i * 255 + 5) / 10) as u8;
        let x = 0.15 * w + i as f32 * step;
        boxes.push(shape(x, 0.62 * h, step, 0.10 * h, [v, v, v, 255]));
    }
    let hz = rate.map_or(String::new(), |r| format!("  {r} Hz"));
    boxes.push(TextBox {
        text: format!("{name}\n{} × {}{hz}", size.0, size.1),
        style: TextStyle {
            size: 0.08 * h,
            ..TextStyle::default()
        },
        ..boxed(0.15 * w, 0.30 * h, 0.70 * w, 0.25 * h)
    });
    for (screen, a) in routes {
        boxes.extend(frame(a.x, a.y, a.w, a.h, 4.0, EDGE));
        boxes.push(TextBox {
            text: screen.clone(),
            style: TextStyle {
                size: (a.h / 12.0).min(a.w / 8.0),
                color: EDGE,
                align: Align::Left,
                vertical: VerticalAlign::Top,
                ..TextStyle::default()
            },
            ..boxed(a.x + 8.0, a.y + 8.0, a.w / 2.0 - 8.0, a.h / 6.0 - 8.0)
        });
    }
    Scene {
        slide: Some(Layer {
            width: w,
            height: h,
            safe: 0.0,
            view: None,
            boxes,
        }),
    }
}
