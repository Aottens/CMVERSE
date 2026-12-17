//! Text: Parley breaks and places the lines, vello_cpu draws them once into a picture (ENG-04 draws ahead).
use parley::{
    Alignment, AlignmentOptions, FontContext, FontFamily, FontWeight, Layout, LayoutContext, LineHeight, OverflowWrap,
    PositionedLayoutItem, StyleProperty,
};
use vello_common::filter_effects::{EdgeMode, Filter, FilterPrimitive};
use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::kurbo::{Affine, Join, Rect, Stroke};
use vello_cpu::{Glyph, Pixmap, RenderContext, Resources};

pub struct Style<'a> {
    pub font: &'a str,
    pub size: f32,
    pub grow: bool,
    /// How far the outline reaches outside the letter, and the shadow's offset and blur, as a part of the font size.
    pub outline: f32,
    pub shadow: f32,
}

pub struct Text {
    fonts: FontContext,
    layouts: LayoutContext<()>,
    resources: Resources,
}

impl Text {
    pub fn new() -> Self {
        Self { fonts: FontContext::new(), layouts: LayoutContext::new(), resources: Resources::new() }
    }

    pub fn layout(&mut self, text: &str, st: &Style, size: f32, width: f32) -> Layout<()> {
        let mut b = self.layouts.ranged_builder(&mut self.fonts, text, 1.0, false);
        b.push_default(FontFamily::named(st.font));
        b.push_default(StyleProperty::FontSize(size));
        b.push_default(StyleProperty::FontWeight(FontWeight::BOLD));
        b.push_default(StyleProperty::OverflowWrap(OverflowWrap::Normal));
        b.push_default(LineHeight::FontSizeRelative(1.2));
        let mut l = b.build(text);
        l.set_alignment(Alignment::Center, AlignmentOptions::default()); // before breaking: that is when it is applied
        l.break_all_lines(Some(width));
        l
    }

    /// The room the outline and the shadow need around the letters at this size.
    fn margin(st: &Style, size: f32) -> f32 {
        (st.outline * size).max(st.shadow * size * 3.0)
    }

    /// The largest size that fits (LAY-03): the style's own size at most, or any size with `grow`.
    pub fn fit(&mut self, text: &str, st: &Style, bx: Rect) -> (Layout<()>, f32, usize) {
        let (w, h) = (bx.width() as f32, bx.height() as f32);
        let mut tries = 0;
        let mut ok = |me: &mut Self, size: f32| {
            tries += 1;
            let m = 2.0 * Self::margin(st, size);
            let l = me.layout(text, st, size, w - m);
            // A word wider than the box makes the layout wider than asked: then it does not fit either.
            (l.width() <= w - m && l.height() <= h - m).then_some(l)
        };
        let (mut lo, mut hi) = (1.0, if st.grow { h } else { st.size });
        if let Some(l) = ok(self, hi) {
            return (l, hi, tries);
        }
        let mut best = None;
        while hi - lo > 0.5 {
            let mid = (lo + hi) / 2.0;
            match ok(self, mid) {
                Some(l) => (lo, best) = (mid, Some(l)),
                None => hi = mid,
            }
        }
        let l = best.unwrap_or_else(|| self.layout(text, st, lo, w));
        (l, lo, tries)
    }

    /// White letters with a black outline and a soft shadow, premultiplied RGBA on a transparent picture.
    pub fn draw(&mut self, layout: &Layout<()>, st: &Style, size: f32, bx: Rect, w: u16, h: u16) -> Pixmap {
        let mut cx = RenderContext::new(w, h);
        let m = Self::margin(st, size) as f64;
        let top = bx.y0 + (bx.height() - layout.height() as f64) / 2.0;
        if st.shadow > 0.0 {
            let d = st.shadow * size;
            cx.push_filter_layer(Filter::from_primitive(FilterPrimitive::DropShadow {
                dx: d,
                dy: d,
                std_deviation: d / 2.0,
                color: AlphaColor::<Srgb>::new([0.0, 0.0, 0.0, 0.8]),
                edge_mode: EdgeMode::None,
            }));
        }
        cx.set_transform(Affine::translate((bx.x0 + m, top)));
        for stroke in [true, false] {
            if stroke && st.outline == 0.0 {
                continue;
            }
            // Half of a stroke falls inside the letter and is painted over.
            cx.set_stroke(Stroke::new(2.0 * (st.outline * size) as f64).with_join(Join::Round));
            let c = if stroke { [0.0, 0.0, 0.0, 1.0] } else { [1.0; 4] };
            cx.set_paint(AlphaColor::<Srgb>::new(c));
            for item in layout.lines().flat_map(|l| l.items().collect::<Vec<_>>()) {
                let PositionedLayoutItem::GlyphRun(run) = item else { continue };
                let glyphs: Vec<_> = run.positioned_glyphs().map(|g| Glyph { id: g.id, x: g.x, y: g.y }).collect();
                let r = run.run();
                let coords: Vec<i16> = r.normalized_coords().iter().map(|c| c.to_bits()).collect();
                let b = cx
                    .glyph_run(&mut self.resources, r.font())
                    .font_size(r.font_size())
                    .hint(false)
                    .normalized_coords(&coords);
                let res = if stroke { b.stroke_glyphs(glyphs.into_iter()) } else { b.fill_glyphs(glyphs.into_iter()) };
                res.expect("glyphs");
            }
        }
        if st.shadow > 0.0 {
            cx.pop_layer();
        }
        cx.flush();
        let mut px = Pixmap::new(w, h);
        cx.render(&mut px, &mut self.resources);
        px
    }
}

/// `bits` cells of 64 × 16 px on a picture 1920 wide, white for 1, and their complement in the row under it, so a
/// misread shows.
pub const CELL: usize = 64;
pub fn stamp(px: &mut [u8], w: usize, y: usize, bits: usize, n: u32) {
    let (cell, rows) = (w / 30, w / 120);
    for (row, flip) in [(y, 0), (y + rows, 1)] {
        for dy in 0..rows {
            for x in 0..bits * cell {
                let v = if (n >> (x / cell) & 1) ^ flip == 1 { 255 } else { 0 };
                px[((row + dy) * w + x) * 4..][..4].copy_from_slice(&[v, v, v, 255]);
            }
        }
    }
}

/// Reads a stamp back from two rows of pixels (4 bytes each), or None when a cell and its complement disagree.
pub fn read_stamp(a: &[u8], b: &[u8], bits: usize) -> Option<u32> {
    let mut n = 0;
    for i in 0..bits {
        let x = (i * CELL + CELL / 2) * 4;
        let (p, q) = (a[x] > 128, b[x] > 128);
        if p == q {
            return None;
        }
        n |= (p as u32) << i;
    }
    Some(n)
}
