//! The output program: `displays` lists what there is, `numbers` shows a number on each display, `show` puts slides on
//! one and judges the run. Nothing here names an operating system (ADR-004).

use std::io::Write;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use cmverse_core::{Layer, Outline, Scene, TextBox, TextStyle};
use cmverse_draw::Painter;
use cmverse_output::display::{choose, lines, number_scene, Display};
use cmverse_output::feed::{Feed, Order};
use cmverse_output::gpu::Gpu;
use cmverse_output::measure::{Row, Summary};
use cmverse_output::paint::{keep_drawing, Job};
use cmverse_output::system::{self, Cover};

const SCREEN: (u32, u32) = (1920, 1080);
const USAGE: &str = "Use: cmverse-output displays | numbers [seconds] | show [--display N|IDENTITY] [--scene FILE.json] [--minutes M] [--lead MS] [--report FILE]";

/// Said to the operator; a closed terminal does not stop anything.
fn out(line: &str) {
    let _ = writeln!(std::io::stdout(), "{line}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    let done = match args.first().map(String::as_str) {
        Some("displays") => list(),
        Some("numbers") => numbers(rest),
        Some("show") => show(rest),
        _ => Err(USAGE.to_string()),
    };
    if let Err(why) = done {
        let _ = writeln!(std::io::stderr(), "{why}");
        std::process::exit(1);
    }
}

fn list() -> Result<(), String> {
    let displays = system::displays()?;
    describe(&displays).iter().for_each(|l| out(l));
    Ok(())
}

fn describe(displays: &[Display]) -> Vec<String> {
    let mut all = lines(displays);
    let own = if system::separate_spaces() {
        "on"
    } else {
        "off"
    };
    all.push(format!("Each display has its own space: {own}"));
    all
}

/// Everything that is said is printed by this one thread.
fn printer() -> Sender<String> {
    let (say, said) = channel::<String>();
    std::thread::spawn(move || said.iter().for_each(|l| out(&l)));
    say
}

fn gpu() -> Result<Arc<Gpu>, String> {
    Gpu::new().map(Arc::new).map_err(|e| e.to_string())
}

/// The feeding thread of one display: the system is told what it has to do first.
fn feed_on(
    feed: impl FnOnce() -> Feed<system::SystemGlass> + Send + 'static,
    rate: f64,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        system::feed_thread(rate);
        feed().run();
    })
}

fn numbers(args: &[String]) -> Result<(), String> {
    let seconds: f64 = match args.first() {
        Some(s) => s
            .parse()
            .map_err(|_| format!("“{s}” is not a number of seconds."))?,
        None => 4.0,
    };
    let displays = system::displays()?;
    let gpu = gpu()?;
    let (say, mut painter) = (printer(), Painter::new());
    let mut on = Vec::new();
    let mut ready = Vec::new();
    for (i, d) in displays
        .iter()
        .enumerate()
        .filter(|(_, d)| d.mirrors.is_none())
    {
        let (orders, from) = channel();
        let drawing = painter.draw(&number_scene(i + 1, d), SCREEN.0 as u16, SCREEN.1 as u16);
        let picture = gpu.picture(&drawing).map_err(|e| e.to_string())?;
        orders
            .send(Order::Show {
                picture,
                asked: 0.0,
            })
            .map_err(|e| e.to_string())?;
        on.push((i, Cover::Middle, orders.clone()));
        ready.push((from, d.rate, orders));
    }
    let (stage, glasses) = system::Stage::open(&gpu, &displays, on, say.clone())?;
    let orders: Vec<Sender<Order>> = ready.iter().map(|r| r.2.clone()).collect();
    for (glass, (from, rate, _)) in glasses.into_iter().zip(ready) {
        let (gpu, say) = (gpu.clone(), say.clone());
        feed_on(move || Feed::new(gpu, glass, SCREEN, rate, from, say), rate);
    }
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs_f64(seconds.max(0.0)));
        orders.iter().for_each(|o| {
            let _ = o.send(Order::Stop);
        });
        std::thread::sleep(Duration::from_millis(200));
        std::process::exit(0)
    });
    stage.run()
}

#[derive(Default)]
struct Options {
    display: Option<String>,
    scene: Option<String>,
    minutes: Option<f64>,
    lead: Option<f64>,
    report: Option<String>,
}

fn options(args: &[String]) -> Result<Options, String> {
    let mut o = Options::default();
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("{flag} needs a value. {USAGE}"))
        };
        let number = |v: &String| {
            v.parse::<f64>()
                .map_err(|_| format!("“{v}” is not a number."))
        };
        match flag.as_str() {
            "--display" => o.display = Some(value()?.clone()),
            "--scene" => o.scene = Some(value()?.clone()),
            "--minutes" => o.minutes = Some(number(value()?)?),
            "--lead" => o.lead = Some(number(value()?)?),
            "--report" => o.report = Some(value()?.clone()),
            other => return Err(format!("“{other}” is not known. {USAGE}")),
        }
    }
    Ok(o)
}

/// Slides of three lengths, in plain English, white with an outline and nothing behind them.
fn slide(n: u32) -> Scene {
    let words = [
        "A short line.",
        "A line of middle length, that takes a little more of the screen.",
        "A longer text, to see that the picture stays calm when the words need more room: three lines of words, one after the other, and every one of them in the same place.",
    ];
    let text = format!(
        "Slide {n}\n{}",
        words
            .get(n as usize % words.len())
            .copied()
            .unwrap_or_default()
    );
    let style = TextStyle {
        size: 110.0,
        outline: Some(Outline {
            width: 0.04,
            color: [0, 0, 0, 255],
        }),
        ..Default::default()
    };
    let boxed = TextBox {
        x: 96.0,
        y: 54.0,
        w: 1728.0,
        h: 972.0,
        text,
        opacity: 1.0,
        radius: 0.0,
        style,
        fill: None,
        same_size_as: vec![],
    };
    Scene {
        slide: Some(Layer {
            width: 1920.0,
            height: 1080.0,
            safe: 0.05,
            boxes: vec![boxed],
        }),
    }
}

fn job(scene: Scene) -> Job {
    Job {
        scene,
        size: (SCREEN.0 as u16, SCREEN.1 as u16),
        asked: 0.0,
    }
}

/// Draws jobs; a new painter after one failed, as the old one may be in a state nobody knows.
fn painting(work: Receiver<Job>, gpu: Arc<Gpu>, to: Sender<Order>, say: Sender<String>) {
    std::thread::spawn(move || {
        let mut painter = Painter::new();
        let draw = move |scene: &Scene, w: u16, h: u16| match catch_unwind(AssertUnwindSafe(|| {
            painter.draw(scene, w, h)
        })) {
            Ok(drawing) => drawing,
            Err(why) => {
                painter = Painter::new();
                resume_unwind(why)
            }
        };
        keep_drawing(&work, draw, &gpu, &to, &say);
    });
}

fn show(args: &[String]) -> Result<(), String> {
    let o = options(args)?;
    let displays = system::displays()?;
    let at = choose(&displays, o.display.as_deref())?;
    let Some(chosen) = displays.get(at) else {
        return Err("There is no such display.".into());
    };
    let (rate, say) = (chosen.rate, printer());
    describe(&displays).iter().for_each(|l| out(l));
    out(&format!("Using display {}: {}", at + 1, chosen.name));
    let _awake = system::stay_awake();
    let gpu = gpu()?;
    let (orders, from) = channel();
    let (stage, mut glasses) = system::Stage::open(
        &gpu,
        &displays,
        vec![(at, Cover::All, orders.clone())],
        say.clone(),
    )?;
    let over = stage.over();
    let Some(glass) = glasses.pop() else {
        return Err("The output has no window.".into());
    };

    // With a time to run, the rows are kept by a thread of their own, never by the feed.
    let (log, rows) = match o.minutes {
        Some(_) => {
            let (log, rows) = channel::<Row>();
            (Some(log), Some(collect(rows)))
        }
        None => (None, None),
    };
    let lead = o.lead;
    let (feed_gpu, feed_say) = (gpu.clone(), say.clone());
    let feeding = feed_on(
        move || {
            let mut feed = Feed::new(feed_gpu, glass, SCREEN, rate, from, feed_say);
            feed.log = log;
            if let Some(ms) = lead {
                feed.clock.lead = ms / 1000.0;
            }
            feed
        },
        rate,
    );

    let (work, jobs) = channel();
    match &o.scene {
        Some(file) => {
            let text = std::fs::read_to_string(file)
                .map_err(|e| format!("The scene “{file}” cannot be read: {e}."))?;
            let scene = serde_json::from_str(&text)
                .map_err(|e| format!("The scene “{file}” is not a scene: {e}."))?;
            painting(jobs, gpu.clone(), orders.clone(), say.clone());
            work.send(job(scene)).map_err(|e| e.to_string())?;
        }
        None => {
            // Each slide is drawn ahead and given to the feed at the moment of Go.
            let (ready, picture) = channel();
            painting(jobs, gpu.clone(), ready, say.clone());
            let orders = orders.clone();
            std::thread::spawn(move || {
                let mut n = 1;
                let mut wait = 0.5;
                let _ = work.send(job(slide(n)));
                loop {
                    std::thread::sleep(Duration::from_secs_f64(wait));
                    wait = 5.0;
                    if let Ok(Order::Show { picture, .. }) = picture.try_recv() {
                        if orders
                            .send(Order::Show {
                                picture,
                                asked: system::now(),
                            })
                            .is_err()
                        {
                            break;
                        }
                    }
                    n += 1;
                    if work.send(job(slide(n))).is_err() {
                        break;
                    }
                }
            });
        }
    }

    if let (Some(minutes), Some(rows)) = (o.minutes, rows) {
        let settings = format!(
            "Display: {} ({} × {}, {} Hz)\nScene: {}\nLead: {} ms\nMinutes: {minutes}",
            chosen.name,
            chosen.width,
            chosen.height,
            rate,
            o.scene
                .as_deref()
                .unwrap_or("made-up slides, one every 5 seconds"),
            o.lead.map_or("standard".to_string(), |l| l.to_string()),
        );
        let report = o.report.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs_f64(minutes.max(0.0) * 60.0));
            let _ = orders.send(Order::Stop);
            let _ = feeding.join();
            let rows = rows.join().unwrap_or_default();
            let mut text = vec![settings];
            text.extend(Summary::of(&rows, None, rate).lines());
            if let Ok(over) = over.lock() {
                text.extend(over.lines());
            }
            let text = text.join("\n");
            out(&text);
            if let Some(file) = report {
                if let Err(e) = std::fs::write(&file, format!("{text}\n")) {
                    out(&format!("The report cannot be written to “{file}”: {e}."));
                }
            }
            std::process::exit(0)
        });
    }
    stage.run()
}

/// Keeps the rows and says each minute how many pictures were lost: refreshes with no picture, and pictures that
/// never got to the display.
fn collect(rows: Receiver<Row>) -> std::thread::JoinHandle<Vec<Row>> {
    std::thread::spawn(move || {
        let (mut all, mut minute, mut lost, mut before): (Vec<Row>, u32, u64, Option<u64>) =
            (vec![], 1, 0, None);
        let mut first = None;
        for row in rows {
            let begun = *first.get_or_insert(row.target);
            while row.target - begun >= f64::from(minute) * 60.0 {
                out(&format!("Minute {minute}: {lost} pictures lost"));
                (minute, lost) = (minute + 1, 0);
            }
            let gap = before.map_or(0, |b| row.ticks.saturating_sub(b + 1));
            lost += gap + u64::from(row.shown <= 0.0);
            before = Some(row.ticks);
            all.push(row);
        }
        all
    })
}
