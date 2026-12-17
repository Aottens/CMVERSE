//! A scene from JSON, and the rulers the tests lay on the drawn picture.

#![allow(dead_code)]

use cmverse_core::Scene;
use cmverse_draw::{Drawing, Painter};
use serde_json::{from_value, json, Value};

/// The capitals of the app's own font, as a part of the size.
pub const CAP: f64 = 0.7275;

pub const FULL: [f64; 4] = [0.0, 0.0, 1920.0, 1080.0];

/// A box with text, its type filled in with what the layout leaves open. Regular, because the numbers are then the font's own.
pub fn text([x, y, w, h]: [f64; 4], text: &str, style: Value) -> Value {
    let mut all = json!({"weight": 400});
    all.as_object_mut()
        .unwrap()
        .extend(style.as_object().unwrap().clone());
    json!({"x": x, "y": y, "w": w, "h": h, "text": text, "style": all})
}

pub fn shape([x, y, w, h]: [f64; 4], fill: [u8; 4]) -> Value {
    json!({"x": x, "y": y, "w": w, "h": h, "text": "", "fill": fill})
}

/// A full HD scene without a safe area, so that a box is all that counts.
pub fn scene(boxes: &[Value]) -> Scene {
    from_value(json!({"slide": {"width": 1920, "height": 1080, "safe": 0, "boxes": boxes}}))
        .unwrap()
}

pub fn draw(boxes: &[Value]) -> Drawing {
    Painter::new().draw(&scene(boxes), 1920, 1080)
}

/// Draws and expects nothing to be wrong.
pub fn clean(boxes: &[Value]) -> Drawing {
    let drawing = draw(boxes);
    assert_eq!(drawing.problems, []);
    drawing
}

/// Left, top, right and bottom of something in the picture; right and bottom are the first pixel after it.
pub type Bounds = [f64; 4];

pub trait Ruler {
    /// Colour and alpha of a pixel, the colour as if it were solid.
    fn at(&self, x: u32, y: u32) -> [u8; 4];
    fn bounds_of(&self, wanted: impl Fn([u8; 4]) -> bool) -> Option<Bounds>;
    /// Everything that is not wholly transparent, down to the last trace of a shadow.
    fn ink(&self) -> Bounds;
    /// What is at least half there: the edge of a letter lies in the middle of its soft pixels.
    fn solid(&self) -> Bounds;
    /// From which row to which each line of text goes, for lines with a gap between them.
    fn rows(&self) -> Vec<(f64, f64)>;
}

impl Ruler for Drawing {
    fn at(&self, x: u32, y: u32) -> [u8; 4] {
        let at = (y as usize * usize::from(self.width) + x as usize) * 4;
        let p = &self.pixels[at..at + 4];
        let solid = |c: u8| {
            let full = u32::from(c) * 255 / u32::from(p[3]).max(1);
            assert!(
                full <= 256,
                "colour {c} is stronger than its alpha {}",
                p[3]
            );
            full.min(255) as u8
        };
        [solid(p[0]), solid(p[1]), solid(p[2]), p[3]]
    }

    fn bounds_of(&self, wanted: impl Fn([u8; 4]) -> bool) -> Option<Bounds> {
        let mut found: Option<[u32; 4]> = None;
        for y in 0..u32::from(self.height) {
            for x in 0..u32::from(self.width) {
                if wanted(self.at(x, y)) {
                    let f = found.get_or_insert([x, y, x, y]);
                    *f = [f[0].min(x), f[1].min(y), f[2].max(x), f[3].max(y)];
                }
            }
        }
        found.map(|f| {
            [
                f[0].into(),
                f[1].into(),
                f64::from(f[2]) + 1.0,
                f64::from(f[3]) + 1.0,
            ]
        })
    }

    fn ink(&self) -> Bounds {
        self.bounds_of(|p| p[3] > 0).expect("something is drawn")
    }

    fn solid(&self) -> Bounds {
        self.bounds_of(|p| p[3] >= 128).expect("something is drawn")
    }

    fn rows(&self) -> Vec<(f64, f64)> {
        let mut rows: Vec<(f64, f64)> = Vec::new();
        for y in 0..u32::from(self.height) {
            let inked = (0..u32::from(self.width)).any(|x| self.at(x, y)[3] >= 128);
            let y = f64::from(y);
            match rows.last_mut() {
                Some(row) if inked && row.1 == y => row.1 = y + 1.0,
                _ if inked => rows.push((y, y + 1.0)),
                _ => {}
            }
        }
        rows
    }
}

pub fn near(got: f64, want: f64, off: f64, what: &str) {
    assert!(
        (got - want).abs() <= off,
        "{what}: {got}, wanted {want} ± {off}"
    );
}

/// No pixel outside the box, however faint.
pub fn inside(drawing: &Drawing, [x, y, w, h]: [f64; 4], what: &str) {
    let ink = drawing.ink();
    assert!(
        ink[0] >= x.floor()
            && ink[1] >= y.floor()
            && ink[2] <= (x + w).ceil()
            && ink[3] <= (y + h).ceil(),
        "{what}: drawn from {},{} to {},{}, outside {x},{y} to {},{}",
        ink[0],
        ink[1],
        ink[2],
        ink[3],
        x + w,
        y + h
    );
}
