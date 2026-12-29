//! The output on the daemon's contract (`engine/INTERFACE.md`): it follows the scenes the daemon tells it and says what
//! is on, what is ready and what it cannot do (ENG-03, ENG-04, ENG-06, ENG-12). Threads: the link to the daemon, the
//! painter, one feed per output (made by the caller's `Outlets`, when this loop asks) and this loop, which owns the
//! decisions and talks only through channels. A thread that stops changes nothing on the screens: a feed goes on with
//! the picture it has.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::Write;
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use cmverse_core::{Answer, Failed, Monitor, OutputState, Ready, Scene, Scenes, State};
use cmverse_draw::Drawing;
use serde_json::{json, Value};
use tungstenite::protocol::Role;
use tungstenite::{Message, WebSocket};

use crate::display::{mirror_line, number_scene};
use crate::feed::Order;
use crate::follow::{wanted, Do, Follow, Output};
use crate::gpu::{Area, Gpu, Picture, Route};
use crate::measure::Row;
use crate::paint::{make, renewing, screen_size, size_within};
use crate::pattern::test_scene;
use crate::system;

/// What a route's screen is, when its picture says nothing of its own.
const SCREEN: (u32, u32) = (1920, 1080);
/// A peer that says nothing does not hold the link up longer than this.
const PATIENCE: Duration = Duration::from_secs(1);
const AGAIN: Duration = Duration::from_millis(250);
/// A daemon on this computer takes a connection at once. Windows refuses one to a closed port only after a second or
/// more, which would put off the start of the daemon (ENG-06).
const REACH: Duration = Duration::from_millis(250);
/// No connection for this long: the daemon is started again.
const GRACE: Duration = Duration::from_secs(1);
/// An output that could not be made is tried again this often.
const RETRY: Duration = Duration::from_secs(1);
/// *Identify* keeps its number on the display this long (OUT-02).
const IDENTIFY: f64 = 5.0;

/// What makes and ends the outputs the scenes ask for (OUT-01). A made output is a feed on its own thread; its rows
/// and its lines go back to the loop through `log` and `say`. The loop calls it from its own thread, and only for a
/// setup step: nothing in a feed waits for it.
pub trait Outlets: Send {
    /// Every output the scenes ask for, told before any of them is opened: two displays of one kind are only told
    /// apart by who knows what all outputs have (OUT-02).
    fn asked(&mut self, _outputs: &[Output]) {}
    /// The orders of the new output's feed, or why it cannot be made, in words for the operator.
    fn open(
        &mut self,
        output: &Output,
        log: Sender<Row>,
        say: Sender<String>,
    ) -> Result<Sender<Order>, String>;
    /// The loop has sent the output's feed `Order::Stop`: its window goes.
    fn close(&mut self, name: &str);
    /// Every display of this computer now.
    fn displays(&self) -> Vec<Monitor> {
        vec![]
    }
    /// The identity of the display that the output `name` is on.
    fn display(&self, _name: &str) -> Option<String> {
        None
    }
    /// The name of the display of the output `name`, while that display is gone.
    fn gone(&self, _name: &str) -> Option<String> {
        None
    }
    /// Puts `scene` in the middle of the display of this identity (OUT-02); the number says which window to end.
    fn identify(&mut self, _display: &str, _scene: Scene) -> Result<u64, String> {
        Err("This output has no displays to show a number on.".into())
    }
    /// Ends what `identify` made.
    fn unidentify(&mut self, _handle: u64) {}
}

enum Event {
    /// A new connection; the loop writes on this half.
    Linked(WebSocket<TcpStream>),
    Lost,
    /// A text from the daemon, and when it came.
    Heard(String, f64),
    Drawn(String, Option<Picture>, Vec<String>),
    /// A small picture for the apps (UI-11): the scene's id and its PNG in base64, when it could be made.
    Small(String, Option<String>),
    /// The picture of a layout being edited (LAY-08): its layout, the id it was asked with and its PNG when it could be made.
    Edited {
        layout: String,
        id: String,
        png: Option<String>,
    },
    /// The picture of a slide that is not on (UI-08): its id and its PNG, `None` when it could not be made.
    Slide {
        id: String,
        png: Option<String>,
    },
    /// The test picture of this key, when it could be made.
    Tested(String, Option<Picture>),
    /// A row of the output of this name.
    Row(String, Row),
    Said(String),
}

/// What is drawn for the apps alone and never reaches a screen (LAY-08, UI-08).
enum Apart {
    /// A layout being edited: its layout, the id it was asked with and its scene.
    Layout(String, String, Scene),
    /// Slides that are not on, in the order they are wanted.
    Slides(Vec<Ready>),
}

/// Starts the link, the painter and the loop, and returns. No output exists until the first scenes ask for one.
pub fn start(
    gpu: Arc<Gpu>,
    port: u16,
    told: Option<String>,
    daemon: Option<(String, Vec<String>)>,
    outlets: Box<dyn Outlets>,
    written: Option<File>,
) {
    let (events, from) = channel();
    let (jobs, work) = channel::<(String, Scene)>();
    let (tests, tested) = channel::<(String, Scene, (u32, u32))>();
    let (e, painter) = (events.clone(), gpu.clone());
    std::thread::spawn(move || {
        let mut draw = renewing();
        let fit = |n: u32| u16::try_from(n).unwrap_or(u16::MAX);
        for (key, scene, size) in tested {
            let (picture, lines) = make(&mut draw, &painter, &scene, (fit(size.0), fit(size.1)));
            lines.into_iter().for_each(|l| drop(e.send(Event::Said(l))));
            if e.send(Event::Tested(key, picture)).is_err() {
                return;
            }
        }
    });
    let e = events.clone();
    std::thread::spawn(move || {
        let mut draw = renewing();
        for (id, scene) in work {
            let (size, said) = screen_size(&scene, gpu.limit());
            let (picture, mut lines) = make(&mut draw, &gpu, &scene, size);
            lines.splice(0..0, said);
            if e.send(Event::Drawn(id, picture, lines)).is_err() {
                return;
            }
        }
    });
    // The pictures for the apps are drawn apart, so neither the feed nor the painter above waits for them.
    let (small, previews) = channel::<(String, Scene)>();
    let e = events.clone();
    std::thread::spawn(move || {
        let mut draw = renewing();
        for (id, scene) in previews {
            let png = catch_unwind(AssertUnwindSafe(|| preview(&mut draw, &scene, 960, 540)))
                .unwrap_or(None);
            if e.send(Event::Small(id, png)).is_err() {
                return;
            }
        }
    });
    // A layout being edited and slides that are not on are drawn on a thread of their own and never reach a screen
    // (LAY-08, UI-08): only the newest layout and the newest row of slides count, and the layout goes first.
    let (edit, edits) = channel::<Apart>();
    let e = events.clone();
    std::thread::spawn(move || {
        let mut draw = renewing();
        let mut picture = |scene: &Scene, bounds| {
            let (w, h) = size_within(scene, bounds);
            catch_unwind(AssertUnwindSafe(|| preview(&mut draw, scene, w, h))).unwrap_or(None)
        };
        let mut layout = None;
        let mut row = VecDeque::new();
        loop {
            // It waits only with nothing to draw; all that has come by then counts before the next drawing.
            let first = if layout.is_none() && row.is_empty() {
                let Ok(asked) = edits.recv() else { return };
                Some(asked)
            } else {
                None
            };
            for asked in first.into_iter().chain(edits.try_iter()) {
                match asked {
                    Apart::Layout(name, id, scene) => layout = Some((name, id, scene)),
                    Apart::Slides(slides) => row = VecDeque::from(slides),
                }
            }
            let drawn = if let Some((layout, id, scene)) = layout.take() {
                let png = picture(&scene, (1920, 1080));
                Event::Edited { layout, id, png }
            } else if let Some(Ready { id, scene }) = row.pop_front() {
                let png = picture(&scene, (480, 270));
                Event::Slide { id, png }
            } else {
                continue;
            };
            if e.send(drawn).is_err() {
                return;
            }
        }
    });
    let e = events.clone();
    std::thread::spawn(move || link(port, daemon, &e));
    std::thread::spawn(move || {
        let mut looping = Loop::new(told, outlets, events, jobs, small, tests, written);
        looping.edit = Some(edit);
        looping.run(from)
    });
}

/// What the apps get of a scene (UI-11, LAY-10): its picture at `w` x `h` as an RGB PNG in base64.
fn preview(
    draw: &mut impl FnMut(&Scene, u16, u16) -> Drawing,
    scene: &Scene,
    w: u16,
    h: u16,
) -> Option<String> {
    let drawing = draw(scene, w, h);
    // The colour over black: premultiplied RGBA without its alpha.
    let rgb: Vec<u8> = drawing
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|[r, g, b, _]| [*r, *g, *b])
        .collect();
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, drawing.width.into(), drawing.height.into());
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let written = encoder
        .write_header()
        .and_then(|mut w| w.write_image_data(&rgb).and_then(|()| w.finish()));
    let text = written.ok().map(|()| data_encoding::BASE64.encode(&bytes));
    // ponytail: a picture over 768 KiB is left out, as the daemon's queue is small; a smaller size if slides ever need it.
    text.filter(|t| {
        let fits = t.len() <= 768 * 1024;
        if !fits {
            let _ = writeln!(
                std::io::stderr(),
                "A picture for the apps is too big: left out."
            );
        }
        fits
    })
}

/// The two halves of a connection: one reads (the link thread), one writes (the loop). The daemon never pings, so only
/// one side ever writes.
fn connect(port: u16) -> Result<(WebSocket<TcpStream>, WebSocket<TcpStream>), String> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let io = |e: std::io::Error| e.to_string();
    let stream = TcpStream::connect_timeout(&addr, REACH).map_err(io)?;
    stream.set_nodelay(true).map_err(io)?;
    stream.set_write_timeout(Some(PATIENCE)).map_err(io)?;
    stream.set_read_timeout(Some(PATIENCE)).map_err(io)?;
    let half = stream.try_clone().map_err(io)?;
    let (reader, _) = tungstenite::client(format!("ws://127.0.0.1:{port}/output"), stream)
        .map_err(|e| e.to_string())?;
    reader.get_ref().set_read_timeout(None).map_err(io)?;
    Ok((reader, WebSocket::from_raw_socket(half, Role::Client, None)))
}

/// Starts the daemon again, when there is one to start and none of ours runs: waits 1, 2, 4 … 30 s after every start
/// that no connection followed.
struct Daemon {
    program: String,
    words: Vec<String>,
    running: Arc<AtomicBool>,
    /// Starts since the last connection.
    starts: u32,
    /// Connected now.
    up: bool,
    /// Since when there is no connection.
    alone: Instant,
    /// Not before.
    ready: Instant,
}

impl Daemon {
    /// Every word of the daemon goes with a value; its own `--port` is left out, as this output adds the one it uses.
    fn new(program: String, words: Vec<String>) -> Daemon {
        let now = Instant::now();
        let words = words
            .chunks(2)
            .filter(|pair| pair.first().map(String::as_str) != Some("--port"))
            .flatten()
            .cloned()
            .collect();
        Daemon {
            program,
            words,
            running: Arc::new(AtomicBool::new(false)),
            starts: 0,
            up: false,
            alone: now,
            ready: now,
        }
    }

    /// A connection starts the count over.
    fn connected(&mut self) {
        (self.starts, self.up, self.ready) = (0, true, Instant::now());
    }

    /// A connection that was there is lost now.
    fn lost(&mut self) {
        if self.up {
            (self.up, self.alone) = (false, Instant::now());
        }
    }

    /// One look, between two tries to connect.
    fn look(&mut self, port: u16) {
        let now = Instant::now();
        if self.running.load(Ordering::SeqCst)
            || now < self.ready
            || now.saturating_duration_since(self.alone) < GRACE
        {
            return;
        }
        let mut command = Command::new(&self.program);
        command
            .args(&self.words)
            .arg("--port")
            .arg(port.to_string())
            .stdin(Stdio::null());
        system::own_group(&mut command);
        let wait = Duration::from_secs((1u64 << self.starts.min(5)).min(30));
        self.starts = self.starts.saturating_add(1);
        self.ready = now + wait;
        match command.spawn() {
            Ok(mut child) => {
                // In one write: the new daemon writes into the same log, and `writeln!` writes in pieces.
                let line = format!("the daemon runs as process {}\n", child.id());
                let _ = std::io::stderr().write_all(line.as_bytes());
                self.running.store(true, Ordering::SeqCst);
                let running = self.running.clone();
                std::thread::spawn(move || {
                    let status = child.wait();
                    running.store(false, Ordering::SeqCst);
                    let _ = match status {
                        Ok(s) => writeln!(std::io::stderr(), "the daemon stopped: {s}"),
                        Err(e) => writeln!(std::io::stderr(), "the daemon stopped: {e}"),
                    };
                });
            }
            Err(e) => {
                let _ = writeln!(std::io::stderr(), "{}: {e}", self.program);
            }
        }
    }
}

/// Connects, for ever. Nothing about a loss is for the operator (ENG-06).
fn link(port: u16, daemon: Option<(String, Vec<String>)>, events: &Sender<Event>) {
    let mut daemon = daemon.map(|(program, words)| Daemon::new(program, words));
    loop {
        // Whatever goes wrong costs one connection and never the next one.
        let linked = AssertUnwindSafe(|| listen(port, events, &mut daemon));
        let _ = catch_unwind(linked);
        if let Some(d) = &mut daemon {
            d.lost();
        }
        if events.send(Event::Lost).is_err() {
            return;
        }
        std::thread::sleep(AGAIN);
        if let Some(d) = &mut daemon {
            d.look(port);
        }
    }
}

/// One connection, until it is lost.
fn listen(port: u16, events: &Sender<Event>, daemon: &mut Option<Daemon>) {
    let Ok((mut reader, writer)) = connect(port) else {
        return;
    };
    if let Some(d) = daemon {
        d.connected();
    }
    let mut going = events.send(Event::Linked(writer)).is_ok();
    while going {
        going = match reader.read() {
            Ok(Message::Text(text)) => {
                if is_quit(&text) {
                    let _ = writeln!(std::io::stderr(), "Quit: the output ends.");
                    std::process::exit(0);
                }
                events
                    .send(Event::Heard(text.to_string(), system::now()))
                    .is_ok()
            }
            Ok(_) => true,
            Err(_) => false,
        };
    }
}

/// The daemon's word that the output ends (ENG-05).
fn is_quit(text: &str) -> bool {
    let value: Value = serde_json::from_str(text).unwrap_or_default();
    value.get("v").and_then(Value::as_i64) == Some(1)
        && value.get("type").and_then(Value::as_str) == Some("quit")
}

/// A test picture: its key, its size and the picture, once it is drawn.
type TestPicture = (String, (u32, u32), Option<Picture>);

struct Loop {
    follow: Follow<Picture>,
    outlets: Box<dyn Outlets>,
    /// To make the readers of an output's rows and lines.
    events: Sender<Event>,
    /// The outputs made, as they were asked for, with their feeds.
    open: HashMap<String, (Output, Sender<Order>)>,
    /// The outputs that could not be made, and why.
    refused: BTreeMap<String, String>,
    /// The outputs the last scenes asked for.
    wanted: Vec<Output>,
    /// What each output was given last: its key and a picture per route; given again to a new feed.
    last: HashMap<String, (String, Vec<Option<Picture>>)>,
    jobs: Sender<(String, Scene)>,
    /// Scenes to be drawn small for the apps, and what came of them: `None` for one that could not be drawn.
    small: Sender<(String, Scene)>,
    previews: HashMap<String, Option<String>>,
    /// Test pictures to be drawn: key, scene and size.
    tests: Sender<(String, Scene, (u32, u32))>,
    /// The outputs that show their test picture: its key, its size and the picture when it is drawn.
    test: HashMap<String, TestPicture>,
    /// The displays that show their number (by identity): the handle of its window and when it ends.
    identified: HashMap<String, (u64, f64)>,
    pending: HashSet<String>,
    told: Option<String>,
    /// The `now` of every screen of the last scenes, and the id of the picture sent last on this connection.
    now: HashMap<String, String>,
    pictured: HashMap<String, String>,
    writer: Option<WebSocket<TcpStream>>,
    sent: Option<String>,
    /// When the last scenes came: the Go that the slides to be shown now belong to.
    asked: f64,
    /// A new connection that has had no scenes yet.
    fresh: bool,
    /// The rows that brought a picture, written as they come: `asked,handed,shown` (ENG-03).
    written: Option<File>,
    /// What is drawn for the apps alone, apart from everything else (LAY-08, UI-08).
    edit: Option<Sender<Apart>>,
}

impl Loop {
    fn new(
        told: Option<String>,
        outlets: Box<dyn Outlets>,
        events: Sender<Event>,
        jobs: Sender<(String, Scene)>,
        small: Sender<(String, Scene)>,
        tests: Sender<(String, Scene, (u32, u32))>,
        written: Option<File>,
    ) -> Loop {
        Loop {
            follow: Follow::new(told.clone()),
            outlets,
            events,
            open: HashMap::new(),
            refused: BTreeMap::new(),
            wanted: vec![],
            last: HashMap::new(),
            jobs,
            small,
            previews: HashMap::new(),
            tests,
            test: HashMap::new(),
            identified: HashMap::new(),
            pending: HashSet::new(),
            told,
            now: HashMap::new(),
            pictured: HashMap::new(),
            writer: None,
            sent: None,
            asked: 0.0,
            fresh: false,
            written,
            edit: None,
        }
    }

    fn run(mut self, events: Receiver<Event>) {
        // An open feed sends a row at every refresh, so the retry cannot wait for a quiet second.
        let mut tried = Instant::now();
        loop {
            self.expire(system::now());
            let next = (self.identified.values()).map(|e| e.1 - system::now());
            let wait = next.fold(RETRY.as_secs_f64(), f64::min).max(0.0);
            let todo = match events.recv_timeout(Duration::from_secs_f64(wait)) {
                Ok(event) => self.on(event),
                Err(RecvTimeoutError::Timeout) => vec![],
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if tried.elapsed() >= RETRY {
                self.retry();
                tried = Instant::now();
            }
            self.look(system::now());
            for each in todo {
                match each {
                    // The painter gone changes nothing on the screens.
                    Do::Draw(r) => drop(self.jobs.send((r.id, r.scene))),
                    Do::Show(name, key, pictures) => {
                        self.last.insert(name.clone(), (key, pictures));
                        self.resend(&name);
                    }
                }
            }
            self.tell();
            self.pictures();
        }
    }

    /// Tells the follower which outputs have their display, and gives one that is just back its picture again (OUT-12).
    fn look(&mut self, at: f64) {
        let names: Vec<String> = self.open.keys().cloned().collect();
        for name in names {
            let away = self.outlets.gone(&name).is_some();
            if self.follow.away(&name, away, at) {
                self.resend(&name);
            }
        }
    }

    fn on(&mut self, event: Event) -> Vec<Do<Picture>> {
        match event {
            Event::Linked(writer) => {
                (self.writer, self.sent) = (Some(writer), None);
                self.pictured.clear();
                self.fresh = true;
                vec![]
            }
            Event::Lost => {
                self.writer = None;
                vec![]
            }
            Event::Heard(text, at) => self.heard(&text, at),
            Event::Drawn(id, picture, lines) => self.follow.drawn(&id, picture, lines),
            Event::Small(id, png) => {
                self.pending.remove(&id);
                self.previews.insert(id, png);
                vec![]
            }
            Event::Edited { layout, id, png } => {
                if let Some(png) = png {
                    self.write(
                        json!({"v": 1, "type": "layout_picture", "layout": layout, "id": id, "png": png})
                            .to_string(),
                    );
                }
                vec![]
            }
            // Also without a picture, so that nobody waits for it (UI-08).
            Event::Slide { id, png } => {
                self.write(
                    json!({"v": 1, "type": "slide_picture", "id": id, "png": png}).to_string(),
                );
                vec![]
            }
            Event::Tested(key, picture) => {
                let found = self.test.iter_mut().find(|(_, t)| t.0 == key);
                let name = found.map(|(name, t)| {
                    t.2 = picture;
                    name.clone()
                });
                name.iter().for_each(|n| self.send_test(n));
                vec![]
            }
            Event::Row(output, row) => {
                // Before the answer that says it is on, so whoever waits for that finds the line.
                if let (Some(file), Some(_)) = (&mut self.written, &row.scene) {
                    let line = format!("{:.6},{:.6},{:.6}\n", row.asked, row.handed, row.shown);
                    if file.write_all(line.as_bytes()).is_err() {
                        self.written = None;
                    }
                }
                self.follow
                    .handed(&output, row.handed, row.scene.as_deref());
                vec![]
            }
            Event::Said(line) => {
                self.follow.trouble(system::now(), line);
                vec![]
            }
        }
    }

    /// The outputs are those of `wanted`: the ones that are gone or changed their display or size are ended, the new
    /// ones made, and an output whose routes changed is given what it shows again.
    fn sync(&mut self, wanted: Vec<Output>) {
        let find = |name: &str| wanted.iter().find(|w| w.name == name);
        let kind = |o: &Output| (o.display.clone(), o.width, o.height);
        let gone: Vec<String> = self
            .open
            .iter()
            .filter(|(name, (o, _))| find(name).is_none_or(|w| kind(w) != kind(o)))
            .map(|(name, _)| name.clone())
            .collect();
        for name in gone {
            if let Some((_, orders)) = self.open.remove(&name) {
                let _ = orders.send(Order::Stop);
            }
            self.outlets.close(&name);
        }
        self.refused.retain(|name, _| find(name).is_some());
        self.last.retain(|name, _| find(name).is_some());
        let mut moved = vec![];
        for (name, (o, _)) in &mut self.open {
            if let Some(w) = find(name).filter(|w| w.routes != o.routes) {
                *o = w.clone();
                moved.push(name.clone());
            }
        }
        // Told first: opening an output needs the displays of all the others (OUT-02).
        self.outlets.asked(&wanted);
        self.wanted = wanted;
        self.retry();
        for name in moved {
            self.resend(&name);
        }
    }

    /// Makes the outputs asked for that are not there; the reason one cannot be made is said until it can. Asks for the
    /// test pictures that waited for their display (OUT-08).
    fn retry(&mut self) {
        let mut opened = vec![];
        for o in self.wanted.clone() {
            if self.open.contains_key(&o.name) {
                continue;
            }
            let ((log, rows), (say, said)) = (channel(), channel());
            match self.outlets.open(&o, log, say) {
                Ok(orders) => {
                    let (name, e) = (o.name.clone(), self.events.clone());
                    std::thread::spawn(move || {
                        rows.iter()
                            .for_each(|r| drop(e.send(Event::Row(name.clone(), r))))
                    });
                    let e = self.events.clone();
                    std::thread::spawn(move || {
                        said.iter().for_each(|l| drop(e.send(Event::Said(l))))
                    });
                    self.refused.remove(&o.name);
                    self.open.insert(o.name.clone(), (o.clone(), orders));
                    opened.push(o.name);
                }
                Err(why) => {
                    self.refused.insert(o.name, why);
                }
            }
        }
        if !self.test.is_empty() {
            let names: Vec<String> = self.test.keys().cloned().collect();
            self.test_pictures(&names);
        }
        // After the test pictures, so a new feed is not given one made for another size.
        for name in opened {
            self.resend(&name);
        }
    }

    /// What `name` was given last, to its feed, placed by its routes. A feed that is gone changes nothing.
    fn resend(&self, name: &str) {
        let Some((o, orders)) = self.open.get(name) else {
            return;
        };
        if let Some((key, pictures)) = self.last.get(name).filter(|l| l.1.len() == o.routes.len()) {
            let _ = orders.send(Order::Routes {
                routes: o
                    .routes
                    .iter()
                    .cloned()
                    .zip(pictures.iter().cloned())
                    .collect(),
                declared: (o.width, o.height),
                asked: self.asked,
                scene: key.clone(),
            });
        }
        self.send_test(name);
    }

    /// The test picture of `name`, when it has one that is drawn, to its feed.
    fn send_test(&self, name: &str) {
        if let (Some((_, orders)), Some((_, size, Some(picture)))) =
            (self.open.get(name), self.test.get(name))
        {
            let _ = orders.send(Order::Test(Some((picture.clone(), *size))));
        }
    }

    /// The outputs in `names` show their test picture: it is asked for when it is not there and its display is, and
    /// taken away at once from the ones that are not in `names` any more (OUT-08).
    fn test_pictures(&mut self, names: &[String]) {
        let wanted = self.wanted.clone();
        let off: Vec<String> = (self.test.keys())
            .filter(|n| !names.contains(n) || !wanted.iter().any(|o| &o.name == *n))
            .cloned()
            .collect();
        for name in off {
            self.test.remove(&name);
            if let Some((_, orders)) = self.open.get(&name) {
                let _ = orders.send(Order::Test(None));
            }
        }
        let displays = self.outlets.displays();
        for o in wanted.iter().filter(|o| names.contains(&o.name)) {
            let shown = self.outlets.display(&o.name);
            let monitor = shown.and_then(|id| displays.iter().find(|m| m.display == id));
            // Without its display the size and rate are not known: only note that it is on, `retry` asks again.
            if !self.open.contains_key(&o.name)
                || self.outlets.gone(&o.name).is_some()
                || monitor.is_some_and(|m| m.width == 0 || m.height == 0)
            {
                let waiting = (String::new(), (0, 0), None);
                self.test.entry(o.name.clone()).or_insert(waiting);
                continue;
            }
            let size = match (o.width, o.height) {
                (0, _) | (_, 0) => monitor.map_or((1920, 1080), |m| (m.width, m.height)),
                declared => declared,
            };
            let rate = monitor.map(|m| m.rate).filter(|r| *r > 0.0);
            let made = self.last.get(&o.name).map(|l| &l.1);
            let routes: Vec<(String, Area)> = (o.routes.iter().enumerate())
                .map(|(i, r)| {
                    let picture = made.and_then(|m| m.get(i)).and_then(Option::as_ref);
                    let screen = Picture::screen(picture, SCREEN);
                    (r.screen.clone(), Route::of(r, screen, size, size).place)
                })
                .collect();
            let key = format!("{}|{size:?}|{rate:?}|{routes:?}", o.name);
            if self.test.get(&o.name).is_some_and(|t| t.0 == key) {
                continue;
            }
            self.test.insert(o.name.clone(), (key.clone(), size, None));
            let scene = test_scene(&o.name, size, rate, &routes);
            // The painter gone changes nothing on the screens.
            drop(self.tests.send((key, scene, size)));
        }
    }

    /// *Identify* (OUT-02): the number of a display, in the middle of it, for 5 s; asked again, it is 5 s from then.
    fn identify(&mut self, display: &str, at: f64) {
        let all = self.outlets.displays();
        let found = all.iter().enumerate().find(|(_, m)| m.display == display);
        let shown = match found {
            None => Err(format!(
                "There is no display “{display}” to show a number on."
            )),
            Some((i, m)) => match (&m.mirrors, self.identified.get_mut(display)) {
                (Some(other), _) => Err(mirror_line(&m.name, other)),
                (None, Some(on)) => {
                    on.1 = at + IDENTIFY;
                    Ok(())
                }
                (None, None) => {
                    let number = number_scene(i + 1, m);
                    let made = self.outlets.identify(display, number);
                    made.map(|handle| {
                        self.identified
                            .insert(display.into(), (handle, at + IDENTIFY));
                    })
                }
            },
        };
        if let Err(line) = shown {
            self.follow.trouble(at, line);
        }
    }

    /// Ends the numbers that have been there long enough.
    fn expire(&mut self, now: f64) {
        let over: Vec<String> = (self.identified.iter())
            .filter(|(_, e)| e.1 <= now)
            .map(|(d, _)| d.clone())
            .collect();
        for display in over {
            if let Some((handle, _)) = self.identified.remove(&display) {
                self.outlets.unidentify(handle);
            }
        }
    }

    fn heard(&mut self, text: &str, at: f64) -> Vec<Do<Picture>> {
        let value: Value = serde_json::from_str(text).unwrap_or_default();
        match (
            value.get("v").and_then(Value::as_i64),
            value.get("type").and_then(Value::as_str),
        ) {
            (Some(1), Some("scenes")) => match serde_json::from_value::<Scenes>(value) {
                Ok(scenes) => {
                    self.asked = at;
                    self.fresh = false;
                    self.preview(&scenes);
                    self.sync(wanted(&scenes, self.told.as_deref()));
                    self.test_pictures(&scenes.test);
                    return self.follow.scenes(scenes);
                }
                Err(_) => self.follow.garbled(),
            },
            // A layout being edited goes to its own painter and to no screen (LAY-08).
            (Some(1), Some("draw_layout")) => {
                let field = |k: &str| value.get(k).and_then(Value::as_str).map(str::to_owned);
                let scene = value
                    .get("scene")
                    .and_then(|v| serde_json::from_value::<Scene>(v.clone()).ok());
                match (field("layout"), field("id"), scene) {
                    (Some(layout), Some(id), Some(scene)) => {
                        if let Some(edit) = &self.edit {
                            drop(edit.send(Apart::Layout(layout, id, scene)));
                        }
                    }
                    _ => self.follow.garbled(),
                }
            }
            // Slides that are not on go the same way (UI-08).
            (Some(1), Some("draw_slides")) => {
                let slides = value
                    .get("slides")
                    .and_then(|v| serde_json::from_value::<Vec<Ready>>(v.clone()).ok());
                match slides {
                    Some(slides) => {
                        if let Some(edit) = &self.edit {
                            drop(edit.send(Apart::Slides(slides)));
                        }
                    }
                    None => self.follow.garbled(),
                }
            }
            (Some(1), Some("identify")) => match value.get("display").and_then(Value::as_str) {
                Some(display) => self.identify(display, at),
                None => self.follow.garbled(),
            },
            // The daemon's word that something was wrong is not for the operator.
            (Some(1), Some("error")) => {
                let _ = writeln!(
                    std::io::stderr(),
                    "The daemon says: {}",
                    value.get("message").unwrap_or(&Value::Null)
                );
            }
            _ => self.follow.garbled(),
        }
        vec![]
    }

    /// The whole answer, when it is not the one that was sent last. A write that fails ends the connection; the link
    /// thread notices and connects again.
    fn tell(&mut self) {
        let a = self.answer();
        let text =
            json!({"v": 1, "type": "output", "on": a.on, "ready": a.ready, "failed": a.failed,
            "displays": a.displays, "outputs": a.outputs})
            .to_string();
        if self.writer.is_some() && self.sent.as_ref() != Some(&text) && self.write(text.clone()) {
            self.sent = Some(text);
        }
    }

    /// What the follower says, with the outputs that could not be made and the state of each output (OUT-09).
    fn answer(&self) -> Answer {
        let mut answer = self.follow.answer();
        // A daemon that starts again compares this first answer with what it saved, and makes every screen black when
        // they differ (ENG-06): a cable that is out may not change it.
        if self.fresh {
            answer.on = self.follow.kept();
        }
        let mut outputs = BTreeMap::new();
        let displays = self.outlets.displays();
        for o in &self.wanted {
            let (state, why) = if let Some(why) = self.refused.get(&o.name) {
                (State::Waiting, Some(why.clone()))
            } else if let Some(d) = self
                .open
                .contains_key(&o.name)
                .then(|| self.outlets.gone(&o.name))
                .flatten()
            {
                let who = match o.name.as_str() {
                    "" => "The leading screen".to_string(),
                    name => format!("The output “{name}”"),
                };
                // A display that is there but mirrors another is not gone.
                let shown = self.outlets.display(&o.name);
                let mirror = shown
                    .and_then(|id| displays.iter().find(|m| m.display == id))
                    .and_then(|m| Some(mirror_line(&m.name, m.mirrors.as_ref()?)));
                let (state, line) = match mirror {
                    Some(line) => (State::Waiting, line),
                    None => (
                        State::Gone,
                        format!("The display “{d}” is gone. {who} waits until it is back."),
                    ),
                };
                answer.failed.push(Failed { text: line.clone() });
                (state, Some(line))
            } else if self.open.contains_key(&o.name) && self.follow.took(&o.name) {
                (State::On, None)
            } else {
                (State::Waiting, Some("Nothing is shown yet.".to_string()))
            };
            let display = self.outlets.display(&o.name).or_else(|| o.display.clone());
            outputs.insert(
                o.name.clone(),
                OutputState {
                    state,
                    display,
                    why,
                },
            );
        }
        answer.failed.extend(
            self.refused
                .values()
                .map(|text| Failed { text: text.clone() }),
        );
        answer.displays = displays;
        answer.outputs = outputs;
        answer
    }

    /// One text to the daemon. A write that fails ends the connection.
    fn write(&mut self, text: String) -> bool {
        let Some(writer) = &mut self.writer else {
            return false;
        };
        let sent = writer.send(Message::text(text)).is_ok();
        if !sent {
            let _ = writer.get_ref().shutdown(Shutdown::Both);
            self.writer = None;
        }
        sent
    }

    /// Notes the `now` of every screen and has the ones not drawn small yet drawn.
    fn preview(&mut self, scenes: &Scenes) {
        let now = scenes
            .screens
            .iter()
            .filter_map(|(name, c)| Some((name, c.now.as_ref()?)));
        let now: Vec<_> = now.filter(|(_, r)| !r.id.is_empty()).collect();
        self.now = now
            .iter()
            .map(|(n, r)| ((*n).clone(), r.id.clone()))
            .collect();
        for (_, r) in now {
            if !self.previews.contains_key(&r.id) && self.pending.insert(r.id.clone()) {
                let _ = self.small.send((r.id.clone(), r.scene.clone()));
            }
        }
    }

    /// The pictures for the apps that were not sent yet, after the answer (UI-11): for the screens with a route, what
    /// the displays have; for the others, their `now`.
    fn pictures(&mut self) {
        let followed: HashSet<&String> = self
            .wanted
            .iter()
            .flat_map(|o| &o.routes)
            .map(|r| &r.screen)
            .collect();
        let on = self.follow.kept();
        let others = self.now.iter().filter(|(n, _)| !followed.contains(n));
        let mut todo: Vec<(String, String)> = on.into_iter().collect();
        todo.extend(others.map(|(n, i)| (n.clone(), i.clone())));
        let wanted: HashSet<&String> = todo.iter().map(|t| &t.1).chain(self.now.values()).collect();
        self.previews.retain(|id, _| wanted.contains(id));
        for (screen, id) in todo {
            let Some(Some(png)) = self.previews.get(&id) else {
                continue;
            };
            if self.pictured.get(&screen) == Some(&id) {
                continue;
            }
            let text = json!({"v": 1, "type": "picture", "screen": screen, "id": id, "png": png});
            if !self.write(text.to_string()) {
                return;
            }
            self.pictured.insert(screen, id);
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing)]

    use super::*;
    use crate::display::{at, Display, Identity, Places, Spot, Wanted};

    #[test]
    fn eng_06_the_daemon_comes_back_on_the_port_of_the_output_and_its_words_do_not_grow() {
        let words = [
            "--port",
            "0",
            "--data",
            "d",
            "--output-arg",
            "--port",
            "--port",
            "7",
        ];
        let daemon = Daemon::new("d".into(), words.map(String::from).to_vec());
        assert_eq!(daemon.words, ["--data", "d", "--output-arg", "--port"]);
    }
    /// Output "B" cannot be made the first time; output "A" can, and the counts of both are shared.
    struct Twice(std::sync::Arc<std::sync::Mutex<Vec<String>>>);

    impl Outlets for Twice {
        fn open(
            &mut self,
            o: &Output,
            _: Sender<Row>,
            _: Sender<String>,
        ) -> Result<Sender<Order>, String> {
            let mut asked = self.0.lock().unwrap();
            asked.push(o.name.clone());
            match o.name.as_str() {
                "B" if asked.iter().filter(|n| *n == "B").count() == 1 => Err("not yet".into()),
                _ => Ok(channel().0),
            }
        }
        fn close(&mut self, _: &str) {}
    }

    /// "B" cannot be made; "A" and "C" can, and the display of "C" is gone. Each is on display `id-<name>`.
    struct Three;

    impl Outlets for Three {
        fn open(
            &mut self,
            o: &Output,
            _: Sender<Row>,
            _: Sender<String>,
        ) -> Result<Sender<Order>, String> {
            match o.name.as_str() {
                "B" => {
                    Err("The output “B” waits for its display “id-B”, which is not there.".into())
                }
                _ => Ok(channel().0),
            }
        }
        fn close(&mut self, _: &str) {}
        fn displays(&self) -> Vec<cmverse_core::Monitor> {
            vec![cmverse_core::Monitor {
                display: "id-A".into(),
                name: "Projector".into(),
                width: 1920,
                height: 1080,
                rate: 60.0,
                main: false,
                mirrors: None,
            }]
        }
        fn display(&self, name: &str) -> Option<String> {
            Some(format!("id-{name}"))
        }
        fn gone(&self, name: &str) -> Option<String> {
            (name == "C").then(|| "Side wall".into())
        }
    }

    /// A loop that was told outputs A, B and C, run by hand on this thread.
    fn three() -> Loop {
        let mut looping = Loop::new(
            None,
            Box::new(Three),
            channel().0,
            channel().0,
            channel().0,
            channel().0,
            None,
        );
        let route = json!([{"screen": "room", "part": null, "place": null}]);
        let output = |name: &str| json!({"name": name, "display": format!("id-{name}"), "width": 0, "height": 0, "routes": route});
        let scenes = json!({"v": 1, "type": "scenes", "leading": "room", "screens": {},
            "outputs": [output("A"), output("B"), output("C")]});
        looping.on(Event::Heard(scenes.to_string(), 0.0));
        looping
    }

    #[test]
    fn out_09_each_output_says_on_waiting_or_gone_with_its_display() {
        use cmverse_core::State;
        let mut looping = three();
        let answer = looping.answer();
        let a = answer.outputs.get("A").unwrap();
        assert_eq!(
            (a.state, a.display.as_deref()),
            (State::Waiting, Some("id-A")),
            "nothing taken yet"
        );
        assert!(a.why.is_some());
        let b = answer.outputs.get("B").unwrap();
        assert_eq!(b.state, State::Waiting);
        assert_eq!(
            b.why.as_deref(),
            Some("The output “B” waits for its display “id-B”, which is not there.")
        );
        assert_eq!(answer.outputs.get("C").unwrap().state, State::Gone);
        assert_eq!(answer.displays, Three.displays());
        // The display of A takes a picture.
        let row = Row {
            scene: Some("k".into()),
            ..Row::default()
        };
        looping.on(Event::Row("A".into(), row));
        let a = looping.answer().outputs.get("A").unwrap().clone();
        assert_eq!((a.state, a.why.as_deref()), (State::On, None));
    }

    #[test]
    fn out_04_a_display_that_is_gone_is_named_with_its_output_until_it_is_back() {
        let answer = three().answer();
        let gone = answer.outputs.get("C").unwrap();
        let why = gone.why.clone().unwrap();
        assert!(why.contains("“Side wall”") && why.contains("“C”"), "{why}");
        assert!(
            answer.failed.iter().any(|f| f.text == why),
            "{:?}",
            answer.failed
        );
        assert_eq!(
            answer
                .failed
                .iter()
                .filter(|f| f.text.contains("Side wall"))
                .count(),
            1
        );
    }

    /// Output A runs on the display "Hall", which now mirrors "Desk": its window is off, as when a display goes.
    struct Turned;

    impl Outlets for Turned {
        fn open(
            &mut self,
            _: &Output,
            _: Sender<Row>,
            _: Sender<String>,
        ) -> Result<Sender<Order>, String> {
            Ok(channel().0)
        }
        fn close(&mut self, _: &str) {}
        fn displays(&self) -> Vec<Monitor> {
            let mut hall = monitor("id-A", "Hall", (1920, 1080), 60.0);
            hall.mirrors = Some("Desk".into());
            vec![monitor("id-1", "Desk", (1512, 982), 120.0), hall]
        }
        fn display(&self, _: &str) -> Option<String> {
            Some("id-A".into())
        }
        fn gone(&self, _: &str) -> Option<String> {
            Some("Hall".into())
        }
    }

    /// FIX-16: the display is there, so it is not *Gone*; the words are the mirror's, once, and tell what to do.
    #[test]
    fn out_09_an_output_whose_display_turns_into_a_mirror_waits_with_the_mirrors_words() {
        use cmverse_core::State;
        let (a, b, c, d) = (channel().0, channel().0, channel().0, channel().0);
        let mut looping = Loop::new(None, Box::new(Turned), a, b, c, d, None);
        let route = json!([{"screen": "room", "part": null, "place": null}]);
        let scenes = json!({"v": 1, "type": "scenes", "leading": "room", "screens": {}, "outputs": [
            {"name": "A", "display": "id-A", "width": 0, "height": 0, "routes": route}]});
        looping.on(Event::Heard(scenes.to_string(), 0.0));
        let answer = looping.answer();
        let a = answer.outputs.get("A").unwrap();
        let line = mirror_line("Hall", "Desk");
        assert_eq!((a.state, a.why.as_ref()), (State::Waiting, Some(&line)));
        let failed: Vec<&String> = answer.failed.iter().map(|f| &f.text).collect();
        assert_eq!(failed, [&line]);
    }

    #[test]
    fn out_12_an_output_that_could_not_be_made_is_tried_again_while_another_one_runs() {
        let asked = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        let (events, from) = channel();
        let (jobs, small) = (channel().0, channel().0);
        let outlets = Box::new(Twice(asked.clone()));
        let looping = Loop::new(
            None,
            outlets,
            events.clone(),
            jobs,
            small,
            channel().0,
            None,
        );
        std::thread::spawn(move || looping.run(from));
        let route = json!([{"screen": "room", "part": null, "place": null}]);
        let scenes = json!({"v": 1, "type": "scenes", "leading": "room", "screens": {}, "outputs": [
            {"name": "A", "display": null, "width": 0, "height": 0, "routes": route},
            {"name": "B", "display": null, "width": 0, "height": 0, "routes": route}]});
        events.send(Event::Heard(scenes.to_string(), 0.0)).unwrap();
        // Output A hands a picture at every refresh, so the loop is never a second without news.
        let end = Instant::now() + 3 * RETRY;
        while Instant::now() < end && asked.lock().unwrap().iter().filter(|n| *n == "B").count() < 2
        {
            events.send(Event::Row("A".into(), Row::default())).unwrap();
            std::thread::sleep(Duration::from_millis(16));
        }
        assert_eq!(
            asked.lock().unwrap().iter().filter(|n| *n == "B").count(),
            2
        );
    }

    /// Outlets that write down which outputs they were told of when each one is opened.
    struct Told(Vec<String>, std::sync::Arc<std::sync::Mutex<Vec<String>>>);

    impl Outlets for Told {
        fn asked(&mut self, outputs: &[Output]) {
            self.0 = outputs.iter().map(|o| o.name.clone()).collect();
        }
        fn open(
            &mut self,
            o: &Output,
            _: Sender<Row>,
            _: Sender<String>,
        ) -> Result<Sender<Order>, String> {
            let line = format!("{}: {}", o.name, self.0.join(" "));
            self.1.lock().unwrap().push(line);
            Err("no".into())
        }
        fn close(&mut self, _: &str) {}
    }

    /// FIX-88: to tell two displays of a kind apart, whoever opens an output knows what the others have, from the first.
    #[test]
    fn out_02_every_output_is_told_before_the_first_is_opened() {
        let told = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        let outlets = Box::new(Told(vec![], told.clone()));
        let mut looping = Loop::new(
            None,
            outlets,
            channel().0,
            channel().0,
            channel().0,
            channel().0,
            None,
        );
        let output = |name: &str| Output {
            name: name.into(),
            display: None,
            width: 0,
            height: 0,
            routes: vec![],
        };
        looping.sync(vec![output("A"), output("B")]);
        assert_eq!(*told.lock().unwrap(), ["A: A B", "B: A B"]);
    }

    /// Outlets with the stage's own memory of the displays, and displays that are made up: what the stage does, without
    /// its windows.
    #[derive(Default)]
    struct Hall {
        now: Vec<Display>,
        places: Places,
        /// In the order they were opened, so the last one is in front.
        windows: Vec<Window>,
        /// The stage shows its windows anew within a second.
        again: bool,
        /// The next window that has a display cannot be made.
        fails: bool,
    }

    struct Window {
        name: String,
        spot: Spot,
        /// The display it is shown on, which is not where its spot is until the stage has shown it there.
        shown: Option<String>,
    }

    /// A display of one kind, all without a number: only what the system calls it tells it from the others. "Mac" is of
    /// another kind, as the screen of a laptop is.
    fn twin(system: &str) -> Display {
        Display {
            id: Identity {
                vendor: if system == "Mac" { 9 } else { 1 },
                model: 2,
                serial: 0,
                system: system.into(),
            },
            name: "Twin".into(),
            width: 1920,
            height: 1080,
            rate: 60.0,
            main: false,
            mirrors: None,
            handle: 0,
        }
    }

    impl Hall {
        /// The displays there are from now on, by what the system calls them.
        fn plug(&mut self, systems: &[&str]) {
            self.now = systems.iter().map(|s| twin(s)).collect();
            self.changed();
        }

        /// As the stage does at every look at the displays.
        fn look(&mut self) {
            let spots = self.windows.iter_mut().map(|w| &mut w.spot);
            self.again |= self.places.look(&mut self.now, spots);
        }

        /// As `screens_changed`: every window is shown on its display.
        fn changed(&mut self) {
            self.look();
            self.again = false;
            for w in &mut self.windows {
                w.shown = at(&w.spot, &self.now).map(|i| self.now[i].id.system.clone());
            }
        }

        /// A second goes by.
        fn second(&mut self) {
            if self.again {
                self.changed();
            }
        }

        /// The display that the window of `name` is shown on; none without a window, or when its display is gone.
        fn on(&self, name: &str) -> Option<String> {
            self.windows.iter().find(|w| w.name == name)?.shown.clone()
        }

        /// The output whose picture is seen on a display.
        fn seen_on(&self, system: &str) -> Option<String> {
            let mut front = self.windows.iter().rev();
            let window = front.find(|w| w.shown.as_deref() == Some(system))?;
            Some(window.name.clone())
        }

        /// *Identify* on a display, and its 5 s are over.
        fn identify(&mut self, system: &str) {
            self.look();
            let _ = self.places.spot(&twin(system), None);
        }
    }

    impl Outlets for std::sync::Arc<std::sync::Mutex<Hall>> {
        fn asked(&mut self, outputs: &[Output]) {
            let displays = outputs
                .iter()
                .filter_map(|o| o.display.as_ref()?.parse().ok());
            self.lock().unwrap().places.asked(displays.collect());
        }
        fn open(
            &mut self,
            o: &Output,
            _: Sender<Row>,
            _: Sender<String>,
        ) -> Result<Sender<Order>, String> {
            let hall = &mut *self.lock().unwrap();
            let wanted = Wanted {
                name: o.name.clone(),
                display: o.display.clone(),
                ..Wanted::default()
            };
            hall.look();
            let others = hall.windows.iter().map(|w| &w.spot);
            let (at, _, spot) = hall.places.open(&hall.now, &wanted, others)?;
            if std::mem::take(&mut hall.fails) {
                return Err("The system has no screen for it.".into());
            }
            hall.windows.push(Window {
                name: o.name.clone(),
                spot,
                shown: Some(hall.now[at].id.system.clone()),
            });
            Ok(channel().0)
        }
        fn close(&mut self, name: &str) {
            let hall = &mut *self.lock().unwrap();
            if let Some(at) = hall.windows.iter().position(|w| w.name == name) {
                let spot = hall.windows.remove(at).spot;
                hall.places
                    .close(spot, hall.windows[at..].iter().map(|w| &w.spot));
            }
        }
    }

    type Shared = std::sync::Arc<std::sync::Mutex<Hall>>;

    /// A loop in a hall with these displays at the start.
    fn hall(systems: &[&str]) -> (Loop, Shared) {
        let hall = Shared::default();
        {
            let mut h = hall.lock().unwrap();
            let at_start: Vec<Display> = systems.iter().map(|s| twin(s)).collect();
            h.places = Places::new(&at_start);
            h.plug(systems);
        }
        let (a, b, c, d) = (channel().0, channel().0, channel().0, channel().0);
        let looping = Loop::new(None, Box::new(hall.clone()), a, b, c, d, None);
        (looping, hall)
    }

    /// An output on the display that the system called `system` when the operator chose it.
    fn output_on(name: &str, system: &str, width: u32) -> Output {
        Output {
            name: name.into(),
            display: Some(twin(system).id.to_string()),
            width,
            height: 1080,
            routes: vec![],
        }
    }

    /// FIX-91: two of a kind, B out since the start, and A back on another cable. What the operator changes of an output
    /// that is not its display leaves it on the display it is on, however often, also while a cable is out.
    #[test]
    fn out_02_an_edit_of_an_output_does_not_lose_the_display_it_is_on() {
        let (mut looping, hall) = hall(&["A"]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        let right = || output_on("Right", "B", 1920);
        looping.sync(vec![output_on("Left", "A", 1920), right()]);
        assert_eq!((on("Left").as_deref(), on("Right")), (Some("A"), None));
        hall.lock().unwrap().plug(&[]);
        hall.lock().unwrap().plug(&["C"]);
        assert_eq!(on("Left").as_deref(), Some("C"));
        // Its name, and its size.
        looping.sync(vec![output_on("Wall", "A", 1920), right()]);
        assert_eq!(on("Wall").as_deref(), Some("C"), "a new name");
        looping.sync(vec![output_on("Wall", "A", 1280), right()]);
        assert_eq!(on("Wall").as_deref(), Some("C"), "a new size");
        // Made, but the system had no window for it at the first try.
        hall.lock().unwrap().fails = true;
        looping.sync(vec![output_on("Wall", "A", 1920), right()]);
        assert_eq!(on("Wall"), None, "no window yet");
        looping.retry();
        assert_eq!(on("Wall").as_deref(), Some("C"), "at the second try");
        // Its name while its cable is out: it comes back on a third port.
        hall.lock().unwrap().plug(&[]);
        looping.sync(vec![output_on("Hall", "A", 1280), right()]);
        assert_eq!(on("Hall"), None);
        hall.lock().unwrap().plug(&["D"]);
        looping.retry();
        assert_eq!(on("Hall").as_deref(), Some("D"), "renamed while it was out");
        // A second display comes, on the cable the first was chosen on: the first keeps its picture (FIX-97), and the new
        // one is the other output's.
        hall.lock().unwrap().plug(&["D", "A"]);
        looping.retry();
        assert_eq!(on("Hall").as_deref(), Some("D"));
        assert_eq!(on("Right").as_deref(), Some("A"));
    }

    /// FIX-91: the same for an output that was put on the only one of its kind at the start, though the system called that
    /// something else by then: its own identity was never seen.
    #[test]
    fn out_02_an_edit_keeps_an_output_on_a_display_that_was_on_another_cable_since_the_start() {
        let (mut looping, hall) = hall(&["C"]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        looping.sync(vec![output_on("Left", "A", 1920)]);
        assert_eq!(on("Left").as_deref(), Some("C"));
        hall.lock().unwrap().plug(&["C", "B"]);
        let right = || output_on("Right", "B", 1920);
        looping.sync(vec![output_on("Left", "A", 1920), right()]);
        assert_eq!(on("Right").as_deref(), Some("B"));
        hall.lock().unwrap().plug(&["C"]);
        looping.sync(vec![output_on("Wall", "A", 1920), right()]);
        assert_eq!(on("Wall").as_deref(), Some("C"));
        assert_eq!(on("Right"), None, "gone, not on the twin");
    }

    /// FIX-91: what an edit remembers ends with the output: one made later on that display goes where the operator put it.
    #[test]
    fn out_02_a_removed_output_leaves_nothing_behind_for_the_next_one() {
        let (mut looping, hall) = hall(&["A"]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        looping.sync(vec![output_on("Left", "A", 1920)]);
        hall.lock().unwrap().plug(&["C"]);
        assert_eq!(on("Left").as_deref(), Some("C"));
        looping.sync(vec![output_on("Other", "C", 1920)]);
        assert_eq!((on("Left"), on("Other").as_deref()), (None, Some("C")));
        hall.lock().unwrap().plug(&["C", "A"]);
        looping.sync(vec![
            output_on("Other", "C", 1920),
            output_on("New", "A", 1920),
        ]);
        assert_eq!(on("Other").as_deref(), Some("C"));
        assert_eq!(on("New").as_deref(), Some("A"));
    }

    /// FIX-90: two of a kind, B out since the start. A is pulled out and B plugged in: that is the display the other
    /// output waits for, so A's output does not go there, whether its window or the other output hears of it first.
    #[test]
    fn out_04_an_output_does_not_go_on_the_display_that_another_one_waits_for() {
        for asks_first in [false, true] {
            let (mut looping, hall) = hall(&["A"]);
            let on = |name: &str| hall.lock().unwrap().on(name);
            looping.sync(vec![
                output_on("Left", "A", 1920),
                output_on("Right", "B", 1920),
            ]);
            assert_eq!((on("Left").as_deref(), on("Right")), (Some("A"), None));
            if asks_first {
                hall.lock().unwrap().now = vec![twin("B")];
                looping.retry();
            }
            hall.lock().unwrap().plug(&["B"]);
            assert_eq!(on("Left"), None, "asked first: {asks_first}");
            looping.retry();
            assert_eq!((on("Left"), on("Right").as_deref()), (None, Some("B")));
            // Its own is back, on another cable: the only one left over.
            hall.lock().unwrap().plug(&["B", "C"]);
            assert_eq!(on("Left").as_deref(), Some("C"));
            assert_eq!(on("Right").as_deref(), Some("B"));
        }
    }

    /// FIX-90: the display that an output waits for may be the one it is on, back on the cable it was chosen on: its
    /// window goes on there, whatever cable it was on when the program started.
    #[test]
    fn out_04_an_output_goes_on_when_its_display_is_back_on_the_cable_it_was_chosen_on() {
        let (mut looping, hall) = hall(&["C"]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        looping.sync(vec![output_on("Left", "A", 1920)]);
        assert_eq!(on("Left").as_deref(), Some("C"));
        // Another output waits for a twin that never comes: that changes nothing for this one.
        looping.sync(vec![
            output_on("Left", "A", 1920),
            output_on("Right", "B", 1920),
        ]);
        hall.lock().unwrap().plug(&[]);
        assert_eq!(on("Left"), None);
        hall.lock().unwrap().plug(&["A"]);
        assert_eq!(on("Left").as_deref(), Some("A"));
        // The first one comes beside it: it stays where it is.
        hall.lock().unwrap().plug(&["A", "C"]);
        assert_eq!(on("Left").as_deref(), Some("A"));
    }

    /// FIX-90: the page offers a display that came on another cable, though an output is on it. One made there comes over
    /// the first, which keeps its place: when the new one is removed the display is not left empty.
    #[test]
    fn out_04_an_output_made_on_the_display_of_another_does_not_take_it_away() {
        let (mut looping, hall) = hall(&["A"]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        let left = || output_on("Left", "A", 1920);
        looping.sync(vec![left()]);
        hall.lock().unwrap().plug(&["C"]);
        looping.sync(vec![left(), output_on("New", "C", 1920)]);
        hall.lock().unwrap().plug(&["C"]);
        assert_eq!(on("New").as_deref(), Some("C"));
        looping.sync(vec![left()]);
        hall.lock().unwrap().plug(&["C"]);
        assert_eq!(on("Left").as_deref(), Some("C"));
    }

    /// FIX-94: one output and one display. Whatever cable it is put on, however often, its window goes along, also when it
    /// was on another cable than it was chosen on at the start.
    #[test]
    fn out_04_an_output_follows_its_display_over_every_cable() {
        for start in ["A", "C"] {
            let (mut looping, hall) = hall(&[start]);
            let on = |name: &str| hall.lock().unwrap().on(name);
            looping.sync(vec![output_on("Left", "A", 1920)]);
            for system in ["A", "C", "D", "A", "D", "C", "A", "A", "C"] {
                hall.lock().unwrap().plug(&[]);
                assert_eq!(on("Left"), None);
                hall.lock().unwrap().plug(&[system]);
                assert_eq!(on("Left").as_deref(), Some(system), "from {start}");
            }
        }
    }

    /// FIX-93: two of a kind, each with an output. One is on another cable, and stays on when the other is pulled out.
    #[test]
    fn out_04_a_display_on_another_cable_stays_on_when_its_twin_is_pulled_out() {
        let (mut looping, hall) = hall(&["A", "B"]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        looping.sync(vec![
            output_on("Left", "A", 1920),
            output_on("Right", "B", 1920),
        ]);
        hall.lock().unwrap().plug(&["B"]);
        hall.lock().unwrap().plug(&["B", "C"]);
        assert_eq!(on("Left").as_deref(), Some("C"));
        hall.lock().unwrap().plug(&["C"]);
        assert_eq!((on("Left").as_deref(), on("Right")), (Some("C"), None));
        // The other one comes on the cable that the first one had: each display has a picture.
        hall.lock().unwrap().plug(&["C", "A"]);
        let both = [on("Left"), on("Right")];
        assert!(both.contains(&Some("A".into())), "{both:?}");
        assert!(both.contains(&Some("C".into())), "{both:?}");
    }

    /// FIX-95: an output is on another cable, and the operator made a second one on that very display. The first one with
    /// a new name waits: it does not come over the second one's picture. It is back when the second one is removed.
    #[test]
    fn out_02_an_edited_output_does_not_come_over_the_output_made_on_its_display() {
        let (mut looping, hall) = hall(&["A"]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        let new = || output_on("New", "C", 1920);
        looping.sync(vec![output_on("Left", "A", 1920)]);
        hall.lock().unwrap().plug(&["C"]);
        looping.sync(vec![output_on("Left", "A", 1920), new()]);
        looping.sync(vec![output_on("Wall", "A", 1920), new()]);
        assert_eq!((on("Wall"), on("New").as_deref()), (None, Some("C")));
        let why = looping.refused.get("Wall").unwrap();
        assert!(why.contains("“Wall” waits for its display “Twin”"), "{why}");
        // On a third cable, under a name that nobody asks for, it is still the second one's.
        hall.lock().unwrap().plug(&["D"]);
        looping.retry();
        assert_eq!((on("Wall"), on("New").as_deref()), (None, Some("D")));
        looping.sync(vec![output_on("Wall", "A", 1920)]);
        assert_eq!(on("Wall").as_deref(), Some("D"));
    }

    /// FIX-95: the one in front stays there with a new name, also when its display is on yet another cable by then.
    #[test]
    fn out_02_an_edited_output_that_was_in_front_stays_in_front() {
        let (mut looping, hall) = hall(&["A"]);
        let left = || output_on("Left", "A", 1920);
        looping.sync(vec![left()]);
        hall.lock().unwrap().plug(&["C"]);
        looping.sync(vec![left(), output_on("New", "C", 1920)]);
        hall.lock().unwrap().plug(&["D"]);
        looping.sync(vec![left(), output_on("Newer", "C", 1920)]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        assert_eq!(on("Left").as_deref(), Some("D"));
        assert_eq!(on("Newer").as_deref(), Some("D"));
        assert_eq!(hall.lock().unwrap().windows.last().unwrap().name, "Newer");
    }

    /// FIX-93: a display that is new to the program and that the operator chose is not one more of its kind for ever:
    /// its output goes along to the next cable, though two others were seen before.
    #[test]
    fn out_04_an_output_chosen_anew_follows_its_display_too() {
        let (mut looping, hall) = hall(&["A", "B"]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        let two = |a: &str, b: &str| vec![output_on("Left", a, 1920), output_on("Right", b, 1920)];
        looping.sync(two("A", "B"));
        hall.lock().unwrap().plug(&[]);
        hall.lock().unwrap().plug(&["C", "D"]);
        assert_eq!((on("Left"), on("Right")), (None, None), "nobody guesses");
        looping.sync(two("C", "D"));
        hall.lock().unwrap().plug(&["D"]);
        hall.lock().unwrap().plug(&["D", "E"]);
        assert_eq!(on("Left").as_deref(), Some("E"));
        assert_eq!(on("Right").as_deref(), Some("D"));
    }

    /// Numbers that look random and are the same at every run.
    struct Dice(u64);

    impl Dice {
        fn throw(&mut self, sides: usize) -> usize {
            self.0 = (self.0.wrapping_mul(6364136223846793005)).wrapping_add(1442695040888963407);
            (self.0 >> 33) as usize % sides
        }
        /// A cable that is free, of the five there are.
        fn cable(&mut self, used: &[Option<&'static str>]) -> Option<&'static str> {
            let all = ["A", "B", "C", "D", "E"];
            let free: Vec<_> = all.iter().filter(|c| !used.contains(&Some(**c))).collect();
            Some(free[self.throw(free.len())])
        }
    }

    /// FIX-93, FIX-94: any row of cables, names and second outputs. The only display there is has a picture whenever it is
    /// there, and an output that is alone is always on it.
    #[test]
    fn out_04_one_display_always_has_its_picture_whatever_is_done() {
        for seed in 0..400 {
            let mut dice = Dice(seed);
            let mut cable = dice.cable(&[]);
            let (mut looping, hall) = hall(&[cable.unwrap()]);
            let (mut name, mut new) = ("Left".to_string(), None);
            let mut done = vec![format!("start {cable:?}")];
            looping.sync(vec![output_on("Left", "A", 1920)]);
            for step in 0..40 {
                match dice.throw(6) {
                    0 | 1 => cable = None,
                    2 | 3 => cable = dice.cable(&[cable]),
                    4 => name = format!("Left {step}"),
                    // The app offers a display that no output asks for.
                    _ => new = new.xor(cable.filter(|c| new.is_some() || *c != "A")),
                }
                done.push(format!("{cable:?} {name} {new:?}"));
                hall.lock().unwrap().plug(cable.as_slice());
                let mut outputs = vec![output_on(&name, "A", 1920)];
                outputs.extend(new.map(|c| output_on("New", c, 1920)));
                looping.sync(outputs);
                let on = |name: &str| hall.lock().unwrap().on(name);
                let (left, other) = (on(&name), on("New"));
                let there = cable.map(String::from);
                assert!(
                    left == there || (new.is_some() && other == there),
                    "{done:#?}"
                );
            }
        }
    }

    /// Two outputs, each with a display of its own to wait for, and never two displays at once: whether the one that comes
    /// on a cable nobody asks for is the first or the second is not known, so neither output takes it.
    #[test]
    fn out_02_a_display_that_may_be_either_of_two_is_not_guessed() {
        let (mut looping, hall) = hall(&["A"]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        looping.sync(vec![
            output_on("Left", "A", 1920),
            output_on("Right", "B", 1920),
        ]);
        hall.lock().unwrap().plug(&["B"]);
        looping.retry();
        assert_eq!((on("Left"), on("Right").as_deref()), (None, Some("B")));
        hall.lock().unwrap().plug(&["C"]);
        looping.retry();
        assert_eq!((on("Left"), on("Right")), (None, None));
        // Back on a cable that is known: at once.
        hall.lock().unwrap().plug(&["C", "B"]);
        assert_eq!(on("Left").as_deref(), Some("C"));
        assert_eq!(on("Right").as_deref(), Some("B"));
    }

    /// FIX-97: the output was chosen on A and is on another cable. A twin plugged into A does not take its picture away,
    /// nor when it is pulled out, nor when the cable of the output's own display is out while the twin is there.
    #[test]
    fn out_04_a_twin_on_the_cable_an_output_was_chosen_on_does_not_take_its_picture() {
        let (mut looping, hall) = hall(&["C"]);
        looping.sync(vec![output_on("Left", "A", 1920)]);
        let rows = [
            (&["C", "A"][..], Some("C")),
            (&["C"], Some("C")),
            (&["C", "A"], Some("C")),
            // Its own cable: the twin that stood beside it is another display, whatever it is called.
            (&["A"], None),
            (&["A", "C"], Some("C")),
            (&["A"], None),
            (&["A", "D"], Some("D")),
            // The twin is put away, and the display goes from port to port as before.
            (&["D"], Some("D")),
            (&["E"], Some("E")),
            (&[], None),
            // It, or the twin that is back: not known, so not guessed (OUT-02, FIX-101).
            (&["A"], None),
            (&["E"], Some("E")),
        ];
        for (now, on) in rows {
            hall.lock().unwrap().plug(now);
            looping.retry();
            hall.lock().unwrap().second();
            assert_eq!(hall.lock().unwrap().on("Left").as_deref(), on, "{now:?}");
        }
    }

    /// FIX-97: the same with a second output: its display goes to the cable the first was chosen on. Neither picture goes to
    /// the display that nobody touched.
    #[test]
    fn out_04_a_display_goes_with_its_output_to_the_cable_another_was_chosen_on() {
        let (mut looping, hall) = hall(&["C", "B"]);
        let two = |left: &str| vec![output_on(left, "A", 1920), output_on("Right", "B", 1920)];
        let on = |name: &str| hall.lock().unwrap().on(name);
        looping.sync(two("Left"));
        assert_eq!(
            (on("Left").as_deref(), on("Right").as_deref()),
            (Some("C"), Some("B"))
        );
        for now in [&["C"][..], &["C", "A"]] {
            hall.lock().unwrap().plug(now);
            looping.retry();
            assert_eq!(on("Left").as_deref(), Some("C"), "{now:?}");
        }
        assert_eq!(on("Right").as_deref(), Some("A"));
        // The first one's cable is out: it does not come over the second, also not with a new name.
        hall.lock().unwrap().plug(&["A"]);
        assert_eq!((on("Left"), on("Right").as_deref()), (None, Some("A")));
        looping.sync(two("Wall"));
        looping.retry();
        assert_eq!((on("Wall"), on("Right").as_deref()), (None, Some("A")));
        hall.lock().unwrap().plug(&["A", "C"]);
        looping.retry();
        assert_eq!(
            (on("Wall").as_deref(), on("Right").as_deref()),
            (Some("C"), Some("A"))
        );
    }

    /// FIX-97: a second display that nobody has an output for shows none when the first is pulled out, also not when the
    /// output gets a new name meanwhile.
    #[test]
    fn out_04_a_picture_does_not_go_to_a_twin_that_stands_beside_its_display() {
        for start in [&["A"][..], &["A", "B"]] {
            let (mut looping, hall) = hall(start);
            let on = |name: &str| hall.lock().unwrap().on(name);
            looping.sync(vec![output_on("Left", "A", 1920)]);
            hall.lock().unwrap().plug(&["A", "B"]);
            hall.lock().unwrap().plug(&["B"]);
            assert_eq!(on("Left"), None, "{start:?}");
            looping.sync(vec![output_on("Wall", "A", 1920)]);
            looping.retry();
            assert_eq!(on("Wall"), None, "{start:?}");
            hall.lock().unwrap().plug(&["B", "C"]);
            looping.retry();
            assert_eq!(on("Wall").as_deref(), Some("C"), "{start:?}");
        }
    }

    /// FIX-97: the displays go to sleep and come back one by one, the one without an output first. It was there before, so
    /// it is known: the picture waits for its own display, whichever cable that is on.
    #[test]
    fn out_04_a_twin_that_wakes_first_does_not_get_the_picture() {
        let (mut looping, hall) = hall(&["A"]);
        let on = || hall.lock().unwrap().on("Left");
        looping.sync(vec![output_on("Left", "A", 1920)]);
        hall.lock().unwrap().plug(&["A", "B"]);
        for own in ["A", "C", "D", "C", "A"] {
            hall.lock().unwrap().plug(&["B"]);
            hall.lock().unwrap().plug(&["B", own]);
            assert_eq!(on().as_deref(), Some(own));
            hall.lock().unwrap().plug(&[]);
            hall.lock().unwrap().plug(&["B"]);
            assert_eq!(on(), None, "own display on {own}");
            hall.lock().unwrap().plug(&["B", own]);
            assert_eq!(on().as_deref(), Some(own));
        }
    }

    /// FIX-101: the output was chosen on A, its display is on C now, and a twin stands on A. They go to sleep, at once or one
    /// by one, with or without a screen that stays on, and the twin wakes first: it gets no picture, and C has its own back.
    #[test]
    fn out_04_a_twin_that_wakes_first_on_the_cable_an_output_was_chosen_on_does_not_get_the_picture(
    ) {
        for mac in [&[][..], &["Mac"]] {
            for asleep in [&[&[][..]][..], &[&["C"], &[]], &[&["A"], &[]]] {
                let start = [mac, &["C"]].concat();
                let (mut looping, hall) = hall(&start);
                looping.sync(vec![output_on("Left", "A", 1920)]);
                let mut plug = |now: &[&str]| {
                    hall.lock().unwrap().plug(&[mac, now].concat());
                    looping.retry();
                    hall.lock().unwrap().second();
                    let on = hall.lock().unwrap().on("Left");
                    on
                };
                assert_eq!(plug(&["C", "A"]).as_deref(), Some("C"));
                for now in asleep {
                    plug(now);
                }
                assert_eq!(plug(&["A"]), None, "{mac:?} {asleep:?}");
                assert_eq!(
                    plug(&["A", "C"]).as_deref(),
                    Some("C"),
                    "{mac:?} {asleep:?}"
                );
                assert_eq!(plug(&["C"]).as_deref(), Some("C"), "{mac:?} {asleep:?}");
            }
        }
    }

    /// FIX-97: a second output is made over the first and removed again. A twin stands beside it on the cable the first was
    /// chosen on: the first is not sent there, so its own display has its picture back.
    #[test]
    fn out_04_an_output_that_is_covered_keeps_its_display_while_a_twin_stands_beside_it() {
        let (mut looping, hall) = hall(&["C"]);
        let left = || output_on("Left", "A", 1920);
        let new = || output_on("New", "C", 1920);
        let seen_on = |system: &str| hall.lock().unwrap().seen_on(system);
        looping.sync(vec![left()]);
        assert_eq!(seen_on("C").as_deref(), Some("Left"));
        hall.lock().unwrap().plug(&["C", "A"]);
        looping.sync(vec![left(), new()]);
        hall.lock().unwrap().plug(&["C", "A"]);
        assert_eq!((seen_on("C").as_deref(), seen_on("A")), (Some("New"), None));
        looping.sync(vec![left()]);
        hall.lock().unwrap().plug(&["C", "A"]);
        assert_eq!(
            (seen_on("C").as_deref(), seen_on("A")),
            (Some("Left"), None)
        );
        // Also when it comes back while the first is covered (FIX-101).
        hall.lock().unwrap().plug(&["C"]);
        looping.sync(vec![left(), new()]);
        hall.lock().unwrap().plug(&["C", "A"]);
        assert_eq!((seen_on("C").as_deref(), seen_on("A")), (Some("New"), None));
    }

    /// FIX-101: the display that stood on the cable of the second output was the first one's, and went back to its own cable:
    /// what comes on the free one goes to the second at once, as before.
    #[test]
    fn out_04_a_cable_another_display_has_left_is_its_outputs_again() {
        let (mut looping, hall) = hall(&["A", "C"]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        looping.sync(vec![
            output_on("Left", "A", 1920),
            output_on("Right", "B", 1920),
        ]);
        hall.lock().unwrap().plug(&["B", "C"]);
        assert_eq!(
            (on("Left").as_deref(), on("Right").as_deref()),
            (Some("B"), Some("C"))
        );
        hall.lock().unwrap().plug(&[]);
        hall.lock().unwrap().plug(&["A"]);
        assert_eq!((on("Left").as_deref(), on("Right")), (Some("A"), None));
        hall.lock().unwrap().plug(&["B"]);
        assert_eq!((on("Left"), on("Right").as_deref()), (None, Some("B")));
    }

    /// The same, but nothing ever stood on the cable the first was chosen on: the display that comes there is its own.
    #[test]
    fn out_04_an_output_that_is_covered_goes_to_the_display_that_comes_where_it_was_chosen() {
        let (mut looping, hall) = hall(&["C"]);
        let new = output_on("New", "C", 1920);
        let left = || output_on("Left", "A", 1920);
        looping.sync(vec![left()]);
        looping.sync(vec![left(), new]);
        assert_eq!(hall.lock().unwrap().seen_on("C").as_deref(), Some("New"));
        hall.lock().unwrap().plug(&["C", "A"]);
        assert_eq!(hall.lock().unwrap().seen_on("C").as_deref(), Some("New"));
        assert_eq!(hall.lock().unwrap().seen_on("A").as_deref(), Some("Left"));
    }

    /// FIX-98: two of a kind on other cables, and one output. *Identify* is how the operator finds out which is which: it
    /// decides nothing.
    #[test]
    fn out_02_identify_does_not_make_an_output_guess() {
        for shown in ["C", "D"] {
            let (mut looping, hall) = hall(&["A", "B"]);
            looping.sync(vec![output_on("Left", "A", 1920)]);
            hall.lock().unwrap().plug(&[]);
            hall.lock().unwrap().plug(&["C", "D"]);
            assert_eq!(hall.lock().unwrap().on("Left"), None);
            hall.lock().unwrap().identify(shown);
            hall.lock().unwrap().plug(&["C", "D"]);
            assert_eq!(hall.lock().unwrap().on("Left"), None, "after {shown}");
        }
    }

    /// FIX-99: both displays are back on other cables. The operator says which is the one, and so the other is known too:
    /// its window is shown there within a second, not at some later change of the displays.
    #[test]
    fn out_04_a_window_that_got_its_display_by_what_was_done_to_another_is_shown_there() {
        let (mut looping, hall) = hall(&["A", "B"]);
        let on = |name: &str| hall.lock().unwrap().on(name);
        let two = |right: &str| {
            vec![
                output_on("Left", "A", 1920),
                output_on("Right", right, 1920),
            ]
        };
        looping.sync(two("B"));
        hall.lock().unwrap().plug(&[]);
        hall.lock().unwrap().plug(&["C", "D"]);
        assert_eq!((on("Left"), on("Right")), (None, None));
        looping.sync(two("C"));
        looping.retry();
        hall.lock().unwrap().second();
        assert_eq!(
            (on("Left").as_deref(), on("Right").as_deref()),
            (Some("D"), Some("C"))
        );
    }

    /// FIX-93 to FIX-99: two displays of one kind, on any cable at the start or not there yet, for two outputs, for one, and
    /// with a third made over another. Whatever is done: a display that is not touched keeps the very picture it has, a
    /// cable out and in again changes nothing, and *Identify* decides nothing.
    #[test]
    fn out_04_what_is_not_touched_keeps_its_picture_whatever_is_done() {
        for seed in 0..1200 {
            let mut dice = Dice(seed);
            let one = dice.cable(&[]);
            let mut cables = [one, dice.cable(&[one])];
            if dice.throw(4) == 0 {
                cables[1] = None;
            }
            let start: Vec<&str> = cables.iter().flatten().copied().collect();
            // The second hall gets the same, and *Identify* besides.
            let mut rooms = [hall(&start), hall(&start)];
            let mut pair = dice.throw(3) > 0;
            let (mut left, mut right) = ("Left".to_string(), "Right".to_string());
            // Whether the operator made the second output, over the first or not.
            let (mut new, mut made) = (None, false);
            let mut done = vec![format!("start {start:?}, pair {pair}")];
            for step in 0..40 {
                let was = cables;
                // The display that is touched, and whether the third output is.
                let (mut touched, mut third, mut fails) = (None, false, false);
                match dice.throw(if step == 0 { 1 } else { 10 }) {
                    0 if step == 0 => {}
                    // All to sleep, at once or one by one, and awake one by one, in any order (FIX-101). Meanwhile no
                    // output is on another display than it was.
                    9 => {
                        let there: Vec<&str> = cables.iter().flatten().copied().collect();
                        let mut rows = vec![vec![]];
                        if let [a, b] = there[..] {
                            let mut one = || vec![[a, b][dice.throw(2)]];
                            rows = vec![one(), vec![], one()];
                            if dice.throw(2) == 0 {
                                rows.remove(0);
                            }
                        }
                        if dice.throw(2) == 0 {
                            rows.iter_mut().for_each(|r| r.push("Mac"));
                        }
                        done.push(format!("sleep {rows:?}"));
                        for (looping, hall) in &mut rooms {
                            let had: Vec<_> = {
                                let h = hall.lock().unwrap();
                                let its = |w: &Window| (w.name.clone(), w.shown.clone());
                                h.windows.iter().map(its).collect()
                            };
                            for row in &rows {
                                hall.lock().unwrap().plug(row);
                                looping.retry();
                                hall.lock().unwrap().second();
                                for w in &hall.lock().unwrap().windows {
                                    // An output that waited may get a display (FIX-102).
                                    let had = had.iter().find(|h| h.0 == w.name);
                                    let had = had.and_then(|h| h.1.as_ref());
                                    assert!(
                                        had.is_none()
                                            || w.shown.is_none()
                                            || had == w.shown.as_ref(),
                                        "{} {had:?} {:?} {seed} {done:#?}",
                                        w.name,
                                        w.shown
                                    );
                                }
                            }
                        }
                    }
                    // Out, in on any cable, or out and in again on the same.
                    0..=3 => {
                        let i = dice.throw(2);
                        if dice.throw(3) > 0 {
                            touched = Some(i);
                            cables[i] = if dice.throw(2) == 0 {
                                None
                            } else {
                                dice.cable(&cables)
                            };
                        } else if cables[i].is_some() {
                            for (_, hall) in &rooms {
                                let rest: Vec<&str> = cables[1 - i].into_iter().collect();
                                hall.lock().unwrap().plug(&rest);
                            }
                            done.push(format!("{:?} out and in", cables[i]));
                        }
                    }
                    4 => left = format!("Left {step}"),
                    5 => right = format!("Right {step}"),
                    // The app offers a display that no output asks for.
                    6 => {
                        third = true;
                        let free = cables.iter().flatten().copied();
                        let mut free = free.filter(|c| *c != "A" && (!pair || *c != "B"));
                        new = if new.is_some() { None } else { free.next() };
                    }
                    // The second output is removed, or made on the display that was B.
                    7 if new != Some("B") => (pair, third, made) = (!pair, true, true),
                    _ => {}
                }
                if touched.is_none() && !third {
                    fails = dice.throw(4) == 0;
                }
                done.push(format!(
                    "{cables:?} {left} {right} {pair} {new:?} fails {fails}"
                ));
                let there: Vec<&str> = cables.iter().flatten().copied().collect();
                let mut after = vec![];
                for (n, (looping, hall)) in rooms.iter_mut().enumerate() {
                    let picture = |system: &str| {
                        let name = hall.lock().unwrap().seen_on(system);
                        // Without the number of a new name.
                        name.map(|n| n.split(' ').next().unwrap().to_string())
                    };
                    let before: Vec<_> = was.iter().map(|c| c.and_then(picture)).collect();
                    hall.lock().unwrap().plug(&there);
                    if n == 1 && !there.is_empty() {
                        hall.lock().unwrap().identify(there[step % there.len()]);
                    }
                    let mut outputs = vec![output_on(&left, "A", 1920)];
                    outputs.extend(pair.then(|| output_on(&right, "B", 1920)));
                    outputs.extend(new.map(|c| output_on("New", c, 1920)));
                    hall.lock().unwrap().fails = fails;
                    looping.sync(outputs);
                    looping.retry();
                    hall.lock().unwrap().second();
                    let now: Vec<_> = cables.iter().map(|c| c.and_then(picture)).collect();
                    for i in (0..2).filter(|i| touched != Some(*i)) {
                        let kept = before[i].is_none() || before[i] == now[i];
                        // Only what an output that is made or removed covers, or gives free, may change with it.
                        let its = [&before[i], &now[i]].into_iter().flatten();
                        let its = its.into_iter().any(|n| n != "Left");
                        assert!(
                            kept || (third && its),
                            "{before:?} {now:?} {seed} {done:#?}"
                        );
                    }
                    let l = hall.lock().unwrap().on(&left);
                    let r = hall.lock().unwrap().on(&right);
                    assert!(made || l.is_none() || l != r, "{l:?} {seed} {done:#?}");
                    // One more look changes nothing.
                    let shown = |h: &Hall| -> Vec<_> {
                        h.windows.iter().map(|w| w.shown.clone()).collect()
                    };
                    let mut h = hall.lock().unwrap();
                    let first = shown(&h);
                    h.changed();
                    assert_eq!(first, shown(&h), "{seed} {done:#?}");
                    after.push(first);
                }
                assert_eq!(after[0], after[1], "after Identify {seed} {done:#?}");
            }
        }
    }

    fn monitor(display: &str, name: &str, (width, height): (u32, u32), rate: f64) -> Monitor {
        Monitor {
            display: display.into(),
            name: name.into(),
            width,
            height,
            rate,
            main: false,
            mirrors: None,
        }
    }

    /// The texts of a scene's boxes, in the order they are drawn.
    fn texts(scene: &Scene) -> Vec<String> {
        let boxes = scene.slide.iter().flat_map(|l| &l.boxes);
        boxes.map(|b| b.text.clone()).collect()
    }

    /// Displays 1 to 3 in the system's order; the third mirrors the first. Says what *Identify* asks of it.
    struct Shown(std::sync::Arc<std::sync::Mutex<Vec<String>>>);

    impl Outlets for Shown {
        fn open(
            &mut self,
            _: &Output,
            _: Sender<Row>,
            _: Sender<String>,
        ) -> Result<Sender<Order>, String> {
            Ok(channel().0)
        }
        fn close(&mut self, _: &str) {}
        fn displays(&self) -> Vec<Monitor> {
            let mut desk = monitor("id-1", "Desk", (1512, 982), 120.0);
            desk.main = true;
            let mut copy = monitor("id-3", "Copy", (1920, 1080), 60.0);
            copy.mirrors = Some("Desk".into());
            vec![desk, monitor("id-2", "Hall", (1920, 1080), 60.0), copy]
        }
        fn identify(&mut self, display: &str, scene: Scene) -> Result<u64, String> {
            let said = format!("{display}: {}", texts(&scene).join("|"));
            self.0.lock().unwrap().push(said);
            Ok(7)
        }
        fn unidentify(&mut self, handle: u64) {
            self.0.lock().unwrap().push(format!("end {handle}"));
        }
    }

    fn identify(display: &str) -> String {
        json!({"v": 1, "type": "identify", "display": display}).to_string()
    }

    #[test]
    fn out_02_identify_shows_the_number_of_the_display_as_on_the_page_for_5_s() {
        let said = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        let outlets = Box::new(Shown(said.clone()));
        let (a, b, c, d) = (channel().0, channel().0, channel().0, channel().0);
        let mut looping = Loop::new(None, outlets, a, b, c, d, None);
        let hall = &Shown(said.clone()).displays()[1];
        let number = format!("id-2: {}", texts(&number_scene(2, hall)).join("|"));
        looping.on(Event::Heard(identify("id-2"), 10.0));
        assert_eq!(*said.lock().unwrap(), std::slice::from_ref(&number));
        looping.expire(14.9);
        assert_eq!(said.lock().unwrap().len(), 1, "still there");
        // A second one within the 5 s counts them again, on the same picture.
        looping.on(Event::Heard(identify("id-2"), 12.0));
        looping.expire(15.0);
        assert_eq!(*said.lock().unwrap(), std::slice::from_ref(&number));
        looping.expire(17.0);
        assert_eq!(*said.lock().unwrap(), [number, "end 7".to_string()]);
        // Once gone it can be asked again.
        looping.on(Event::Heard(identify("id-2"), 20.0));
        assert_eq!(said.lock().unwrap().len(), 3);
    }

    #[test]
    fn out_02_a_mirror_or_a_display_that_is_not_there_is_not_identified_and_says_why() {
        let said = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        let outlets = Box::new(Shown(said.clone()));
        let (a, b, c, d) = (channel().0, channel().0, channel().0, channel().0);
        let mut looping = Loop::new(None, outlets, a, b, c, d, None);
        looping.on(Event::Heard(identify("id-3"), 1.0));
        let failed = looping.answer().failed;
        assert!(failed.iter().any(|f| f.text.contains("Copy")), "{failed:?}");
        looping.on(Event::Heard(identify("id-9"), 1.0));
        let failed = looping.answer().failed;
        assert!(failed.iter().any(|f| f.text.contains("id-9")), "{failed:?}");
        assert_eq!(*said.lock().unwrap(), Vec::<String>::new());
        assert!(
            !failed.iter().any(|f| f.text.contains("could not be read")),
            "{failed:?}"
        );
    }

    /// Keeps the orders of every output it makes, by name. A is on a display of 50 Hz, B on one of 1280 × 720.
    struct Kept(std::sync::Arc<std::sync::Mutex<HashMap<String, Receiver<Order>>>>);

    impl Outlets for Kept {
        fn open(
            &mut self,
            o: &Output,
            _: Sender<Row>,
            _: Sender<String>,
        ) -> Result<Sender<Order>, String> {
            let (orders, from) = channel();
            self.0.lock().unwrap().insert(o.name.clone(), from);
            Ok(orders)
        }
        fn close(&mut self, _: &str) {}
        fn displays(&self) -> Vec<Monitor> {
            vec![
                monitor("id-A", "Projector", (1920, 1080), 50.0),
                monitor("id-B", "Side", (1280, 720), 60.0),
            ]
        }
        fn display(&self, name: &str) -> Option<String> {
            Some(format!("id-{name}"))
        }
    }

    /// The test pictures asked of each output's feed since the last look: true for one that is put on.
    fn tests_of(kept: &Kept, name: &str) -> Vec<bool> {
        let all = kept.0.lock().unwrap();
        let orders = all.get(name).unwrap().try_iter();
        orders
            .filter_map(|o| match o {
                Order::Test(t) => Some(t.is_some()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn out_08_the_test_picture_goes_to_its_output_alone_at_its_size() {
        let kept = Kept(std::sync::Arc::default());
        let outlets = Box::new(Kept(kept.0.clone()));
        let (tests, asked) = channel();
        let (a, b, c) = (channel().0, channel().0, channel().0);
        let mut looping = Loop::new(None, outlets, a, b, c, tests, None);
        let route = json!([{"screen": "room", "part": null, "place": null}]);
        let scenes = |test: Value| {
            json!({"v": 1, "type": "scenes", "leading": "room", "screens": {}, "test": test, "outputs": [
                {"name": "A", "display": "id-A", "width": 960, "height": 540, "routes": route},
                {"name": "B", "display": "id-B", "width": 0, "height": 0, "routes": route}]})
            .to_string()
        };
        looping.on(Event::Heard(scenes(json!(["A"])), 0.0));
        let asked: Vec<(String, Scene, (u32, u32))> = asked.try_iter().collect();
        assert_eq!(asked.len(), 1, "only A has one");
        let (key, scene, size) = asked.into_iter().next().unwrap();
        // At the size it was declared, with its name and its display's rate.
        assert_eq!(size, (960, 540));
        let all = texts(&scene).join("\n");
        assert!(
            all.contains('A') && all.contains("960 × 540") && all.contains("50 Hz"),
            "{all}"
        );
        let gpu = crate::gpu::Gpu::new().unwrap();
        let one = Drawing {
            width: 1,
            height: 1,
            pixels: vec![60, 60, 60, 255],
            problems: vec![],
        };
        looping.on(Event::Tested(key, gpu.picture(&one).ok()));
        assert_eq!(tests_of(&kept, "A"), [true]);
        assert_eq!(tests_of(&kept, "B"), Vec::<bool>::new());
        // Off: it goes at once.
        looping.on(Event::Heard(scenes(json!([])), 1.0));
        assert_eq!(tests_of(&kept, "A"), [false]);
    }

    #[test]
    fn out_08_an_output_without_a_size_has_its_test_picture_at_its_displays() {
        let kept = Kept(std::sync::Arc::default());
        let outlets = Box::new(Kept(kept.0.clone()));
        let (tests, asked) = channel();
        let (a, b, c) = (channel().0, channel().0, channel().0);
        let mut looping = Loop::new(None, outlets, a, b, c, tests, None);
        let route = json!([{"screen": "room", "part": null, "place": null}]);
        let scenes = json!({"v": 1, "type": "scenes", "leading": "room", "screens": {}, "test": ["B"], "outputs": [
            {"name": "B", "display": "id-B", "width": 0, "height": 0, "routes": route}]});
        looping.on(Event::Heard(scenes.to_string(), 0.0));
        let sizes: Vec<(u32, u32)> = asked.try_iter().map(|a| a.2).collect();
        assert_eq!(sizes, [(1280, 720)]);
    }

    /// Output B on the display "Side", 1280 × 720 at 60 Hz, whose cable is in or out. It opens only while it is in.
    #[derive(Clone)]
    struct Cable(
        std::sync::Arc<AtomicBool>,
        std::sync::Arc<std::sync::Mutex<Option<Receiver<Order>>>>,
    );

    impl Outlets for Cable {
        fn open(
            &mut self,
            _: &Output,
            _: Sender<Row>,
            _: Sender<String>,
        ) -> Result<Sender<Order>, String> {
            if !self.0.load(Ordering::SeqCst) {
                return Err("The output “B” waits for its display.".into());
            }
            let (orders, from) = channel();
            *self.1.lock().unwrap() = Some(from);
            Ok(orders)
        }
        fn close(&mut self, _: &str) {}
        fn displays(&self) -> Vec<Monitor> {
            let side = monitor("id-B", "Side", (1280, 720), 60.0);
            let there = self.0.load(Ordering::SeqCst);
            there.then_some(side).into_iter().collect()
        }
        fn display(&self, _: &str) -> Option<String> {
            self.1.lock().unwrap().is_some().then(|| "id-B".into())
        }
        fn gone(&self, _: &str) -> Option<String> {
            (!self.0.load(Ordering::SeqCst)).then(|| "Side".into())
        }
    }

    type Tests = Receiver<(String, Scene, (u32, u32))>;

    /// A loop with output B, its cable in or out, and the test pictures it asks for.
    fn cabled(plugged: bool) -> (Loop, Cable, Tests) {
        let cable = Cable(
            std::sync::Arc::new(AtomicBool::new(plugged)),
            std::sync::Arc::default(),
        );
        let (tests, asked) = channel();
        let (a, b, c) = (channel().0, channel().0, channel().0);
        let looping = Loop::new(None, Box::new(cable.clone()), a, b, c, tests, None);
        (looping, cable, asked)
    }

    fn testing(test: Value) -> Event {
        let route = json!([{"screen": "room", "part": null, "place": null}]);
        let scenes = json!({"v": 1, "type": "scenes", "leading": "room", "screens": {}, "test": test, "outputs": [
            {"name": "B", "display": "id-B", "width": 0, "height": 0, "routes": route}]});
        Event::Heard(scenes.to_string(), 0.0)
    }

    /// The sizes asked since the last look; each picture says its size and the rate of the display.
    fn sizes(asked: &Tests) -> Vec<(u32, u32)> {
        let all = asked.try_iter().map(|(_, scene, size)| {
            let said = texts(&scene).join("\n");
            assert!(
                said.contains("1280 × 720") && said.contains("60 Hz"),
                "{said}"
            );
            size
        });
        all.collect()
    }

    /// FIX-18: switched on while the output waits, the picture is made once the display is there, at its size and rate.
    #[test]
    fn out_08_a_test_picture_asked_while_the_output_waits_has_the_size_and_rate_of_the_display_that_comes(
    ) {
        let (mut looping, cable, asked) = cabled(false);
        looping.on(testing(json!(["B"])));
        cable.0.store(true, Ordering::SeqCst);
        looping.retry();
        let (key, scene, size) = asked.try_iter().last().unwrap();
        assert_eq!(size, (1280, 720));
        assert!(texts(&scene).join("\n").contains("60 Hz"));
        // It goes to the display, and is not made again as long as nothing changes.
        let one = Drawing {
            width: 1,
            height: 1,
            pixels: vec![60, 60, 60, 255],
            problems: vec![],
        };
        let gpu = crate::gpu::Gpu::new().unwrap();
        looping.on(Event::Tested(key, gpu.picture(&one).ok()));
        looping.retry();
        assert_eq!(sizes(&asked), []);
        let orders = cable.1.lock().unwrap();
        let shown = orders.as_ref().unwrap().try_iter();
        let tests = shown.filter(|o| matches!(o, Order::Test(Some((_, (1280, 720))))));
        assert_eq!(tests.count(), 1);
    }

    /// The same with a cable that was pulled out while the output ran: its window stays, so nothing is opened again.
    #[test]
    fn out_08_a_test_picture_asked_while_the_display_is_gone_is_made_when_it_is_back() {
        let (mut looping, cable, asked) = cabled(true);
        looping.on(testing(json!([])));
        cable.0.store(false, Ordering::SeqCst);
        looping.on(testing(json!(["B"])));
        looping.retry();
        cable.0.store(true, Ordering::SeqCst);
        looping.retry();
        assert_eq!(sizes(&asked), [(1280, 720)]);
        // One that was on already stays as it is: out and back asks for nothing.
        for plugged in [false, true] {
            cable.0.store(plugged, Ordering::SeqCst);
            looping.on(testing(json!(["B"])));
            looping.retry();
        }
        assert_eq!(sizes(&asked), []);
        // Switched off while the display is gone, it does not come back with it.
        cable.0.store(false, Ordering::SeqCst);
        looping.on(testing(json!([])));
        cable.0.store(true, Ordering::SeqCst);
        looping.retry();
        assert_eq!(sizes(&asked), []);
    }

    /// Output B carries the room, which shows the scene `a`, and its display took that picture.
    fn showing() -> (Loop, Cable) {
        let (mut looping, cable, _) = cabled(true);
        looping.on(room_a());
        let one = Drawing {
            width: 1,
            height: 1,
            pixels: vec![60, 60, 60, 255],
            problems: vec![],
        };
        let picture = crate::gpu::Gpu::new().unwrap().picture(&one).ok();
        looping.last.insert("B".into(), ("a".into(), vec![picture]));
        looping.on(took_a(1.0));
        looping.look(1.1);
        (looping, cable)
    }

    fn room_a() -> Event {
        let route = json!([{"screen": "room", "part": null, "place": null}]);
        let now = json!({"id": "a", "scene": {"slide": null}});
        let scenes = json!({"v": 1, "type": "scenes", "leading": "room",
            "screens": {"room": {"now": now, "next": null}}, "test": [], "outputs": [
            {"name": "B", "display": "id-B", "width": 0, "height": 0, "routes": route}]});
        Event::Heard(scenes.to_string(), 0.0)
    }

    fn took_a(handed: f64) -> Event {
        let scene = Some("a".into());
        let row = Row {
            scene,
            handed,
            ..Row::default()
        };
        Event::Row("B".into(), row)
    }

    /// The scene of the room that the answer says is on.
    fn room_on(looping: &Loop) -> Option<String> {
        looping.answer().on.get("room").cloned()
    }

    /// FIX-77: cable out, a row of the window that is off, cable in.
    #[test]
    fn out_12_a_display_that_is_back_is_given_its_picture_again_and_is_on_once_it_took_it() {
        let (mut looping, cable) = showing();
        let state = |l: &Loop| l.answer().outputs.get("B").unwrap().state;
        let given = || {
            let orders = cable.1.lock().unwrap();
            let all = orders.as_ref().unwrap().try_iter();
            all.filter(|o| matches!(o, Order::Routes { scene, .. } if scene == "a"))
                .count()
        };
        assert_eq!(room_on(&looping).as_deref(), Some("a"));
        given();
        cable.0.store(false, Ordering::SeqCst);
        looping.look(2.0);
        looping.on(took_a(3.0));
        looping.look(3.1);
        assert_eq!((room_on(&looping), state(&looping)), (None, State::Gone));
        assert_eq!(given(), 0, "nothing is drawn anew while it is out");
        cable.0.store(true, Ordering::SeqCst);
        looping.look(4.0);
        looping.look(4.1);
        assert_eq!(given(), 1);
        assert_eq!((room_on(&looping), state(&looping)), (None, State::Waiting));
        looping.on(took_a(4.2));
        assert_eq!(room_on(&looping).as_deref(), Some("a"));
        assert_eq!(state(&looping), State::On);
    }

    /// A connection to nobody, for a loop that wants to write; the other end is kept open by the caller.
    fn connection() -> (Event, TcpStream) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let ours = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let theirs = listener.accept().unwrap().0;
        let writer = WebSocket::from_raw_socket(ours, Role::Client, None);
        (Event::Linked(writer), theirs)
    }

    /// A daemon that starts again compares the first answer with what it saved, and makes every screen black when they
    /// differ. A cable that is out at that moment may not do that.
    #[test]
    fn eng_06_a_daemon_that_comes_back_first_hears_what_a_display_that_is_gone_still_holds() {
        let (mut looping, cable) = showing();
        cable.0.store(false, Ordering::SeqCst);
        looping.look(2.0);
        assert_eq!(room_on(&looping), None);
        let (linked, _theirs) = connection();
        looping.on(linked);
        assert_eq!(room_on(&looping).as_deref(), Some("a"));
        // Its scenes are the answer to that; from then on it hears what is on.
        looping.on(room_a());
        assert_eq!(room_on(&looping), None);
    }

    #[test]
    fn ui_11_the_app_still_gets_the_picture_of_a_go_while_the_display_is_gone() {
        let (mut looping, cable) = showing();
        cable.0.store(false, Ordering::SeqCst);
        looping.look(2.0);
        let (linked, _theirs) = connection();
        looping.on(linked);
        looping.on(room_a());
        looping.on(Event::Small("a".into(), Some("png".into())));
        looping.pictures();
        assert_eq!(looping.pictured.get("room").map(String::as_str), Some("a"));
    }
}
