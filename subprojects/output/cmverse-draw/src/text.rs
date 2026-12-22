//! Laying text out in canvas units, finding the size at which it fits, and drawing it.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use cmverse_core::{chords, Align, TextBox, TextStyle, VerticalAlign};
use parley::fontique::{Blob, FontInfoOverride};
use parley::{
    Alignment, AlignmentOptions, FontContext, FontFamily, FontWeight, GlyphRun, InlineBox, Layout,
    LayoutContext, LineBreakContext, LineBreakOverrideFn, LineHeight, OverflowWrap,
    PositionedLayoutItem, RangedBuilder, StyleProperty, VerticalAlign as Raise,
};
use skrifa::instance::{LocationRef, Size};
use skrifa::raw::types::F2Dot14;
use skrifa::{FontRef, GlyphId, MetadataProvider};
use vello_common::filter_effects::{EdgeMode, Filter, FilterPrimitive};
use vello_cpu::kurbo::{Affine, Join, Rect, Stroke, Vec2};
use vello_cpu::{Glyph, RenderContext, Resources};

use crate::color;

/// Under this name our own font is registered, so that an Inter installed on the computer cannot change a line.
const OWN: &str = "CMVERSE Inter";
const INTER: &[u8] = include_bytes!("../fonts/Inter.ttf");
/// Below this size (canvas units) a text is no text any more.
const SMALLEST: f32 = 0.5;
const MEASURED_AT: f32 = 1000.0;
/// Where a chord stands in the text: the sign that an inline box takes the place of.
const BOX: char = '\u{FFFC}';

/// A chord never parts from the letter after it, nor from the one before it inside a word.
static KEEP: &LineBreakOverrideFn = &(keep as fn(LineBreakContext) -> Option<bool>);

fn keep(c: LineBreakContext) -> Option<bool> {
    (c.before == BOX || (c.after == BOX && !c.before.is_whitespace())).then_some(false)
}

/// Ink bounds of a glyph, per font, variation and glyph id, in a font of size `MEASURED_AT`.
type Bounds = HashMap<(u64, u32, Vec<i16>), HashMap<u32, Option<[f32; 4]>>>;

pub struct Fonts {
    bounds: Bounds,
    fonts: FontContext,
    layouts: LayoutContext<u8>,
}

/// A text laid out at one size, in canvas units, with everything it needs drawn around it.
pub struct Laid {
    pub size: f32,
    /// Letters that no font has.
    pub missing: usize,
    layout: Layout<u8>,
    /// The colours of the first language, the second and the chords, as the brush of a run says.
    colors: [[u8; 4]; 3],
    /// The chord names, laid out at the chords' size, and per chord where its row begins, in the room's rows.
    names: Vec<Layout<u8>>,
    marks: Vec<(usize, f64, f64)>,
    /// Per line: how far its glyphs move from where the layout put them, so that each line is aligned by itself.
    lines: Vec<f64>,
    top: f64,
    /// Everything that is drawn: line boxes, letters, outline, shadow and plate.
    extents: Rect,
    plates: Vec<Rect>,
    /// What moves the extents into the room, as little as needed.
    shift: (f64, f64),
}

/// The second language as the layout needs it: its font and type, and how it sits with the first.
pub struct Sec {
    pub font: String,
    pub st: TextStyle,
    pub line_by_line: bool,
}

/// One text to lay out: both languages, and where the second one's pieces lie in it.
struct Body {
    text: String,
    second: Vec<Range<usize>>,
    /// The chords in the order of the `BOX` signs in the text.
    chords: Vec<String>,
}

/// What `lay` needs besides the size and the room.
struct Job<'a> {
    body: &'a Body,
    font: &'a str,
    st: &'a TextStyle,
    sec: Option<&'a Sec>,
    /// The chords' font and type; `line_by_line` means nothing here.
    chords: Option<&'a Sec>,
}

/// The text with a `BOX` sign where each chord stands, and the chords; a line of chords only has no text but them.
fn boxed(text: &str) -> (String, Vec<String>) {
    let (mut out, mut names) = (Vec::new(), Vec::new());
    for line in text.replace(BOX, "").split('\n') {
        let (mut plain, found) = chords(line);
        if plain.trim().is_empty() {
            plain.clear();
        }
        let (mut line, mut last) = (String::new(), 0);
        for c in found {
            let at = if plain.is_empty() { 0 } else { c.at };
            line.push_str(plain.get(last..at).unwrap_or_default());
            line.push(BOX);
            names.push(c.name);
            last = at;
        }
        line.push_str(plain.get(last..).unwrap_or_default());
        out.push(line);
    }
    (out.join("\n"), names)
}

/// The byte ranges of the lines that hold chords and nothing else, with the newline that ends each.
fn bare(text: &str) -> Vec<Range<usize>> {
    let mut at = 0;
    text.split('\n')
        .filter_map(|line| {
            let r = at..(at + line.len() + 1).min(text.len());
            at += line.len() + 1;
            (!line.is_empty() && line.chars().all(|c| c == BOX)).then_some(r)
        })
        .collect()
}

/// The first language and its translation as one text: under each other, or paired from the top line by line.
fn compose(
    first: &str,
    translation: Option<&str>,
    st: &TextStyle,
    sec: Option<&Sec>,
    chorded: bool,
) -> Body {
    let (first, chords) = if chorded {
        boxed(first)
    } else {
        (first.to_string(), Vec::new())
    };
    let first = prepare(&first, st.capitals);
    let (Some(sec), Some(t)) = (sec, translation.filter(|t| !t.trim().is_empty())) else {
        return Body {
            text: first,
            second: Vec::new(),
            chords,
        };
    };
    let t = prepare(t, sec.st.capitals);
    let mut text = String::new();
    let mut second = Vec::new();
    let mut add = |piece: &str, is_second: bool, text: &mut String| {
        if !text.is_empty() {
            text.push('\n');
        }
        let start = text.len();
        text.push_str(piece);
        if is_second {
            second.push(start..text.len());
        }
    };
    if sec.line_by_line {
        let (mut a, mut b) = (first.split('\n'), t.split('\n'));
        loop {
            let x = a.next();
            // A line of chords only stands alone: it takes no line of the translation.
            if let Some(x) = x.filter(|x| !x.is_empty() && x.chars().all(|c| c == BOX)) {
                add(x, false, &mut text);
                continue;
            }
            let y = b.next();
            if x.is_none() && y.is_none() {
                break;
            }
            if let Some(x) = x {
                add(x, false, &mut text);
            }
            if let Some(y) = y {
                add(y, true, &mut text);
            }
        }
    } else {
        add(&first, false, &mut text);
        add(&t, true, &mut text);
    }
    Body {
        text,
        second,
        chords,
    }
}

/// The text with a mark's byte range in the mark's type; `None` when the range does not fit the text.
fn marked(text: &str, mark: &cmverse_core::Mark, st: &TextStyle, sec: &Sec) -> Option<Body> {
    let (before, piece, after) = (
        text.get(..mark.start)?,
        text.get(mark.start..mark.end)?,
        text.get(mark.end..)?,
    );
    // A piece is prepared by itself, but its spaces stay where the next piece follows: a sentinel guards them.
    let keep = |s: &str, capitals: bool, more: bool| {
        let mut p = prepare(&format!("{s}{}", if more { "x" } else { "" }), capitals);
        if more {
            p.pop();
        }
        p
    };
    let mut text = keep(before, st.capitals, true);
    let start = text.len();
    text.push_str(&keep(piece, sec.st.capitals, !after.is_empty()));
    let range = start..text.len();
    text.push_str(&prepare(after, st.capitals));
    (!range.is_empty()).then_some(Body {
        text,
        second: Vec::from([range]),
        chords: Vec::new(),
    })
}

/// The text of a box as it is laid out: with its mark in the second type, or with its second language.
fn body(b: &TextBox, st: &TextStyle, sec: Option<&Sec>, chorded: bool) -> Body {
    let marked = (b.second.is_none() && sec.is_some())
        .then(|| marked(&b.text, b.mark.as_ref()?, st, sec?))
        .flatten();
    marked.unwrap_or_else(|| {
        let second = b.second.as_ref().map(|s| s.text.as_str());
        compose(&b.text, second, st, sec, chorded)
    })
}

/// One language's type on a piece of the text, or on all of it.
fn put(
    b: &mut RangedBuilder<u8>,
    font: &str,
    st: &TextStyle,
    size: f32,
    brush: u8,
    r: Range<usize>,
) {
    b.push(FontFamily::named(font), r.clone());
    b.push(StyleProperty::FontSize(size), r.clone());
    b.push(FontWeight::new(f32::from(st.weight)), r.clone());
    b.push(LineHeight::FontSizeRelative(st.line_spacing), r.clone());
    b.push(
        StyleProperty::LetterSpacing(st.letter_spacing * size),
        r.clone(),
    );
    b.push(StyleProperty::Brush(brush), r);
}

fn grow(into: &mut Option<Rect>, r: Rect) {
    *into = Some(into.map_or(r, |a| a.union(r)));
}

/// Every sign that ends a line does, a tab is room, other control signs are nothing, capitals are as the language has them,
/// and no line ends in spaces that would count as text.
pub fn prepare(text: &str, capitals: bool) -> String {
    let text: String = text
        .replace("\r\n", "\n")
        .replace(['\r', '\u{b}', '\u{c}'], "\n")
        .replace('\t', "    ")
        .replace(|c: char| c.is_control() && c != '\n', "");
    let text = if capitals { text.to_uppercase() } else { text };
    text.split('\n')
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
}

/// How far a blur reaches from the edge of what it blurs, in canvas units. Beyond 3 sigma the filter cuts it off.
fn reach(blur_sigma: f32) -> f64 {
    if blur_sigma > 0.0 {
        f64::from(blur_sigma) * 3.0 + 1.0
    } else {
        0.0
    }
}

/// The runs of glyphs of a layout.
fn glyph_runs(layout: &Layout<u8>) -> impl Iterator<Item = GlyphRun<'_, u8>> {
    layout
        .lines()
        .flat_map(|l| l.items().collect::<Vec<_>>())
        .filter_map(|i| match i {
            PositionedLayoutItem::GlyphRun(r) => Some(r),
            PositionedLayoutItem::InlineBox(_) => None,
        })
}

/// Grows `ink` with the glyphs of a run drawn at `(dx, top)`, and counts the letters that no font has.
fn measure(
    bounds: &mut Bounds,
    run: &GlyphRun<u8>,
    (dx, top): (f64, f64),
    (missing, ink): (&mut usize, &mut Option<Rect>),
) {
    let r = run.run();
    let font = r.font();
    let coords: Vec<i16> = r.normalized_coords().iter().map(|c| c.to_bits()).collect();
    // Measured once per glyph at a fixed size, for the bisection lays the same text out again and again.
    let known = bounds
        .entry((font.data.id(), font.index, coords.clone()))
        .or_default();
    let scale = r.font_size() / MEASURED_AT;
    for g in run.positioned_glyphs() {
        *missing += usize::from(g.id == 0);
        let bb = known.entry(g.id).or_insert_with(|| {
            let font = FontRef::from_index(font.data.as_ref(), font.index).ok()?;
            let at: Vec<F2Dot14> = coords.iter().map(|c| F2Dot14::from_bits(*c)).collect();
            let (at, id) = (LocationRef::new(&at), GlyphId::new(g.id));
            let size = Size::new(MEASURED_AT);
            let m = font.glyph_metrics(size, at);
            // An emoji is a picture or a pile of layers, and its outline says little about it.
            // ponytail: a cell that holds those of macOS, Windows and Noto; measure each format if one falls out.
            if font.color_glyphs().get(id).is_some()
                || font.bitmap_strikes().glyph_for_size(size, id).is_some()
            {
                let (em, wide) = (MEASURED_AT, m.advance_width(id)?);
                return Some([-0.05 * em, -0.3 * em, wide + 0.05 * em, 1.1 * em]);
            }
            let b = m.bounds(id)?;
            Some([b.x_min, b.y_min, b.x_max, b.y_max])
        });
        let Some([x0, y0, x1, y1]) = bb.map(|b| b.map(|v| f64::from(v * scale))) else {
            continue;
        };
        if x1 > x0 || y1 > y0 {
            let (gx, gy) = (dx + f64::from(g.x), top + f64::from(g.y));
            let r = Rect::new(gx + x0, gy - y1, gx + x1, gy - y0);
            // Skrifa measures in 1/64 pixel: the edge of a letter can be a hair outside what it says.
            grow(ink, r.inflate(0.05, 0.05));
        }
    }
}

impl Fonts {
    pub fn new() -> Self {
        let mut fonts = FontContext::new();
        let own = FontInfoOverride {
            family_name: Some(OWN),
            ..Default::default()
        };
        fonts
            .collection
            .register_fonts(Blob::new(Arc::new(INTER)), Some(own));
        Fonts {
            bounds: HashMap::new(),
            fonts,
            layouts: LayoutContext::new(),
        }
    }

    /// The family to use, and whether it is the one that was asked for: a name nobody knows gets our own.
    pub fn resolve(&mut self, name: &str) -> (String, bool) {
        let name = name.trim();
        if name.is_empty() || name.eq_ignore_ascii_case("inter") {
            (OWN.to_string(), true)
        } else if self.fonts.collection.family_id(name).is_some() {
            (name.to_string(), true)
        } else {
            (OWN.to_string(), false)
        }
    }

    /// The size the style asks for if the text fits, else the largest that does, and with one size for an item the
    /// smallest that any of its slides needs. `None` when it fits at no size worth drawing.
    pub fn fit(
        &mut self,
        b: &TextBox,
        font: &str,
        st: &TextStyle,
        sec: Option<&Sec>,
        chords: Option<&Sec>,
        room: Rect,
    ) -> Option<Laid> {
        let top = if st.fill_box { 16384.0 } else { st.size };
        let tr = |at: Option<usize>| {
            at.and_then(|i| b.second.as_ref()?.same_size_as.get(i))
                .map(String::as_str)
        };
        let own = body(b, st, sec, chords.is_some());
        let job = Job {
            body: &own,
            font,
            st,
            sec,
            chords,
        };
        let mut laid = self.largest(&job, room, top)?;
        let mut size = laid.size;
        for (i, other) in b.same_size_as.iter().enumerate() {
            let other = compose(other, tr(Some(i)), st, sec, chords.is_some());
            if !other.text.trim().is_empty() {
                // One that fits at no size is named when it comes on, and does not take the others with it.
                let job = Job {
                    body: &other,
                    ..job
                };
                if let Some(other) = self.largest(&job, room, top) {
                    size = size.min(other.size);
                }
            }
        }
        if size < laid.size {
            laid = self.lay(&job, size, room);
            if !laid.fits(room) {
                laid = self.largest(&job, room, size)?;
            }
        }
        Some(laid)
    }

    /// Whether the box's text fits the room at this size.
    #[allow(clippy::too_many_arguments)]
    pub fn fits(
        &mut self,
        b: &TextBox,
        font: &str,
        st: &TextStyle,
        sec: Option<&Sec>,
        chords: Option<&Sec>,
        room: Rect,
        size: f32,
    ) -> bool {
        let body = &body(b, st, sec, chords.is_some());
        let job = Job {
            body,
            font,
            st,
            sec,
            chords,
        };
        self.lay(&job, size, room).fits(room)
    }

    /// Bisection between a size that fits and one that does not; the answer is always one that was itself laid out.
    fn largest(&mut self, job: &Job, room: Rect, top: f32) -> Option<Laid> {
        let laid = self.lay(job, top, room);
        if laid.fits(room) {
            return Some(laid);
        }
        let mut best = self.lay(job, SMALLEST, room);
        if !best.fits(room) {
            return None;
        }
        let (mut lo, mut hi) = (SMALLEST, top);
        for _ in 0..48 {
            if hi - lo <= 0.005_f32.max(lo * 1e-4) {
                break;
            }
            let mid = (lo + hi) / 2.0;
            let laid = self.lay(job, mid, room);
            if laid.fits(room) {
                (lo, best) = (mid, laid);
            } else {
                hi = mid;
            }
        }
        Some(best)
    }

    /// The text laid out and broken into lines at one size, with a box in the place of each chord.
    fn build(&mut self, job: &Job, size: f32, wrap: f32, boxes: &[(f32, f32)]) -> Layout<u8> {
        let Job {
            body,
            font,
            st,
            sec,
            ..
        } = *job;
        let text = body.text.as_str();
        let spacing = st.letter_spacing * size;
        let mut b = self
            .layouts
            .ranged_builder(&mut self.fonts, text, 1.0, false);
        b.set_line_break_override(Some(KEEP));
        b.push_default(FontFamily::named(font));
        b.push_default(StyleProperty::OverflowWrap(OverflowWrap::Normal));
        // The second keeps its size in proportion to the first.
        let ratio = sec.map_or(1.0, |s| s.st.size / st.size);
        let (sec, bare) = (sec.filter(|_| !body.second.is_empty()), bare(text));
        if sec.is_none() && bare.is_empty() {
            b.push_default(StyleProperty::FontSize(size));
            b.push_default(FontWeight::new(f32::from(st.weight)));
            b.push_default(LineHeight::FontSizeRelative(st.line_spacing));
            b.push_default(StyleProperty::LetterSpacing(spacing));
        } else {
            // Every line carries the default style as a strut, so with two types it must be no taller than either.
            b.push_default(StyleProperty::FontSize(1.0));
            b.push_default(LineHeight::FontSizeRelative(0.0));
            // Each piece takes the newline that ends it, so that a line has one language's height only.
            let mut at = 0;
            for (s, r) in sec
                .iter()
                .flat_map(|s| body.second.iter().map(move |r| (*s, r)))
            {
                let end = r.end + usize::from(text.as_bytes().get(r.end) == Some(&b'\n'));
                put(&mut b, font, st, size, 0, at..r.start);
                put(&mut b, &s.font, &s.st, size * ratio, 1, r.start..end);
                at = end;
            }
            put(&mut b, font, st, size, 0, at..text.len());
            // A line of chords only is no taller than its chords.
            for r in bare {
                b.push(StyleProperty::FontSize(SMALLEST), r.clone());
                b.push(LineHeight::FontSizeRelative(0.0), r);
            }
        }
        for (n, ((at, _), (width, height))) in text.match_indices(BOX).zip(boxes).enumerate() {
            b.push_inline_box(InlineBox {
                id: n as u64,
                index: at,
                width: *width,
                height: *height,
                baseline: None,
                vertical_align: Raise::BASELINE,
            });
        }
        let mut layout = b.build(text);
        layout.set_alignment(Alignment::Left, AlignmentOptions::default());
        layout.break_all_lines(Some(wrap));
        layout
    }

    /// One chord's name laid out on a row of its own.
    fn name(&mut self, name: &str, font: &str, st: &TextStyle, size: f32) -> Layout<u8> {
        let mut b = self
            .layouts
            .ranged_builder(&mut self.fonts, name, 1.0, false);
        put(&mut b, font, st, size, 2, 0..name.len());
        // Parley makes this a row of 0.75 of the size: the capitals and a hair of room, the rest in the leading under it.
        b.push(LineHeight::FontSizeRelative(0.5), 0..name.len());
        let mut layout = b.build(name);
        layout.break_all_lines(None);
        layout
    }

    fn lay(&mut self, job: &Job, size: f32, room: Rect) -> Laid {
        let Job {
            body,
            font: _,
            st,
            sec,
            chords,
        } = *job;
        let text = body.text.as_str();
        let (outline, margin) = (
            st.outline.as_ref().map_or(0.0, |o| o.width * size),
            st.plate.as_ref().map(|p| p.margin * size),
        );
        let shadow = st
            .shadow
            .as_ref()
            .map(|s| (s.x * size, s.y * size, s.blur * size / 2.0));
        // What the decoration needs beside the letters, so that the lines break where the rest has room for them.
        let beside = f64::from(outline).max(f64::from(margin.unwrap_or(0.0)));
        let (mut left, mut right) = (beside, beside);
        if let Some((dx, _, sigma)) = shadow {
            let around = f64::from(outline) + reach(sigma);
            left = left.max(around - f64::from(dx));
            right = right.max(around + f64::from(dx));
        }
        let wrap = (room.width() - left - right).max(1.0) as f32;
        let spacing = st.letter_spacing * size;

        let spacing2 = sec.map_or(spacing, |s| {
            s.st.letter_spacing * size * s.st.size / st.size
        });
        // A chord is an inline box: as wide as the chord needs beyond the text up to the next one, and as high as
        // its row and the text's own height above the baseline, so that the line grows only where chords are.
        let ratio = chords.map_or(1.0, |c| c.st.size / st.size);
        let names: Vec<Layout<u8>> = chords.map_or(Vec::new(), |c| {
            body.chords
                .iter()
                .map(|n| self.name(n, &c.font, &c.st, size * ratio))
                .collect()
        });
        // ponytail: a quarter of the chord's size stands for the space of the chord type.
        let need: Vec<f32> = names
            .iter()
            .map(|n| n.full_width() + 0.25 * size * ratio)
            .collect();
        let mut boxes = vec![(0.0, 0.0); names.len()];
        let mut layout = self.build(job, size, wrap, &boxes);
        let mut rise: Vec<f32> = Vec::new();
        for _ in 0..4 {
            if names.is_empty() {
                break;
            }
            // Per chord: its line, its left, and how high the text of its line stands above the baseline.
            let mut at = vec![(usize::MAX, 0.0, 0.0); names.len()];
            for (n, line) in layout.lines().enumerate() {
                let m = line.metrics();
                for item in line.items() {
                    if let PositionedLayoutItem::InlineBox(x) = item {
                        if let Some(a) = usize::try_from(x.id).ok().and_then(|i| at.get_mut(i)) {
                            *a = (n, x.x, m.baseline - m.block_min_coord);
                        }
                    }
                }
            }
            // The text's own height is that of the first pass, before the boxes were as high as their rows.
            if rise.is_empty() {
                rise = at.iter().map(|a| a.2).collect();
            }
            // A chord is pushed from the one before it on its line: the text between them is as wide as it is.
            let next: Vec<(f32, f32)> = (0..at.len())
                .map(|i| {
                    let before = i
                        .checked_sub(1)
                        .and_then(|j| Some((at.get(j)?, boxes.get(j)?, need.get(j)?)));
                    let push = match (at.get(i), before) {
                        (Some(a), Some((p, b, n))) if p.0 == a.0 => n - (a.1 - p.1 - b.0),
                        _ => 0.0,
                    };
                    let up = rise.get(i).copied().unwrap_or(0.0);
                    (push.max(0.0), up + names.get(i).map_or(0.0, |n| n.height()))
                })
                .collect();
            if next
                .iter()
                .zip(&boxes)
                .all(|(a, b)| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01)
            {
                break;
            }
            boxes = next;
            layout = self.build(job, size, wrap, &boxes);
        }
        let across = match st.align {
            Align::Left => 0.0,
            Align::Center => 0.5,
            Align::Right => 1.0,
        };
        let down = match st.vertical {
            VerticalAlign::Top => 0.0,
            VerticalAlign::Middle => 0.5,
            VerticalAlign::Bottom => 1.0,
        };
        let top = room.y0 + down * (room.height() - f64::from(layout.height()));
        let (mut extents, mut missing, mut ink, mut rects) = (None, 0, None, Vec::new());
        let mut marks = Vec::new();
        let mut lines = Vec::new();
        for line in layout.lines() {
            let m = line.metrics();
            let range = line.text_range();
            let blank = text.get(range.clone()).is_none_or(|t| t.trim().is_empty());
            // The letter spacing after the last letter is not part of the line; a line has its own language's.
            let spacing = if body.second.iter().any(|r| r.contains(&range.start)) {
                spacing2
            } else {
                spacing
            };
            let width = if blank {
                0.0
            } else {
                f64::from(m.advance - m.hanging_advance - spacing).max(0.0)
            };
            let x0 = room.x0 + across * (room.width() - width);
            let dx = x0 - f64::from(m.offset);
            lines.push(dx);
            let (y0, y1) = (
                top + f64::from(m.block_min_coord),
                top + f64::from(m.block_max_coord),
            );
            grow(&mut extents, Rect::new(x0, y0, x0 + width, y1));
            if let Some(around) = margin.filter(|_| !blank).map(f64::from) {
                let (c0, c1) = (
                    top + f64::from(m.content_block_min_coord),
                    top + f64::from(m.content_block_max_coord),
                );
                rects.push(Rect::new(
                    x0 - around,
                    c0 - around,
                    x0 + width + around,
                    c1 + around,
                ));
            }
            for item in line.items() {
                match item {
                    PositionedLayoutItem::GlyphRun(run) => {
                        measure(&mut self.bounds, &run, (dx, top), (&mut missing, &mut ink))
                    }
                    PositionedLayoutItem::InlineBox(x) => {
                        let at = (dx + f64::from(x.x + x.width), top + f64::from(x.y));
                        marks.push((usize::try_from(x.id).unwrap_or(usize::MAX), at.0, at.1));
                    }
                }
            }
        }
        for (name, x, y) in &marks {
            for run in names.get(*name).into_iter().flat_map(glyph_runs) {
                measure(&mut self.bounds, &run, (*x, *y), (&mut missing, &mut ink));
            }
        }
        if let Some(ink) = ink {
            let outlined = ink.inflate(f64::from(outline), f64::from(outline));
            grow(&mut extents, outlined);
            if let Some((dx, dy, sigma)) = shadow {
                let r = reach(sigma);
                grow(
                    &mut extents,
                    (outlined + Vec2::new(f64::from(dx), f64::from(dy))).inflate(r, r),
                );
            }
        }
        if st.plate.as_ref().is_some_and(|p| !p.per_line) {
            rects = rects
                .into_iter()
                .reduce(|a, b| a.union(b))
                .into_iter()
                .collect();
        }
        for r in &rects {
            grow(&mut extents, *r);
        }
        let extents = extents.unwrap_or(Rect::ZERO);
        let shift = |lo: f64, hi: f64, room_lo: f64, room_hi: f64| {
            if lo < room_lo {
                room_lo - lo
            } else if hi > room_hi {
                room_hi - hi
            } else {
                0.0
            }
        };
        let shift = (
            shift(extents.x0, extents.x1, room.x0, room.x1),
            shift(extents.y0, extents.y1, room.y0, room.y1),
        );
        Laid {
            size,
            missing,
            layout,
            colors: [
                st.color,
                sec.map_or(st.color, |s| s.st.color),
                chords.map_or(st.color, |c| c.st.color),
            ],
            names,
            marks,
            lines,
            top,
            extents,
            plates: rects,
            shift,
        }
    }

    /// Outline and letters, with the shadow of both behind them. Gives the number of letters that could not be drawn.
    pub fn paint(
        &mut self,
        cx: &mut RenderContext,
        resources: &mut Resources,
        base: Affine,
        st: &TextStyle,
        laid: &Laid,
    ) -> usize {
        let size = laid.size;
        if let Some(s) = &st.shadow {
            cx.set_transform(base);
            cx.push_filter_layer(Filter::from_primitive(FilterPrimitive::DropShadow {
                dx: s.x * size,
                dy: s.y * size,
                std_deviation: s.blur * size / 2.0,
                color: color(s.color),
                edge_mode: EdgeMode::None,
            }));
        }
        cx.set_transform(base * Affine::translate(laid.shift));
        if let Some(o) = st.outline.as_ref().filter(|o| o.width > 0.0) {
            // Half of the stroke lies under the letter, which is drawn over it.
            // ponytail: it shows through letters that are not opaque; cut the letters out of it when someone asks.
            cx.set_stroke(Stroke::new(f64::from(2.0 * o.width * size)).with_join(Join::Round));
            cx.set_paint(color(o.color));
            laid.glyphs(cx, resources, true);
        }
        let lost = laid.glyphs(cx, resources, false);
        if st.shadow.is_some() {
            cx.pop_layer();
        }
        lost
    }
}

impl Laid {
    pub fn fits(&self, room: Rect) -> bool {
        self.extents.width() <= room.width() + 1e-3 && self.extents.height() <= room.height() + 1e-3
    }

    /// The plates in the room, one per line or one for the block.
    pub fn plates(&self) -> Vec<Rect> {
        self.plates
            .iter()
            .map(|r| *r + Vec2::new(self.shift.0, self.shift.1))
            .collect()
    }

    fn glyphs(&self, cx: &mut RenderContext, resources: &mut Resources, stroke: bool) -> usize {
        let mut lost = 0;
        let mut put = |run: GlyphRun<u8>, (dx, dy): (f64, f64)| {
            let r = run.run();
            if !stroke {
                let at = usize::from(run.style().brush);
                cx.set_paint(color(
                    self.colors.get(at).copied().unwrap_or(self.colors[0]),
                ));
            }
            let glyphs = run.positioned_glyphs().map(|g| Glyph {
                id: g.id,
                x: g.x + dx as f32,
                y: g.y + dy as f32,
            });
            let coords: Vec<i16> = r.normalized_coords().iter().map(|c| c.to_bits()).collect();
            let b = cx
                .glyph_run(resources, r.font())
                .font_size(r.font_size())
                .hint(false)
                .normalized_coords(&coords);
            let drawn = if stroke {
                b.stroke_glyphs(glyphs)
            } else {
                b.fill_glyphs(glyphs)
            };
            lost += drawn.err().map_or(0, |e| e.skipped_count);
        };
        for (line, dx) in self.layout.lines().zip(&self.lines) {
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(run) = item {
                    put(run, (*dx, self.top));
                }
            }
        }
        for (name, x, y) in &self.marks {
            for run in self.names.get(*name).into_iter().flat_map(glyph_runs) {
                put(run, (*x, *y));
            }
        }
        lost
    }
}
