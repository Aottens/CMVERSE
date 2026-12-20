//! The thread that feeds one display: every refresh it makes the picture that is due and hands it to the glass (OUT-01,
//! OUT-05, ENG-03, MED-06). Nothing in a step waits for a disk or a lock, and the display keeps what it has on any error.

use std::collections::VecDeque;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;

use cmverse_draw::Drawing;

use crate::gpu::{Area, Gpu, Picture, Route};
use crate::measure::Row;
use crate::pace::{due, Clock};

/// The display itself, as far as the feed knows it. The Mac half and the tests have one each.
pub trait Glass {
    /// Seconds on the clock the refreshes are counted on.
    fn now(&self) -> f64;
    fn wait_until(&mut self, time: f64);
    /// The texture of the next refresh, if the display has one for us.
    fn next(&mut self) -> Option<wgpu::Texture>;
    /// What was drawn on the last texture is for refresh `n`.
    fn show(&mut self, n: u64);
    /// A refresh that is shown by now: its number and when. Late news is fine.
    fn shown(&mut self) -> Option<(u64, f64)>;
}

/// A picture per route of the contract; `None` is black.
pub type Routed = Vec<(cmverse_core::Route, Option<Picture>)>;

pub enum Order {
    /// A slide; `asked` is when the operator said Go, or 0; `scene` names it in the first row it is handed over in.
    Show {
        picture: Picture,
        asked: f64,
        scene: String,
    },
    /// A picture made of routes of the contract (OUT-01), one picture per route, in route order; `None` is black. They
    /// are placed on the glass's own size at every draw, from `declared`, the size the output was made for (0: its own).
    Routes {
        routes: Routed,
        declared: (u32, u32),
        asked: f64,
        scene: String,
    },
    /// The test picture (OUT-08), made for this size, in place of whatever is shown, with a line that moves over it; `None`
    /// takes it away. Slides and routes that come meanwhile are kept, and show when it is gone.
    Test(Option<(Picture, (u32, u32))>),
    Rate(f64),
    Stop,
}

/// Seconds the line over the test picture takes to cross the width.
pub const SWEEP: f64 = 4.0;

pub struct Video {
    pub fps: f64,
    /// Given the frame that is due: the frame to put on, or None to keep the one that is on.
    pub next: Box<dyn FnMut(u64) -> Option<(u64, Picture)> + Send>,
}

/// Rows that wait for the time they were shown; more than this are let go as never shown.
const WAITING: usize = 32;

/// After more refreshes without a picture than this, the video goes on where it would have been.
const HELD: u64 = 6;

pub struct Feed<G: Glass> {
    pub clock: Clock,
    pub log: Option<Sender<Row>>,
    pub video: Option<Video>,
    /// Targets drawn with the same pictures before the display's own: the other screens of a measuring run.
    pub also: Vec<wgpu::Texture>,
    gpu: Arc<Gpu>,
    glass: G,
    screen: (u32, u32),
    orders: Receiver<Order>,
    say: Sender<String>,
    held: Option<(u64, Picture)>,
    slide: Option<Picture>,
    /// What the last `Routes` brought; a `Show` takes it away.
    routed: Option<(Routed, (u32, u32))>,
    asked: f64,
    scene: Option<String>,
    test: Option<(Picture, (u32, u32))>,
    /// One white pixel, stretched into the line over the test picture; none when it could not be made.
    line: Option<Picture>,
    last_shown: Option<f64>,
    /// The last refresh; how many the video has had; and from which of those, at which frame, it counts.
    last: u64,
    played: u64,
    base: (u64, u64),
    waiting: VecDeque<Row>,
    troubled: bool,
}

impl<G: Glass> Feed<G> {
    pub fn new(
        gpu: Arc<Gpu>,
        glass: G,
        screen: (u32, u32),
        rate: f64,
        orders: Receiver<Order>,
        say: Sender<String>,
    ) -> Feed<G> {
        let white = Drawing {
            width: 1,
            height: 1,
            pixels: vec![255; 4],
            problems: vec![],
        };
        let line = gpu.picture(&white).ok();
        Feed {
            clock: Clock::new(rate, glass.now()),
            log: None,
            video: None,
            also: Vec::new(),
            gpu,
            glass,
            screen,
            orders,
            say,
            held: None,
            slide: None,
            routed: None,
            asked: 0.0,
            scene: None,
            test: None,
            line,
            last_shown: None,
            last: 0,
            played: 0,
            base: (0, 0),
            waiting: VecDeque::new(),
            troubled: false,
        }
    }

    pub fn run(&mut self) {
        while self.step() {}
    }

    fn tell(&self, line: &str) {
        let _ = self.say.send(line.to_string());
    }

    /// One refresh. False only after `Stop`; orders that cannot come any more change nothing.
    pub fn step(&mut self) -> bool {
        let refresh = self.clock.next(self.glass.now(), self.last_shown);
        self.glass.wait_until(self.clock.wake(&refresh));
        let start = self.glass.now();
        // A display that held a picture a little too long costs the video no frame: it goes on with the next one.
        // ponytail: so each hold leaves the video a refresh later for good; sound (VSA-07) has to take that back.
        let gap = refresh.ticks - self.last;
        self.played += if gap <= HELD { gap.min(1) } else { gap };
        self.last = refresh.ticks;
        while let Ok(order) = self.orders.try_recv() {
            match order {
                Order::Show {
                    picture,
                    asked,
                    scene,
                } => {
                    (self.slide, self.asked, self.routed) = (Some(picture), asked, None);
                    self.scene = Some(scene);
                }
                Order::Routes {
                    routes,
                    declared,
                    asked,
                    scene,
                } => {
                    (self.routed, self.slide, self.asked) = (Some((routes, declared)), None, asked);
                    self.scene = Some(scene);
                }
                Order::Test(test) => self.test = test,
                Order::Rate(rate) => {
                    if let Some(v) = &self.video {
                        let ticks = self.played - self.base.0;
                        self.base = (
                            self.played,
                            self.base.1 + due(ticks, v.fps, self.clock.rate),
                        );
                    }
                    self.clock.rate = rate;
                }
                Order::Stop => return false,
            }
        }
        if let Some(video) = &mut self.video {
            let ticks = self.played - self.base.0;
            let frame = self.base.1 + due(ticks, video.fps, self.clock.rate);
            match catch_unwind(AssertUnwindSafe(|| (video.next)(frame))) {
                Ok(Some(f)) => self.held = Some(f),
                Ok(None) => {}
                Err(_) => {
                    // Its last picture stays on and it is not asked again.
                    self.video = None;
                    self.tell("The video stopped. Its last picture stays on the screen.");
                }
            }
        }
        match catch_unwind(AssertUnwindSafe(|| self.draw(refresh.ticks))) {
            Ok(Ok(true)) => {
                self.troubled = false;
                let row = Row {
                    ticks: refresh.ticks,
                    target: refresh.target,
                    start,
                    handed: self.glass.now(),
                    shown: 0.0,
                    frame: self.held.as_ref().map(|h| h.0),
                    asked: std::mem::take(&mut self.asked),
                    scene: self.scene.take(),
                };
                self.waiting.push_back(row);
                if self.waiting.len() > WAITING {
                    self.waiting
                        .pop_front()
                        .into_iter()
                        .for_each(|r| self.log(r));
                }
            }
            Ok(Ok(false)) => {}
            failed => {
                if !self.troubled {
                    let why =
                        failed.map_or_else(|_| String::new(), |r| r.err().unwrap_or_default());
                    self.tell(&format!("A picture for a display could not be made, so the display keeps what it shows. {why}"));
                }
                self.troubled = true;
                self.glass.wait_until(refresh.target);
            }
        }
        while let Some((n, at)) = self.glass.shown() {
            // 0 is a picture the system never showed: it says nothing about the display's clock.
            if at > 0.0 {
                self.last_shown = Some(at);
            }
            if let Some(i) = self.waiting.iter().position(|r| r.ticks == n) {
                if let Some(mut row) = self.waiting.remove(i) {
                    row.shown = at;
                    self.log(row);
                }
            }
        }
        true
    }

    fn log(&self, row: Row) {
        if let Some(log) = &self.log {
            let _ = log.send(row);
        }
    }

    /// Video under the slide, through the whole-screen route. Ok(false): the display had no picture for us.
    fn draw(&mut self, n: u64) -> Result<bool, String> {
        let Some(texture) = self.glass.next() else {
            return Ok(false);
        };
        if let Some((picture, size)) = &self.test {
            let lines: Vec<&Picture> = self.line.iter().collect();
            let on = [picture];
            for t in self.also.iter().chain([&texture]) {
                let actual = (t.width(), t.height());
                let width = actual.0 as f32;
                let period = self.clock.rate * SWEEP;
                let phase = if period > 0.0 {
                    (n as f64 / period).fract()
                } else {
                    0.0
                };
                let sweep = Route {
                    screen: (1, 1),
                    part: Area {
                        x: 0.0,
                        y: 0.0,
                        w: 1.0,
                        h: 1.0,
                    },
                    place: Area {
                        x: (phase as f32 * width).floor(),
                        y: 0.0,
                        w: (width / 480.0).floor().max(2.0),
                        h: actual.1 as f32,
                    },
                };
                let given: [(Route, &[&Picture]); 2] =
                    [(Route::whole(*size, actual), &on), (sweep, &lines)];
                self.gpu.draw_routes(t, &given);
            }
            if let Some(fault) = self.gpu.fault() {
                return Err(fault);
            }
            self.glass.show(n);
            return Ok(true);
        }
        if let Some((routes, declared)) = &self.routed {
            let actual = |t: &wgpu::Texture| (t.width(), t.height());
            let place = |t: &wgpu::Texture| -> Vec<(Route, Vec<&Picture>)> {
                let of = |r: &cmverse_core::Route, p: &Option<Picture>| {
                    let screen = Picture::screen(p.as_ref(), self.screen);
                    Route::of(r, screen, *declared, actual(t))
                };
                let each = routes.iter();
                each.map(|(r, p)| (of(r, p), p.iter().collect())).collect()
            };
            for t in self.also.iter().chain([&texture]) {
                let placed = place(t);
                let given: Vec<(Route, &[&Picture])> =
                    placed.iter().map(|(r, p)| (*r, p.as_slice())).collect();
                self.gpu.draw_routes(t, &given);
            }
            if let Some(fault) = self.gpu.fault() {
                return Err(fault);
            }
            self.glass.show(n);
            return Ok(true);
        }
        let route = Route::whole(self.screen, (texture.width(), texture.height()));
        let pictures: Vec<&Picture> = [self.held.as_ref().map(|h| &h.1), self.slide.as_ref()]
            .into_iter()
            .flatten()
            .collect();
        for other in &self.also {
            let route = Route::whole(self.screen, (other.width(), other.height()));
            self.gpu.draw(other, &route, &pictures);
        }
        self.gpu.draw(&texture, &route, &pictures);
        if let Some(fault) = self.gpu.fault() {
            return Err(fault);
        }
        self.glass.show(n);
        Ok(true)
    }
}
