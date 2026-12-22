//! Trial SPK-01: one Go to every display of one Mac, through the output's own windows, feeds and present times.
//! `run` shows numbered pictures on every display and writes what each display said it showed; `judge` reads that back.

mod judge;

use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Duration;

use cmverse_core::{Layer, Outline, Scene, TextBox, TextStyle};
use cmverse_draw::Painter;
use cmverse_output::feed::{Feed, Glass, Order};
use cmverse_output::gpu::Gpu;
use cmverse_output::measure::Row;
use cmverse_output::system::{self, Cover, SystemGlass};

use judge::Shown;

const SCREEN: (u32, u32) = (1920, 1080);

/// The glass of a display; one that `follows` is fed together with the first, on the first one's pace, and never
/// waits by itself.
struct Pane {
    glass: SystemGlass,
    follows: bool,
}

impl Glass for Pane {
    fn now(&self) -> f64 {
        self.glass.now()
    }
    fn wait_until(&mut self, time: f64) {
        if !self.follows {
            self.glass.wait_until(time)
        }
    }
    fn next(&mut self) -> Option<wgpu::Texture> {
        self.glass.next()
    }
    fn show(&mut self, n: u64) {
        self.glass.show(n)
    }
    fn shown(&mut self) -> Option<(u64, f64)> {
        self.glass.shown()
    }
}

/// Large white text: the number of the Go, so a camera can read which picture each display had.
fn picture(n: u32, painter: &mut Painter, gpu: &Gpu) -> cmverse_output::gpu::Picture {
    let style =
        TextStyle { size: 400.0, outline: Some(Outline { width: 0.04, color: [0, 0, 0, 255] }), ..Default::default() };
    let boxed = TextBox {
        x: 96.0,
        y: 54.0,
        w: 1728.0,
        h: 972.0,
        text: format!("Go {n}"),
        opacity: 1.0,
        radius: 0.0,
        style,
        fill: None,
        same_size_as: vec![],
        second: None,
        mark: None,
        chords: None,
    };
    let scene =
        Scene { slide: Some(Layer { width: 1920.0, height: 1080.0, safe: 0.05, view: None, boxes: vec![boxed] }) };
    gpu.picture(&painter.draw(&scene, SCREEN.0 as u16, SCREEN.1 as u16)).expect("a picture")
}

fn arg<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    args.iter().find_map(|a| a.strip_prefix(key)?.strip_prefix('='))
}

fn write(file: &str, rows: &[Shown]) {
    let mut text = String::from("display,handed,shown,asked,scene,window\n");
    for r in rows {
        let w = u8::from(r.window);
        text += &format!("{},{:.6},{:.6},{:.6},{},{w}\n", r.display, r.handed, r.shown, r.asked, r.scene);
    }
    std::fs::write(file, text).expect("the rows written");
}

fn read(file: &str) -> Vec<Shown> {
    let text = std::fs::read_to_string(file).expect("the rows read");
    text.lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            Some(Shown {
                display: f.first()?.parse().ok()?,
                handed: f.get(1)?.parse().ok()?,
                shown: f.get(2)?.parse().ok()?,
                asked: f.get(3)?.parse().ok()?,
                scene: f.get(4)?.to_string(),
                window: f.get(5) == Some(&"1"),
            })
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("judge") => {
            let file = args.get(1).expect("judge FILE.csv");
            let names: Vec<String> = args.iter().skip(2).cloned().collect();
            judge::report(&read(file), &names).iter().for_each(|l| println!("{l}"));
        }
        Some("run") => run(&args[1..]),
        _ => eprintln!(
            "Use: spk-01 run [secs=60] [feeds=each|one] [cover=window,all,…] [csv=FILE] | judge FILE.csv [NAME…]"
        ),
    }
}

fn run(args: &[String]) {
    let secs: f64 = arg(args, "secs").map_or(60.0, |s| s.parse().expect("secs"));
    let one = arg(args, "feeds") == Some("one");
    let csv = arg(args, "csv").unwrap_or("spk-01.csv").to_string();
    let displays: Vec<_> = system::displays().expect("displays").into_iter().filter(|d| d.mirrors.is_none()).collect();
    // The Mac's own display gets a small window unless asked otherwise: the owner works on it.
    let covers: Vec<Cover> = match arg(args, "cover") {
        Some(c) => c.split(',').map(|w| if w == "all" { Cover::All } else { Cover::Window }).collect(),
        None => displays.iter().map(|d| if d.main { Cover::Window } else { Cover::All }).collect(),
    };
    let names: Vec<String> = displays.iter().map(|d| d.name.clone()).collect();
    for (d, c) in displays.iter().zip(&covers) {
        println!(
            "{}: {} × {} at {} Hz, {}",
            d.name,
            d.width,
            d.height,
            d.rate,
            if *c == Cover::All { "full screen" } else { "a window" }
        );
    }
    let gpu = Arc::new(Gpu::new().expect("a GPU"));
    let (say, said) = channel::<String>();
    std::thread::spawn(move || said.iter().for_each(|l| println!("{l}")));
    let mut on = Vec::new();
    let mut ends = Vec::new();
    for (i, cover) in covers.iter().enumerate().take(displays.len()) {
        let (orders, from) = channel();
        on.push((i, *cover, orders.clone()));
        ends.push((orders, from));
    }
    let _awake = system::stay_awake();
    let (stage, glasses) = system::Stage::open(&gpu, &displays, on, say.clone()).expect("the windows");
    let orders: Vec<_> = ends.iter().map(|e| e.0.clone()).collect();

    let (logged, logs) = channel::<(usize, Row)>();
    let mut feeds: Vec<Feed<Pane>> = Vec::new();
    for (i, (glass, (_, from))) in glasses.into_iter().zip(ends).enumerate() {
        let glass = Pane { glass, follows: one && i > 0 };
        let rate = displays[i].rate;
        let mut feed = Feed::new(gpu.clone(), glass, SCREEN, rate, from, say.clone());
        let (log, rows) = channel::<Row>();
        feed.log = Some(log);
        let logged = logged.clone();
        std::thread::spawn(move || rows.iter().for_each(|r| drop(logged.send((i, r)))));
        feeds.push(feed);
    }
    drop(logged);
    let rate = displays.first().map_or(60.0, |d| d.rate);
    let mut feeding = Vec::new();
    if one {
        // One thread for every display, on the pace of the first: as one output with one wide picture would be fed.
        feeding.push(std::thread::spawn(move || {
            system::feed_thread(rate);
            while feeds.iter_mut().all(|f| f.step()) {}
        }));
    } else {
        for (i, mut feed) in feeds.into_iter().enumerate() {
            let rate = displays[i].rate;
            feeding.push(std::thread::spawn(move || {
                system::feed_thread(rate);
                feed.run();
            }));
        }
    }

    // Go: every 1.5 s and a few ms more each time, so it lands at every point of a refresh.
    std::thread::spawn(move || {
        let mut painter = Painter::new();
        let mut n = 1;
        let mut next = picture(n, &mut painter, &gpu);
        let start = system::now();
        while system::now() - start < secs {
            std::thread::sleep(Duration::from_secs_f64(1.5 + f64::from(n % 17) * 0.001));
            let asked = system::now();
            for o in &orders {
                let _ = o.send(Order::Show { picture: next.clone(), asked, scene: format!("go{n}") });
            }
            n += 1;
            next = picture(n, &mut painter, &gpu);
        }
        orders.iter().for_each(|o| drop(o.send(Order::Stop)));
        feeding.into_iter().for_each(|f| drop(f.join()));
        let rows = collect(logs, &covers);
        write(&csv, &rows);
        println!("Rows: {csv}");
        judge::report(&rows, &names).iter().for_each(|l| println!("{l}"));
        std::process::exit(0)
    });
    stage.run()
}

fn collect(logs: Receiver<(usize, Row)>, covers: &[Cover]) -> Vec<Shown> {
    std::thread::sleep(Duration::from_millis(300));
    logs.try_iter()
        .map(|(display, r)| Shown {
            display,
            handed: r.handed,
            shown: r.shown,
            asked: r.asked,
            scene: r.scene.unwrap_or_default(),
            window: covers.get(display) != Some(&Cover::All),
        })
        .collect()
}
