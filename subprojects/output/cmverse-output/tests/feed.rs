//! The thread that feeds a display, tried on a made-up one: OUT-01, OUT-05, ENG-03, MED-06 and what happens on an error.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

use cmverse_core::Scene;
use cmverse_draw::Drawing;
use cmverse_output::feed::{Feed, Glass, Order, Video};
use cmverse_output::gpu::{Gpu, Picture};
use cmverse_output::measure::Row;
use cmverse_output::pace::{due, Clock};
use cmverse_output::paint::{keep_drawing, Job};

const STEP: f64 = 1.0 / 60.0;
/// The refreshes of the made-up display lie this much beside whole steps of its clock.
const PHASE: f64 = 0.004;

/// A display without glass: time passes when somebody waits, and what is shown is kept.
#[derive(Default)]
struct Fake {
    time: f64,
    /// The steps at which asking for the next picture panics.
    broken: Vec<usize>,
    /// The steps at which the display keeps us waiting for the next picture, and for how many refreshes.
    slow: Vec<(usize, f64)>,
    asked: usize,
    waiting: Option<wgpu::Texture>,
    shown: Arc<Mutex<Vec<wgpu::Texture>>>,
    told: Vec<(u64, f64)>,
    /// The refreshes whose picture the system says it never showed.
    lost: Vec<u64>,
    gpu: Option<Arc<Gpu>>,
}

impl Glass for Fake {
    fn now(&self) -> f64 {
        self.time
    }
    fn wait_until(&mut self, time: f64) {
        self.time = self.time.max(time);
    }
    fn next(&mut self) -> Option<wgpu::Texture> {
        self.asked += 1;
        assert!(!self.broken.contains(&self.asked), "a made-up fault");
        let slow = self.slow.iter().find(|s| s.0 == self.asked);
        self.time += slow.map_or(0.0, |s| s.1 * STEP);
        let t = self.gpu.as_ref()?.target((64, 36)).ok()?;
        self.waiting = Some(t.clone());
        Some(t)
    }
    fn show(&mut self, n: u64) {
        self.shown.lock().unwrap().extend(self.waiting.take());
        let at = ((self.time - PHASE) / STEP).ceil() * STEP + PHASE;
        let at = if self.lost.contains(&n) { 0.0 } else { at };
        self.told.push((n, at));
    }
    fn shown(&mut self) -> Option<(u64, f64)> {
        (!self.told.is_empty()).then(|| self.told.remove(0))
    }
}

struct Desk {
    gpu: Arc<Gpu>,
    feed: Feed<Fake>,
    orders: Sender<Order>,
    said: Receiver<String>,
    rows: Receiver<Row>,
    shown: Arc<Mutex<Vec<wgpu::Texture>>>,
}

fn desk(broken: &[usize], video: Option<Video>) -> Desk {
    let glass = Fake {
        broken: broken.to_vec(),
        ..Default::default()
    };
    desk_with(glass, video)
}

fn desk_with(mut glass: Fake, video: Option<Video>) -> Desk {
    let gpu = Arc::new(Gpu::new().unwrap());
    let shown = Arc::default();
    (glass.shown, glass.gpu) = (Arc::clone(&shown), Some(gpu.clone()));
    let (orders, from) = channel();
    let (say, said) = channel();
    let (log, rows) = channel();
    let mut feed = Feed::new(gpu.clone(), glass, (64, 36), 60.0, from, say);
    feed.log = Some(log);
    feed.video = video;
    Desk {
        gpu,
        feed,
        orders,
        said,
        rows,
        shown,
    }
}

fn plain(gpu: &Gpu, colour: [u8; 4]) -> Picture {
    let drawing = Drawing {
        width: 64,
        height: 36,
        pixels: colour.repeat(64 * 36),
        problems: vec![],
    };
    gpu.picture(&drawing).unwrap()
}

impl Desk {
    fn slide(&self, colour: [u8; 4], asked: f64) {
        let picture = plain(&self.gpu, colour);
        let scene = format!("{colour:?}");
        let order = Order::Show {
            picture,
            asked,
            scene,
        };
        self.orders.send(order).unwrap();
    }
    fn steps(&mut self, n: usize) {
        for _ in 0..n {
            assert!(self.feed.step(), "the feed stopped");
        }
    }
    /// The last picture that was shown, as rows of red, green, blue.
    fn last(&self) -> Vec<Vec<[u8; 3]>> {
        let all = self.shown.lock().unwrap();
        let p = self.gpu.read(all.last().unwrap()).unwrap();
        p.chunks(64 * 4)
            .map(|row| row.chunks(4).map(|c| [c[0], c[1], c[2]]).collect())
            .collect()
    }
    /// The middle of every picture that was shown so far, as red, green, blue.
    fn seen(&self) -> Vec<[u8; 3]> {
        let all = self.shown.lock().unwrap();
        let middle = |t| {
            let p = self.gpu.read(t).unwrap();
            let i = (18 * 64 + 32) * 4;
            [p[i], p[i + 1], p[i + 2]]
        };
        all.iter().map(middle).collect()
    }
}

/// A video whose frame `n` is `n` in red; from `fault` on it panics.
fn clip(gpu: Arc<Gpu>, fps: f64, fault: u64) -> Video {
    let mut last = None;
    Video {
        fps,
        next: Box::new(move |due| {
            assert!(due < fault, "a made-up fault");
            (last != Some(due)).then(|| {
                last = Some(due);
                (due, plain(&gpu, [due as u8, 0, 0, 255]))
            })
        }),
    }
}

#[test]
fn out_01_a_display_that_fails_for_a_moment_goes_on_and_is_said_once() {
    let mut d = desk(&[3, 4, 5], None);
    d.slide([0, 200, 0, 255], 0.0);
    d.steps(8);
    // Three pictures were lost, so the display keeps the one it had, and the rest is the same slide.
    assert_eq!(d.seen(), [[0, 200, 0]; 5]);
    let said: Vec<_> = d.said.try_iter().collect();
    assert_eq!(said.len(), 1, "{said:?}");
}

#[test]
fn out_01_a_video_that_fails_keeps_its_last_picture_and_slides_go_on() {
    let video = {
        let d = desk(&[], None);
        clip(d.gpu, 60.0, 3)
    };
    let mut d = desk(&[], None);
    // The video's pictures have to be of the same GPU.
    d.feed.video = Some(clip(d.gpu.clone(), video.fps, 3));
    d.steps(6);
    assert_eq!(
        d.seen(),
        [
            [0, 0, 0],
            [1, 0, 0],
            [2, 0, 0],
            [2, 0, 0],
            [2, 0, 0],
            [2, 0, 0]
        ]
    );
    d.slide([0, 200, 0, 255], 0.0);
    d.steps(1);
    assert_eq!(d.seen().last(), Some(&[0, 200, 0]));
    assert_eq!(d.said.try_iter().count(), 1);
}

#[test]
fn out_01_a_slide_that_cannot_be_drawn_leaves_the_one_before_it_on() {
    let gpu = Arc::new(Gpu::new().unwrap());
    let (jobs, work) = channel();
    let (orders, from) = channel();
    let (say, said) = channel();
    let scene = Scene::default();
    for asked in [1.0, 2.0, 3.0] {
        let scene = scene.clone();
        let size = (64, 36);
        jobs.send(Job { scene, size, asked }).unwrap();
    }
    drop(jobs);
    let mut n = 0;
    let draw = move |_: &Scene, width: u16, height: u16| {
        n += 1;
        assert!(n != 2, "a made-up fault");
        let pixels = vec![0; usize::from(width) * usize::from(height) * 4];
        Drawing {
            width,
            height,
            pixels,
            problems: vec![],
        }
    };
    keep_drawing(&work, draw, &gpu, &orders, &say);
    drop((orders, say));
    let asked: Vec<f64> = from
        .iter()
        .map(|o| match o {
            Order::Show { asked, .. } => asked,
            _ => panic!("only slides were asked for"),
        })
        .collect();
    assert_eq!(asked, [1.0, 3.0]);
    assert_eq!(said.iter().count(), 1);
}

#[test]
fn eng_03_a_slide_is_in_the_first_picture_after_it_came_and_the_last_one_wins() {
    let mut d = desk(&[], None);
    d.steps(2);
    d.slide([200, 0, 0, 255], 0.030);
    d.slide([0, 0, 200, 255], 0.031);
    d.steps(4);
    let blue = [0, 0, 200];
    assert_eq!(d.seen(), [[0; 3], [0; 3], blue, blue, blue, blue]);
    let rows: Vec<Row> = d.rows.try_iter().collect();
    let go: Vec<&Row> = rows.iter().filter(|r| r.asked > 0.0).collect();
    assert_eq!(go.len(), 1, "one refresh brought it: {rows:?}");
    assert_eq!(go[0].asked, 0.031);
    assert!(go[0].handed >= go[0].asked && go[0].shown >= go[0].handed);
}

#[test]
fn eng_04_the_first_picture_with_a_slide_says_which_one_it_is() {
    // The third picture fails, so the slide is in the fourth.
    let mut d = desk(&[3], None);
    d.steps(2);
    d.slide([200, 0, 0, 255], 0.0);
    d.slide([0, 0, 200, 255], 0.0);
    d.steps(4);
    let scenes: Vec<Option<String>> = d.rows.try_iter().map(|r| r.scene).collect();
    assert_eq!(
        scenes,
        [None, None, Some("[0, 0, 200, 255]".into()), None, None]
    );
}

#[test]
fn med_06_every_refresh_shows_the_frame_that_is_due() {
    let mut d = desk(&[], None);
    d.feed.video = Some(clip(d.gpu.clone(), 30.0, 99));
    d.steps(8);
    let red: Vec<u8> = d.seen().iter().map(|c| c[0]).collect();
    assert_eq!(red, [0, 0, 1, 1, 2, 2, 3, 3]);
    d.steps(4);
    let frames: Vec<_> = d.rows.try_iter().map(|r| r.frame).collect();
    assert_eq!(frames[..4], [Some(0), Some(0), Some(1), Some(1)]);
}

#[test]
fn med_06_the_frame_that_is_due_follows_the_refreshes_of_the_display() {
    // As good as equal is equal: 59.94 is no reason to skip a frame every 17 seconds.
    assert_eq!(due(36_000, 60.0, 59.94), 36_000);
    assert_eq!(due(36_000, 59.94, 60.0), 36_000);
    assert_eq!(due(36_000, 30.0, 60.0), 18_000);
    assert_eq!(due(36_000, 29.97, 59.94), 18_000);
    assert_eq!(due(120, 25.0, 60.0), 50);
    assert_eq!(due(120, 60.0, 120.0), 60);
    assert_eq!(due(50, 60.0, 50.0), 60);
}

#[test]
fn out_05_each_display_is_fed_at_its_own_rate() {
    for (named, real) in [
        (50.0, 50.001),
        (59.94, 59.9399),
        (60.0, 60.0002),
        (120.0, 119.998),
    ] {
        let (step, phase) = (1.0 / real, 0.004);
        let mut clock = Clock::new(named, 10.0);
        let (mut now, mut shown, mut before) = (10.0, None, None);
        for n in 0..20_000 {
            let r = clock.next(now, shown);
            let wake = clock.wake(&r);
            assert!(
                wake >= now - 1e-9 && wake < r.target,
                "{named}: woken in time"
            );
            // The next refresh of the real display after we woke is the one that was meant.
            let real_refresh = ((wake - phase) / step).floor() * step + step + phase;
            if n > 2 {
                let off = (r.target - real_refresh).abs();
                assert!(off < 0.0005, "{named}: {off} s beside refresh {n}");
                assert_eq!(Some(r.ticks), before.map(|b: u64| b + 1), "{named} at {n}");
            }
            before = Some(r.ticks);
            now = wake + 0.001;
            shown = Some(real_refresh);
        }
        // A thread that was held up for three refreshes does not try to catch up: it counts them.
        let r = clock.next(now + 3.0 * step, shown);
        assert_eq!(Some(r.ticks), before.map(|b| b + 4), "{named}");
    }
}

#[test]
fn out_01_the_feed_stops_only_when_told() {
    let mut d = desk(&[], None);
    d.steps(2);
    d.orders.send(Order::Stop).unwrap();
    assert!(!d.feed.step());
    // Whoever gives the orders may go; the picture stays (ENG-06).
    let mut d = desk(&[], None);
    d.slide([0, 200, 0, 255], 0.0);
    let (nobody, _) = channel();
    d.orders = nobody;
    d.steps(3);
    assert_eq!(d.seen(), [[0, 200, 0]; 3]);
}

#[test]
fn med_06_a_picture_the_system_never_showed_does_not_disturb_the_pace() {
    let glass = Fake {
        lost: vec![5, 6, 9],
        ..Default::default()
    };
    let mut d = desk_with(glass, None);
    d.steps(20);
    let rows: Vec<Row> = d.rows.try_iter().collect();
    assert_eq!(rows.iter().filter(|r| r.shown == 0.0).count(), 3);
    for r in rows.iter().filter(|r| r.ticks > 2) {
        let steps = (r.target - PHASE) / STEP;
        assert!((steps - steps.round()).abs() < 0.01, "{r:?}");
    }
}

#[test]
fn med_06_a_display_that_changes_its_rate_does_not_make_the_video_jump() {
    let mut d = desk(&[], None);
    d.feed.video = Some(clip(d.gpu.clone(), 60.0, 99));
    d.steps(30);
    d.orders.send(Order::Rate(30.0)).unwrap();
    d.steps(3);
    let red: Vec<u8> = d.seen().iter().map(|c| c[0]).collect();
    assert_eq!(red[..30], (0..30).collect::<Vec<u8>>());
    for pair in red[29..].windows(2) {
        assert!((1..=3).contains(&(pair[1] - pair[0])), "{red:?}");
    }
}

#[test]
fn med_06_a_display_that_holds_a_picture_too_long_costs_the_video_no_frame() {
    // Seen on the owner's Mac: the display keeps one picture a refresh longer, and the next one comes late.
    let glass = Fake {
        slow: vec![(5, 1.2), (9, 2.3), (14, 60.0)],
        ..Default::default()
    };
    let mut d = desk_with(glass, None);
    d.feed.video = Some(clip(d.gpu.clone(), 60.0, 999));
    d.steps(16);
    let red: Vec<u8> = d.seen().iter().map(|c| c[0]).collect();
    assert_eq!(red[..14], (0..14).collect::<Vec<u8>>());
    // A display that was away for a second is something else: the video is where it would be.
    assert!((70..80).contains(&red[14]), "{red:?}");
}

/// Asks the graphics card for something it refuses.
fn upset(gpu: &Gpu) {
    let _ = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 4,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::MAP_WRITE,
        mapped_at_creation: false,
    });
}

#[test]
fn out_05_a_fault_of_the_graphics_card_is_told_to_the_one_that_made_it() {
    let mut d = desk(&[], None);
    d.slide([0, 200, 0, 255], 0.0);
    d.steps(1);
    // Somebody else's fault, on a thread of its own as the painter and every other display have: no picture is lost.
    let gpu = d.gpu.clone();
    let theirs = std::thread::spawn(move || {
        upset(&gpu);
        gpu.fault()
    });
    assert!(theirs.join().unwrap().is_some());
    let gpu = d.gpu.clone();
    std::thread::spawn(move || upset(&gpu)).join().unwrap();
    d.steps(1);
    assert_eq!(d.seen(), [[0, 200, 0]; 2]);
    assert_eq!(d.said.try_iter().count(), 0);
    // Its own costs one picture, and is said once.
    upset(&d.gpu);
    d.steps(2);
    assert_eq!(d.seen(), [[0, 200, 0]; 3]);
    assert_eq!(d.said.try_iter().count(), 1);
}

#[test]
fn out_05_a_slide_the_graphics_card_refuses_is_said_and_never_shown() {
    let gpu = Arc::new(Gpu::new().unwrap());
    let (jobs, work) = channel();
    let (orders, from) = channel();
    let (say, said) = channel();
    for asked in [1.0, 2.0, 3.0] {
        let (scene, size) = (Scene::default(), (64, 36));
        jobs.send(Job { scene, size, asked }).unwrap();
    }
    drop(jobs);
    let (mut n, broken) = (0, gpu.clone());
    let draw = move |_: &Scene, width: u16, height: u16| {
        n += 1;
        if n == 2 {
            upset(&broken);
        }
        Drawing {
            width,
            height,
            pixels: vec![0; usize::from(width) * usize::from(height) * 4],
            problems: vec![],
        }
    };
    keep_drawing(&work, draw, &gpu, &orders, &say);
    drop((orders, say));
    let asked: Vec<f64> = from
        .iter()
        .map(|o| match o {
            Order::Show { asked, .. } => asked,
            _ => panic!("only slides were asked for"),
        })
        .collect();
    assert_eq!(asked, [1.0, 3.0]);
    let said: Vec<String> = said.iter().collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].contains("The one on the screens stays."),
        "{said:?}"
    );
}

#[test]
fn out_05_a_lead_that_was_asked_for_stays_when_the_display_changes_its_rate() {
    let mut d = desk(&[], None);
    d.feed.clock.lead = Some(0.003);
    d.steps(5);
    d.orders.send(Order::Rate(30.0)).unwrap();
    d.steps(5);
    let rows: Vec<Row> = d.rows.try_iter().collect();
    assert_eq!(rows.len(), 10);
    for r in &rows {
        assert!((r.target - r.start - 0.003).abs() < 1e-9, "{r:?}");
    }
    // Nobody asked for one: half a refresh, and never more than 8 ms.
    let mut clock = Clock::new(60.0, 0.0);
    assert_eq!(clock.lead(), 0.008);
    clock.rate = 120.0;
    assert_eq!(clock.lead(), 0.5 / 120.0);
}

/// The columns of a picture that are white from top to bottom; a column that is white only in part is a fault.
fn white_columns(picture: &[Vec<[u8; 3]>]) -> Vec<usize> {
    let white = |x: usize| picture.iter().filter(|row| row[x] == [255; 3]).count();
    let columns: Vec<usize> = (0..64).filter(|&x| white(x) > 0).collect();
    for &x in &columns {
        assert_eq!(white(x), picture.len(), "column {x} is white in part");
    }
    columns
}

#[test]
fn out_08_the_test_picture_takes_the_place_of_the_slide_with_a_line_that_moves() {
    use cmverse_output::feed::SWEEP;
    let mut d = desk(&[], None);
    d.slide([0, 200, 0, 255], 0.0);
    d.steps(1);
    let grey = plain(&d.gpu, [60, 60, 60, 255]);
    d.orders.send(Order::Test(Some((grey, (64, 36))))).unwrap();
    d.steps(1);
    // Grey but for one white line from top to bottom, at least 2 pixels wide.
    let first = d.last();
    let line = white_columns(&first);
    assert!((2..=4).contains(&line.len()), "{line:?}");
    assert!(first
        .iter()
        .flatten()
        .all(|p| *p == [60; 3] || *p == [255; 3]));
    // It crosses the width once every SWEEP seconds, counted in refreshes: a second later it is that part further on.
    d.steps(60);
    let moved = white_columns(&d.last());
    let by = (moved[0] + 64 - line[0]) % 64;
    let wanted = (64.0 / SWEEP).round() as usize;
    assert!(
        by.abs_diff(wanted) <= 1,
        "{by} pixels in a second, not {wanted}"
    );
    // Go goes on underneath and does not show while the test picture is on.
    d.slide([0, 0, 200, 255], 0.0);
    d.steps(1);
    assert!(!d.last().iter().flatten().any(|p| *p == [0, 0, 200]));
    // Taken away, the slide that came underneath is there at the next refresh, without the line.
    d.orders.send(Order::Test(None)).unwrap();
    d.steps(1);
    assert_eq!(d.seen().last(), Some(&[0, 0, 200]));
    assert_eq!(white_columns(&d.last()), Vec::<usize>::new());
}

#[test]
fn out_08_the_test_picture_lies_over_routes_too_and_they_come_back() {
    let mut d = desk(&[], None);
    let route = cmverse_core::Route {
        screen: "room".into(),
        part: None,
        place: None,
    };
    let routes = vec![(route, Some(plain(&d.gpu, [200, 0, 0, 255])))];
    let order = Order::Routes {
        routes,
        declared: (64, 36),
        asked: 0.0,
        scene: "red".into(),
    };
    d.orders.send(order).unwrap();
    d.orders
        .send(Order::Test(Some((
            plain(&d.gpu, [60, 60, 60, 255]),
            (64, 36),
        ))))
        .unwrap();
    d.steps(1);
    assert!(!d.last().iter().flatten().any(|p| *p == [200, 0, 0]));
    d.orders.send(Order::Test(None)).unwrap();
    d.steps(1);
    assert_eq!(d.seen().last(), Some(&[200, 0, 0]));
}
