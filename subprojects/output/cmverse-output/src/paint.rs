//! Draws what the engine asks for, away from the feed: the feed never waits for a drawing (ENG-04).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{Receiver, Sender};

use cmverse_core::Scene;
use cmverse_draw::Drawing;

use crate::feed::Order;
use crate::gpu::Gpu;

/// A scene to draw at a size, and the moment the operator asked (0 when nobody did).
pub struct Job {
    pub scene: Scene,
    pub size: (u16, u16),
    pub asked: f64,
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
    let tell = |line: String| {
        let _ = say.send(line);
    };
    for job in work.iter() {
        let made = catch_unwind(AssertUnwindSafe(|| {
            let drawing = draw(&job.scene, job.size.0, job.size.1);
            (gpu.picture(&drawing), drawing.problems)
        }));
        let Ok((picture, problems)) = made else {
            tell("A slide could not be drawn. The one on the screens stays.".into());
            continue;
        };
        problems.iter().for_each(|p| tell(p.to_string()));
        match picture {
            Ok(picture) => {
                if orders
                    .send(Order::Show {
                        picture,
                        asked: job.asked,
                    })
                    .is_err()
                {
                    return;
                }
            }
            Err(fault) => tell(format!("{fault} The one on the screens stays.")),
        }
    }
}
