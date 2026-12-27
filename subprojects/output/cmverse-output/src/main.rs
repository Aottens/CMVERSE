//! The output program: `displays` lists what there is, `numbers` shows a number on each display, `show` puts slides on
//! one and judges the run. Nothing here names an operating system (ADR-004).

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use cmverse_core::{Layer, Monitor, Outline, Output, Scene, TextBox, TextStyle};
use cmverse_draw::Painter;
use cmverse_output::display::{
    choose, lines, monitors, number_scene, own_space_line, Display, Wanted,
};
use cmverse_output::feed::{Feed, Glass, Order};
use cmverse_output::gpu::Gpu;
use cmverse_output::live::{self, Outlets};
use cmverse_output::measure::{Row, Summary};
use cmverse_output::memory::{MemoryGlass, RATE};
use cmverse_output::paint::{keep_drawing, make, renewing, Job};
use cmverse_output::system::{self, Cover};

const SCREEN: (u32, u32) = (1920, 1080);
const USAGE: &str = "Use: cmverse-output displays | numbers [seconds] | show [--display N|IDENTITY] [--scene FILE.json] [--minutes M] [--lead MS] [--report FILE] [--video FILE] [--screens N] | live [--port N] [--screen NAME] [--display N|IDENTITY | --memory FILE | --window] [--rows FILE] [--daemon PROGRAM [--daemon-arg WORD]...]";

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
        Some("live") => live(rest),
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
    all.push(own_space_line(system::separate_spaces()));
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
fn feed_on<G: Glass + Send + 'static>(
    feed: impl FnOnce() -> Feed<G> + Send + 'static,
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
    let told = monitors(&displays);
    for (i, d) in displays
        .iter()
        .enumerate()
        .filter(|(_, d)| d.mirrors.is_none())
    {
        let (orders, from) = channel();
        let Some(monitor) = told.get(i) else { continue };
        let drawing = painter.draw(
            &number_scene(i + 1, monitor),
            SCREEN.0 as u16,
            SCREEN.1 as u16,
        );
        let picture = gpu.picture(&drawing).map_err(|e| e.to_string())?;
        orders
            .send(Order::Show {
                picture,
                asked: 0.0,
                scene: String::new(),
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
    video: Option<String>,
    screens: Option<u32>,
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
            "--video" => o.video = Some(value()?.clone()),
            "--screens" => {
                let v = value()?;
                o.screens = Some(
                    v.parse::<u32>()
                        .ok()
                        .filter(|n| (1..=16).contains(n))
                        .ok_or_else(|| format!("“{v}” is not a number of screens from 1 to 16."))?,
                );
            }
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
        second: None,
        mark: None,
        chords: None,
    };
    Scene {
        slide: Some(Layer {
            width: 1920.0,
            height: 1080.0,
            safe: 0.05,
            view: None,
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

fn painting(work: Receiver<Job>, gpu: Arc<Gpu>, to: Sender<Order>, say: Sender<String>) {
    std::thread::spawn(move || keep_drawing(&work, renewing(), &gpu, &to, &say));
}

fn show(args: &[String]) -> Result<(), String> {
    let o = options(args)?;
    // A scene that cannot be used ends the program before any display is looked at.
    let scene = match &o.scene {
        Some(file) => {
            let text = std::fs::read_to_string(file)
                .map_err(|e| format!("The scene “{file}” cannot be read: {e}."))?;
            let scene = serde_json::from_str(&text)
                .map_err(|e| format!("The scene “{file}” is not a scene: {e}."))?;
            Some(scene)
        }
        None => None,
    };
    let displays = system::displays()?;
    let at = choose(&displays, o.display.as_deref())?;
    let Some(chosen) = displays.get(at) else {
        return Err("There is no such display.".into());
    };
    let (rate, say) = (chosen.rate, printer());
    // A clip that cannot be opened ends the program before any window opens.
    let (gpu, clip) = (gpu()?, o.video.as_deref().map(std::path::Path::new));
    let video = clip
        .map(|path| system::video(path, &gpu, say.clone()))
        .transpose()?;
    let fps = video.as_ref().map(|v| v.fps);
    let screens = o.screens.unwrap_or(1);
    let also = (1..screens)
        .map(|_| gpu.target(SCREEN).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    describe(&displays).iter().for_each(|l| out(l));
    out(&format!("Using display {}: {}", at + 1, chosen.name));
    let _awake = system::stay_awake();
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
            (Some(log), Some(collect(rows, fps, rate)))
        }
        None => (None, None),
    };
    let lead = o.lead.map(|ms| ms / 1000.0);
    let (feed_gpu, feed_say) = (gpu.clone(), say.clone());
    let feeding = feed_on(
        move || {
            let mut feed = Feed::new(feed_gpu, glass, SCREEN, rate, from, feed_say);
            feed.log = log;
            feed.video = video;
            feed.also = also;
            feed.clock.lead = lead;
            feed
        },
        rate,
    );

    let (work, jobs) = channel();
    match scene {
        Some(scene) => {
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
                                scene: String::new(),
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
            "Display: {} ({} × {}, {} Hz)\nScene: {}\nVideo: {}\nScreens: {screens}\nLead: {}\nMinutes: {minutes}",
            chosen.name,
            chosen.width,
            chosen.height,
            rate,
            o.scene
                .as_deref()
                .unwrap_or("made-up slides, one every 5 seconds"),
            clip.and_then(|p| p.file_name())
                .map_or("none".to_string(), |n| format!(
                    "{} at {} fps",
                    n.to_string_lossy(),
                    fps.unwrap_or_default()
                )),
            o.lead.map_or("standard".to_string(), |l| format!("{l} ms")),
        );
        let report = o.report.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs_f64(minutes.max(0.0) * 60.0));
            let _ = orders.send(Order::Stop);
            let _ = feeding.join();
            let rows = rows.join().unwrap_or_default();
            let mut text = vec![settings];
            text.extend(Summary::of(&rows, fps, rate).lines());
            if let Ok(over) = over.lock() {
                text.extend(over.lines());
            }
            let text = text.join("\n");
            out(&text);
            if let Some(file) = report {
                if let Err(e) = std::fs::write(&file, format!("{text}\n")) {
                    out(&format!("The report cannot be written to “{file}”: {e}."));
                }
                if let Err(e) = write_rows(&format!("{file}.csv"), &rows) {
                    out(&format!("The rows cannot be written to “{file}.csv”: {e}."));
                }
            }
            std::process::exit(0)
        });
    }
    stage.run()
}

fn write_rows(file: &str, rows: &[Row]) -> std::io::Result<()> {
    let mut w = std::io::BufWriter::new(std::fs::File::create(file)?);
    writeln!(w, "ticks,frame,target,start,handed,shown,asked")?;
    for r in rows {
        let frame = r.frame.map_or(String::new(), |f| f.to_string());
        writeln!(
            w,
            "{},{frame},{:.6},{:.6},{:.6},{:.6},{:.6}",
            r.ticks, r.target, r.start, r.handed, r.shown, r.asked
        )?;
    }
    w.flush()
}

/// Keeps the rows and says each minute how the run goes so far.
fn collect(rows: Receiver<Row>, fps: Option<f64>, rate: f64) -> std::thread::JoinHandle<Vec<Row>> {
    std::thread::spawn(move || {
        let (mut all, mut minute): (Vec<Row>, u32) = (vec![], 1);
        for row in rows {
            let begun = all.first().map_or(row.target, |r| r.target);
            if row.target - begun >= f64::from(minute) * 60.0 {
                let so_far = Summary::of(&all, fps, rate).lines();
                out(&format!(
                    "Minute {minute}: {}",
                    so_far.first().map_or("", |l| l)
                ));
                minute += 1;
            }
            all.push(row);
        }
        all
    })
}

struct Live {
    port: u16,
    screen: Option<String>,
    display: Option<String>,
    memory: Option<String>,
    /// For trying only: the picture in a window on the main display.
    window: bool,
    rows: Option<String>,
    /// The daemon to start again when it is gone, and the words it was started with.
    daemon: Option<String>,
    daemon_args: Vec<String>,
}

fn live_options(args: &[String]) -> Result<Live, String> {
    let mut o = Live {
        port: 7330,
        screen: None,
        display: None,
        memory: None,
        window: false,
        rows: None,
        daemon: None,
        daemon_args: Vec::new(),
    };
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{flag} needs a value. {USAGE}"))
        };
        match flag.as_str() {
            "--port" => {
                let v = value()?;
                o.port = v
                    .parse()
                    .map_err(|_| format!("“{v}” is not a port number."))?;
            }
            "--screen" => o.screen = Some(value()?),
            "--display" => o.display = Some(value()?),
            "--memory" => o.memory = Some(value()?),
            "--window" => o.window = true,
            "--rows" => o.rows = Some(value()?),
            "--daemon" => o.daemon = Some(value()?),
            "--daemon-arg" => o.daemon_args.push(value()?),
            other => return Err(format!("“{other}” is not known. {USAGE}")),
        }
    }
    if o.display.is_some() && o.memory.is_some() {
        return Err(format!(
            "--display cannot go with --memory, which has no display. {USAGE}"
        ));
    }
    if o.window && (o.display.is_some() || o.memory.is_some()) {
        let with = if o.display.is_some() {
            "--display"
        } else {
            "--memory"
        };
        return Err(format!("--window cannot go with {with}. {USAGE}"));
    }
    Ok(o)
}

/// The feed of `live`: its rows and its lines go back to the loop of `live::start`.
fn feed_live<G: Glass + Send + 'static>(
    gpu: &Arc<Gpu>,
    glass: G,
    rate: f64,
    from: Receiver<Order>,
    say: Sender<String>,
    log: Sender<Row>,
) {
    let gpu = gpu.clone();
    feed_on(
        move || {
            let mut feed = Feed::new(gpu, glass, SCREEN, rate, from, say);
            feed.log = Some(log);
            feed
        },
        rate,
    );
}

/// What `live` makes its outputs of: files (`--memory`), or windows on displays, asked of the stage.
struct Here {
    gpu: Arc<Gpu>,
    /// `--memory`: the file of the default output; every other output is `<name>.ppm` beside it.
    memory: Option<PathBuf>,
    windows: Option<system::Requests>,
    /// For the default output only: `--display` and `--window`.
    display: Option<String>,
    window: bool,
    /// Every output asked for: each one is opened knowing what displays the others have.
    asked: Vec<Output>,
    /// The window of each output, and whether it covers its display.
    open: HashMap<String, (u64, bool)>,
    /// The feeds of the numbers that *Identify* shows, by the id of their windows.
    numbers: HashMap<u64, Sender<Order>>,
    awake: Option<system::Awake>,
}

impl Outlets for Here {
    fn asked(&mut self, outputs: &[Output]) {
        self.asked = outputs.to_vec();
    }

    fn open(
        &mut self,
        o: &Output,
        log: Sender<Row>,
        say: Sender<String>,
    ) -> Result<Sender<Order>, String> {
        let (orders, from) = channel();
        if let Some(file) = &self.memory {
            let path = match o.name.as_str() {
                "" => file.clone(),
                name if Path::new(name).file_name() == Some(name.as_ref()) => file
                    .parent()
                    .unwrap_or(Path::new(""))
                    .join(format!("{name}.ppm")),
                name => return Err(format!("“{name}” cannot be the name of an output here.")),
            };
            let glass = MemoryGlass::new(self.gpu.clone(), path, (o.width, o.height))?;
            feed_live(&self.gpu, glass, RATE, from, say, log);
            return Ok(orders);
        }
        let Some(windows) = &self.windows else {
            return Err("The output has no windows.".into());
        };
        // The display is found on the main thread, by the stage.
        let wanted = Wanted {
            name: o.name.clone(),
            display: o.display.clone(),
            others: self
                .asked
                .iter()
                .filter(|other| other.name != o.name)
                .filter_map(|other| other.display.clone())
                .collect(),
            choice: self.display.clone(),
            trial: self.window,
        };
        let opened = windows.open(wanted, orders.clone())?;
        if opened.cover == Cover::Window {
            out("Trial: the picture is in a window, not on an output.");
        } else {
            out(&format!("Using display {}: {}", opened.number, opened.name));
        }
        let rate = if opened.rate > 0.0 { opened.rate } else { 60.0 };
        feed_live(&self.gpu, opened.glass, rate, from, say, log);
        self.open
            .insert(o.name.clone(), (opened.id, opened.cover == Cover::All));
        self.awake();
        Ok(orders)
    }

    fn close(&mut self, name: &str) {
        if let (Some((id, _)), Some(windows)) = (self.open.remove(name), &self.windows) {
            windows.close(id);
        }
        self.awake();
    }

    fn displays(&self) -> Vec<Monitor> {
        self.windows
            .as_ref()
            .map(|w| monitors(&w.displays()))
            .unwrap_or_default()
    }

    fn display(&self, name: &str) -> Option<String> {
        let (id, _) = self.open.get(name)?;
        self.windows.as_ref()?.display(*id)
    }

    fn gone(&self, name: &str) -> Option<String> {
        let (id, _) = self.open.get(name)?;
        self.windows.as_ref()?.gone(*id)
    }

    fn identify(&mut self, display: &str, scene: Scene) -> Result<u64, String> {
        let Some(windows) = &self.windows else {
            return Err("This output has no displays to show a number on.".into());
        };
        let wanted = Wanted {
            display: Some(display.into()),
            ..Wanted::default()
        };
        let (orders, from) = channel();
        let opened = windows.identify(wanted, orders.clone())?;
        let rate = if opened.rate > 0.0 { opened.rate } else { 60.0 };
        // Nobody listens to a number's feed; what it says is lost.
        let (say, _) = channel();
        let (gpu, glass) = (self.gpu.clone(), opened.glass);
        feed_on(move || Feed::new(gpu, glass, SCREEN, rate, from, say), rate);
        let (gpu, to) = (self.gpu.clone(), orders.clone());
        std::thread::spawn(move || {
            let size = (SCREEN.0 as u16, SCREEN.1 as u16);
            let (picture, _) = make(&mut renewing(), &gpu, &scene, size);
            let shown = picture.map(|picture| Order::Show {
                picture,
                asked: 0.0,
                scene: String::new(),
            });
            shown.into_iter().for_each(|order| drop(to.send(order)));
        });
        self.numbers.insert(opened.id, orders);
        Ok(opened.id)
    }

    fn unidentify(&mut self, handle: u64) {
        if let Some(orders) = self.numbers.remove(&handle) {
            let _ = orders.send(Order::Stop);
        }
        if let Some(windows) = &self.windows {
            windows.close(handle);
        }
    }
}

impl Here {
    /// A real output keeps the Mac awake; a trial does not need to.
    fn awake(&mut self) {
        let full = self.open.values().any(|w| w.1);
        if !full {
            self.awake = None;
        } else if self.awake.is_none() {
            self.awake = Some(system::stay_awake());
        }
    }
}

/// Follows the daemon: the outputs it asks for are made when the scenes come, as files or as windows on displays.
fn live(args: &[String]) -> Result<(), String> {
    let o = live_options(args)?;
    let daemon = o.daemon.clone().map(|p| (p, o.daemon_args.clone()));
    // A file that cannot be made ends the program before any display is looked at.
    let written = match &o.rows {
        Some(file) => {
            let made = std::fs::File::create(file).and_then(|mut f| {
                f.write_all(b"asked,handed,shown\n")?;
                Ok(f)
            });
            Some(made.map_err(|e| format!("The rows cannot be written to “{file}”: {e}."))?)
        }
        None => None,
    };
    let gpu = gpu()?;
    let here = |windows| Here {
        gpu: gpu.clone(),
        memory: o.memory.as_ref().map(PathBuf::from),
        windows,
        display: o.display.clone(),
        window: o.window,
        asked: vec![],
        open: HashMap::new(),
        numbers: HashMap::new(),
        awake: None,
    };
    if o.memory.is_some() {
        live::start(
            gpu.clone(),
            o.port,
            o.screen.clone(),
            daemon,
            Box::new(here(None)),
            written,
        );
        loop {
            std::thread::park();
        }
    }
    let displays = system::displays()?;
    // A display that is asked for and cannot be used ends the program before any window; no window opens before the
    // first scenes, and a display with no route is not touched.
    if o.display.is_some() {
        choose(&displays, o.display.as_deref())?;
    }
    let (stage, _) = system::Stage::open(&gpu, &displays, vec![], printer())?;
    let windows = Some(stage.requests());
    live::start(
        gpu.clone(),
        o.port,
        o.screen.clone(),
        daemon,
        Box::new(here(windows)),
        written,
    );
    stage.run()
}
