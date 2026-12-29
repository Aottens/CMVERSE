//! Draws what the engine asks for, away from the feed: the feed never waits for a drawing (ENG-04).

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::mpsc::{Receiver, Sender};

use cmverse_core::Scene;
use cmverse_draw::{Drawing, Painter};

use crate::feed::Order;
use crate::gpu::{Gpu, Picture};

/// A scene to draw at a size, and the moment the operator asked (0 when nobody did).
pub struct Job {
    pub scene: Scene,
    pub size: (u16, u16),
    pub asked: f64,
}

/// A painter that is made new after a drawing panicked, as the old one may be in a state nobody knows. Made on the
/// thread that draws.
pub fn renewing() -> impl FnMut(&Scene, u16, u16) -> Drawing {
    let mut painter = Painter::new();
    move |scene, w, h| match catch_unwind(AssertUnwindSafe(|| painter.draw(scene, w, h))) {
        Ok(drawing) => drawing,
        Err(why) => {
            painter = Painter::new();
            resume_unwind(why)
        }
    }
}

/// The size a layer of `width` x `height` canvas units is drawn at, with `limit` the largest side the card holds: one
/// unit a pixel, and in its own shape smaller when it has more pixels than 8K or a side the card cannot hold (LAY-07).
pub fn size(width: f32, height: f32, limit: u32) -> (u16, u16) {
    const EIGHT_K: f64 = 7680.0 * 4320.0;
    let side = |v: f32| {
        if v.is_nan() {
            1.0
        } else {
            f64::from(v).clamp(1.0, 1e6)
        }
    };
    let (w, h) = (side(width), side(height));
    let largest = f64::from(limit.clamp(1, u32::from(u16::MAX)));
    let scale = (EIGHT_K / (w * h)).sqrt().min(largest / w.max(h)).min(1.0);
    let fit = |v: f64| {
        let v = if scale < 1.0 {
            (v * scale).floor()
        } else {
            v.round()
        };
        v.clamp(1.0, largest) as u16
    };
    (fit(w), fit(h))
}

/// The size a picture for the apps is drawn at: the scene's own shape (its view's when it has one), as large as fits
/// inside `bounds`: 1920 x 1080 for a layout being edited (LAY-10), 480 x 270 for a slide that is not on (UI-08). A scene
/// with no slide is 16:9.
pub fn size_within(scene: &Scene, bounds: (u16, u16)) -> (u16, u16) {
    let (w, h) = scene.slide.as_ref().map_or((1920.0, 1080.0), |l| {
        let (w, h) = l.view.as_ref().map_or((l.width, l.height), |v| (v.w, v.h));
        (f64::from(w), f64::from(h))
    });
    let ok = |v: f64| if v.is_finite() && v > 0.0 { v } else { 1.0 };
    let (w, h) = (ok(w), ok(h));
    let (bw, bh) = (f64::from(bounds.0), f64::from(bounds.1));
    let scale = (bw / w).min(bh / h);
    let fit = |v: f64, most: f64| (v * scale).round().clamp(1.0, most) as u16;
    (fit(w, bw), fit(h, bh))
}

/// The size to draw a scene at, and the line for the operator when that is smaller than its canvas. A scene with no
/// slide is black at 1920 x 1080.
pub fn screen_size(scene: &Scene, limit: u32) -> ((u16, u16), Option<String>) {
    let Some(layer) = &scene.slide else {
        return ((1920, 1080), None);
    };
    // A view is drawn at its own size.
    let (vw, vh) = layer
        .view
        .as_ref()
        .map_or((layer.width, layer.height), |v| (v.w, v.h));
    let drawn = size(vw, vh, limit);
    let (w, h) = (vw.round(), vh.round());
    let said = (f32::from(drawn.0) != w || f32::from(drawn.1) != h).then(|| {
        format!(
            "The picture of {w} × {h} is larger than the output can draw sharp; it is drawn at {} × {} in the same shape.",
            drawn.0, drawn.1
        )
    });
    (drawn, said)
}

/// One scene drawn and made into a picture, and the lines for the operator that came with it. No picture: the one on
/// the screens stays.
pub fn make(
    draw: &mut impl FnMut(&Scene, u16, u16) -> Drawing,
    gpu: &Gpu,
    scene: &Scene,
    size: (u16, u16),
) -> (Option<Picture>, Vec<String>) {
    let made = catch_unwind(AssertUnwindSafe(|| {
        let drawing = draw(scene, size.0, size.1);
        (gpu.picture(&drawing), drawing.problems)
    }));
    let Ok((picture, problems)) = made else {
        let line = "A slide could not be drawn. The one on the screens stays.";
        return (None, vec![line.into()]);
    };
    let mut lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
    match picture {
        Ok(picture) => (Some(picture), lines),
        Err(fault) => {
            lines.push(format!("{fault} The one on the screens stays."));
            (None, lines)
        }
    }
}

/// Draws every job and hands the picture to the feed. What cannot be drawn leaves the one on that is on, with one line
/// for the operator. Returns when `work` is closed.
pub fn keep_drawing(
    work: &Receiver<Job>,
    mut draw: impl FnMut(&Scene, u16, u16) -> Drawing,
    gpu: &Gpu,
    orders: &Sender<Order>,
    say: &Sender<String>,
) {
    for job in work.iter() {
        let (picture, lines) = make(&mut draw, gpu, &job.scene, job.size);
        lines.into_iter().for_each(|l| {
            let _ = say.send(l);
        });
        let shown = picture.map(|picture| Order::Show {
            picture,
            asked: job.asked,
            scene: String::new(),
        });
        if let Some(order) = shown {
            if orders.send(order).is_err() {
                return;
            }
        }
    }
}
