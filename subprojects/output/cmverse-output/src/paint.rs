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
