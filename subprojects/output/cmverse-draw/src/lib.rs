//! The output's drawing: a scene in, a picture in memory out (LAY-01..03). Text is laid out in canvas units and drawn
//! with one scale, so that it breaks at the same word at every resolution. Nothing here panics, waits or does I/O.

mod text;

use cmverse_core::{Layer, Scene, TextBox, TextStyle};
use thiserror::Error;
use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::kurbo::{Affine, BezPath, Rect, RoundedRect, Shape};
use vello_cpu::{Pixmap, RenderContext, Resources};

/// Something the operator should hear about once; the picture is drawn anyway. `place` counts from 0.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum Problem {
    #[error("The font “{0}” is not on this computer. CMVERSE uses its own, Inter, in its place.")]
    MissingFont(String),
    #[error("{count} {} in box {} of the layout {} in no font on this computer.",
        if *.count == 1 { "letter" } else { "letters" }, .place + 1, if *.count == 1 { "is" } else { "are" })]
    MissingLetters { place: usize, count: usize },
    #[error("The text in box {} of the layout only fits at size {}, and its smallest size is {smallest}.", .place + 1, size.floor())]
    TooSmall {
        place: usize,
        size: f32,
        smallest: f32,
    },
    #[error("Box {} of the layout lies outside the safe area of the screen.", .place + 1)]
    OutsideSafeArea { place: usize },
    #[error("Box {} of the layout has no room on the screen, so its text is not shown.", .place + 1)]
    NoRoom { place: usize },
}

pub struct Drawing {
    pub width: u16,
    pub height: u16,
    /// Premultiplied RGBA, sRGB, rows from the top.
    pub pixels: Vec<u8>,
    pub problems: Vec<Problem>,
}

pub struct Painter {
    fonts: text::Fonts,
    resources: Resources,
}

impl Default for Painter {
    fn default() -> Self {
        Self::new()
    }
}

/// Numbers come from a file: anything that is not a number becomes the default, the rest is held to a sane range.
fn num(v: f32, default: f32, lo: f32, hi: f32) -> f32 {
    if v.is_finite() {
        v.clamp(lo, hi)
    } else {
        default
    }
}

fn tidy(s: &TextStyle) -> TextStyle {
    let mut s = s.clone();
    s.weight = s.weight.clamp(1, 1000);
    s.size = num(s.size, 80.0, 1.0, 16384.0);
    s.smallest = num(s.smallest, 0.0, 0.0, 16384.0);
    s.line_spacing = num(s.line_spacing, 1.2, 0.0, 10.0);
    s.letter_spacing = num(s.letter_spacing, 0.0, -0.5, 5.0);
    if let Some(o) = &mut s.outline {
        o.width = num(o.width, 0.0, 0.0, 1.0);
    }
    if let Some(o) = &mut s.shadow {
        o.x = num(o.x, 0.0, -5.0, 5.0);
        o.y = num(o.y, 0.0, -5.0, 5.0);
        o.blur = num(o.blur, 0.0, 0.0, 2.0);
    }
    if let Some(p) = &mut s.plate {
        p.margin = num(p.margin, 0.0, 0.0, 5.0);
    }
    s
}

fn color([r, g, b, a]: [u8; 4]) -> AlphaColor<Srgb> {
    AlphaColor::from_rgba8(r, g, b, a)
}

/// The canvas of a layer and its safe area; the canvas is empty when the layer has none.
fn areas(layer: &Layer) -> (Rect, Rect) {
    let (cw, ch) = (
        num(layer.width, 0.0, 0.0, 16384.0),
        num(layer.height, 0.0, 0.0, 16384.0),
    );
    let safe = f64::from(num(layer.safe, 0.05, 0.0, 0.49));
    let (sx, sy) = (safe * f64::from(cw), safe * f64::from(ch));
    (
        Rect::new(0.0, 0.0, cw.into(), ch.into()),
        Rect::new(sx, sy, f64::from(cw) - sx, f64::from(ch) - sy),
    )
}

fn has_room(r: Rect) -> bool {
    r.width() > 0.0 && r.height() > 0.0
}

/// The box, and the room its text has: within the safe area, or when nothing of it is there within the canvas, which
/// the last value says.
fn room_of(b: &TextBox, (canvas, safe): (Rect, Rect)) -> (Rect, Rect, bool) {
    let (x, y) = (num(b.x, 0.0, -1e5, 1e5), num(b.y, 0.0, -1e5, 1e5));
    let (w, h) = (num(b.w, 0.0, 0.0, 1e5), num(b.h, 0.0, 0.0, 1e5));
    let area = Rect::new(x.into(), y.into(), (x + w).into(), (y + h).into());
    let room = area.intersect(safe);
    if !b.text.trim().is_empty() && !has_room(room) {
        let room = area.intersect(canvas);
        return (area, room, has_room(room));
    }
    (area, room, false)
}

/// Rounded rectangles as one path; every rectangle runs the same way, so that a non-zero fill is their union.
fn plates(rects: &[Rect], radius: f64) -> BezPath {
    let mut path = BezPath::new();
    for r in rects {
        let radius = radius.min(r.width() / 2.0).min(r.height() / 2.0).max(0.0);
        path.extend(RoundedRect::from_rect(*r, radius).path_elements(0.05));
    }
    path
}

impl Painter {
    pub fn new() -> Self {
        Painter {
            fonts: text::Fonts::new(),
            resources: Resources::new(),
        }
    }

    /// Whether every text of the layer fits its box when it is drawn at `size` (SNG-06): laid out once, as `draw`
    /// would.
    pub fn fits(&mut self, layer: &Layer, size: f32) -> bool {
        let size = num(size, 80.0, 0.5, 16384.0);
        let on = areas(layer);
        layer.boxes.iter().all(|b| {
            if b.text.trim().is_empty() {
                return true;
            }
            let (_, room, _) = room_of(b, on);
            if !has_room(room) {
                return false;
            }
            let style = tidy(&b.style);
            let (font, sec, chords) = self.faces(b, &style, &mut Vec::new(), &mut Vec::new());
            let (sec, chords) = (sec.as_ref(), chords.as_ref());
            self.fonts.fits(b, &font, &style, sec, chords, room, size)
        })
    }

    /// The fonts and types of a box: its own, the second's and the chords'. A name nobody knows is a problem, once.
    fn faces(
        &mut self,
        b: &TextBox,
        style: &TextStyle,
        problems: &mut Vec<Problem>,
        named: &mut Vec<String>,
    ) -> (String, Option<text::Sec>, Option<text::Sec>) {
        let mut face = |style: &TextStyle, line_by_line| {
            let st = tidy(style);
            let (font, known) = self.fonts.resolve(&st.font);
            let name = st.font.trim();
            if !known && !named.iter().any(|n| n == name) {
                named.push(name.to_string());
                problems.push(Problem::MissingFont(name.to_string()));
            }
            text::Sec {
                font,
                st,
                line_by_line,
            }
        };
        let font = face(style, false).font;
        // A second language wins over a mark: the mark is only drawn in a box without one.
        let sec = b.second.as_ref().map(|s| (&s.style, s.line_by_line));
        let sec = sec.or(b.mark.as_ref().map(|m| (&m.style, false)));
        let sec = sec.map(|(style, line_by_line)| face(style, line_by_line));
        let chords = b.chords.as_ref().map(|style| face(style, false));
        (font, sec, chords)
    }

    pub fn draw(&mut self, scene: &Scene, width: u16, height: u16) -> Drawing {
        let mut drawing = Drawing {
            width,
            height,
            pixels: vec![0; usize::from(width) * usize::from(height) * 4],
            problems: Vec::new(),
        };
        let Some(layer) = &scene.slide else {
            return drawing;
        };
        let (canvas, safe_area) = areas(layer);
        if width == 0 || height == 0 || canvas.width() < 1.0 || canvas.height() < 1.0 {
            return drawing;
        }
        // What is shown: the view, when it is a real part of the canvas; else all of it. Boxes and the safe area
        // stay the whole canvas's.
        let shown = layer
            .view
            .as_ref()
            .map(|v| {
                Rect::new(
                    f64::from(v.x),
                    f64::from(v.y),
                    f64::from(v.x) + f64::from(v.w),
                    f64::from(v.y) + f64::from(v.h),
                )
                .intersect(canvas)
            })
            .filter(|r| r.width() >= 1.0 && r.height() >= 1.0)
            .unwrap_or(canvas);
        let scale = (f64::from(width) / shown.width()).min(f64::from(height) / shown.height());
        let base = Affine::translate((
            (f64::from(width) - shown.width() * scale) / 2.0,
            (f64::from(height) - shown.height() * scale) / 2.0,
        )) * Affine::scale(scale)
            * Affine::translate((-shown.x0, -shown.y0));

        let mut cx = RenderContext::new(width, height);
        // Nothing reaches the bars beside a canvas of another shape than the picture.
        cx.set_transform(base);
        cx.push_clip_rect(&shown);
        let mut named = Vec::new();
        for (place, b) in layer.boxes.iter().enumerate() {
            self.draw_box(
                &mut cx,
                base,
                (canvas, safe_area),
                (place, b),
                &mut drawing.problems,
                &mut named,
            );
        }
        cx.pop_clip();
        cx.flush();
        let mut pixmap = Pixmap::new(width, height);
        cx.render(&mut pixmap, &mut self.resources);
        drawing.pixels = pixmap.data_as_u8_slice().to_vec();
        drawing
    }

    fn draw_box(
        &mut self,
        cx: &mut RenderContext,
        base: Affine,
        (canvas, safe): (Rect, Rect),
        (place, b): (usize, &TextBox),
        problems: &mut Vec<Problem>,
        named: &mut Vec<String>,
    ) {
        let (area, room, outside) = room_of(b, (canvas, safe));
        let opacity = num(b.opacity, 1.0, 0.0, 1.0);
        let radius = f64::from(num(b.radius, 0.0, 0.0, 1e5));
        let style = tidy(&b.style);
        let blank = b.text.trim().is_empty();

        if outside {
            problems.push(Problem::OutsideSafeArea { place });
        }
        let laid = if blank {
            None
        } else if has_room(room) {
            let (font, sec, chords) = self.faces(b, &style, problems, named);
            let laid = self
                .fonts
                .fit(b, &font, &style, sec.as_ref(), chords.as_ref(), room);
            if laid.is_none() {
                problems.push(Problem::NoRoom { place });
            }
            laid
        } else {
            problems.push(Problem::NoRoom { place });
            None
        };

        if opacity < 1.0 {
            cx.push_opacity_layer(opacity);
        }
        cx.set_transform(base);
        if let Some(fill) = b.fill.filter(|_| area.width() > 0.0 && area.height() > 0.0) {
            cx.set_paint(color(fill));
            cx.fill_path(&plates(&[area], radius));
        }
        if let Some(laid) = laid {
            // A size that was set below the smallest is as it was asked for.
            let asked = if style.fill_box { f32::MAX } else { style.size };
            if laid.size < style.smallest.min(asked) - 0.01 {
                problems.push(Problem::TooSmall {
                    place,
                    size: laid.size,
                    smallest: style.smallest,
                });
            }
            if let Some(plate) = &style.plate {
                cx.set_paint(color(plate.color));
                cx.fill_path(&plates(&laid.plates(), radius));
            }
            let lost = self
                .fonts
                .paint(cx, &mut self.resources, base, &style, &laid);
            if laid.missing + lost > 0 {
                problems.push(Problem::MissingLetters {
                    place,
                    count: laid.missing + lost,
                });
            }
        }
        if opacity < 1.0 {
            cx.pop_layer();
        }
    }
}
