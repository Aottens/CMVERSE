//! The real program on the daemon's contract (`../engine/INTERFACE.md`), without a display: it keeps its picture in a
//! file. With the real daemon, and with a small fake one where the daemon has to misbehave. ENG-03, ENG-04, ENG-06,
//! ENG-12, and the watch of ENG-05, ENG-06 and ENG-07.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use std::cell::RefCell;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{OnceLock, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard, TryLockError};
use std::time::{Duration, Instant};

use cmverse_core::Scene;
use cmverse_draw::Painter;
use cmverse_output::gpu::{Gpu, Route};
use serde_json::{json, Value};
use tungstenite::{Message, WebSocket};

const ENGINE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../engine");
/// What `--memory` makes of a screen, whatever the display would be.
const SIZE: (u32, u32) = (480, 270);
/// Generous: the Mac may be busy, and CI draws without a graphics card.
const LONG: Duration = Duration::from_secs(20);

/// The daemon of this checkout, built once.
fn daemon_program() -> &'static Path {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT.get_or_init(|| {
        let target = Path::new(ENGINE).join("target");
        let built = Command::new(env!("CARGO"))
            .args(["build", "--package", "cmverse-daemon", "--target-dir"])
            .arg(&target)
            .current_dir(ENGINE)
            .status()
            .unwrap();
        assert!(built.success(), "the daemon does not build");
        let name = format!("cmverse-daemon{}", std::env::consts::EXE_SUFFIX);
        target.join("debug").join(name)
    })
}

/// Taken by every test for as long as it runs: together, or alone by one that times the program.
static TURN: RwLock<()> = RwLock::new(());

/// A test's folder, and its turn, which ends after all that ran in it has ended.
struct Folder<T>(PathBuf, T);

impl<T> Deref for Folder<T> {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

/// An empty folder, another one each time.
fn folder() -> Folder<RwLockReadGuard<'static, ()>> {
    let turn = TURN.read().unwrap_or_else(PoisonError::into_inner);
    Folder(empty(), turn)
}

/// The same for a test with a time limit: no other one runs beside it. A runner of GitHub has three or four slow cores
/// and no graphics card, and what the other tests draw there is not the program's time (FIX-117).
fn alone() -> Folder<RwLockWriteGuard<'static, ()>> {
    // Asked again and again, as a `write` that waits would hold up every other test.
    loop {
        match TURN.try_write() {
            Ok(turn) => return Folder(empty(), turn),
            Err(TryLockError::Poisoned(e)) => return Folder(empty(), e.into_inner()),
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(10)),
        }
    }
}

fn empty() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cmverse-output-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The daemon's own test service after `change`, with the room as its only screen: this output has one display.
fn service(dir: &Path, change: impl FnOnce(&mut Value)) -> PathBuf {
    let text = std::fs::read_to_string(Path::new(ENGINE).join("cmverse-daemon/tests/service.json"));
    let mut file: Value = serde_json::from_str(&text.unwrap()).unwrap();
    file["library"]["looks"]["service"]["screens"] = json!({"room": "full"});
    change(&mut file);
    let path = dir.join("service.json");
    std::fs::write(&path, file.to_string()).unwrap();
    path
}

/// The real daemon on `port` (0 is a free one), and the port it has.
fn daemon(port: u16, dir: &Path) -> (Running, u16) {
    let mut child = Command::new(daemon_program())
        .args(["--port", &port.to_string(), "--data"])
        .arg(dir.join("data"))
        .arg("--file")
        .arg(dir.join("service.json"))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    let mut said = BufReader::new(child.stdout.take().unwrap());
    said.read_line(&mut line).unwrap();
    let port = line.trim().rsplit(':').next().unwrap().parse();
    (Running(child), port.unwrap_or_else(|_| panic!("“{line}”")))
}

/// The output program, with its picture in `dir`.
struct Output {
    program: Running,
    picture: PathBuf,
}

fn output(port: u16, dir: &Path, more: &[&str]) -> Output {
    let picture = dir.join("picture.ppm");
    let child = Command::new(env!("CARGO_BIN_EXE_cmverse-output"))
        .args(["live", "--port", &port.to_string(), "--memory"])
        .arg(&picture)
        .args(more)
        .spawn()
        .unwrap();
    Output {
        program: Running(child),
        picture,
    }
}

impl Output {
    fn seen(&self) -> Vec<u8> {
        std::fs::read(&self.picture).unwrap_or_default()
    }

    fn shows(&self, scene: &Value) {
        comes(&self.picture, &drawn(scene));
    }
}

/// Waits until the file `picture` is `wanted`.
fn comes(picture: &Path, wanted: &[u8]) {
    let end = Instant::now() + LONG;
    while std::fs::read(picture).unwrap_or_default() != wanted {
        assert!(Instant::now() < end, "the picture did not come");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A line that the log of CI has also when the test passes: `println!` is kept for one that fails.
fn note(line: std::fmt::Arguments) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

/// The file that belongs to a scene: drawn at its own size and scaled once, as on a display.
fn drawn(scene: &Value) -> Vec<u8> {
    let scene: Scene = serde_json::from_value(scene.clone()).unwrap();
    let gpu = Gpu::new().unwrap();
    let picture = gpu.picture(&Painter::new().draw(&scene, 1920, 1080));
    let route = Route::whole((1920, 1080), SIZE);
    let pixels = gpu.to_memory(SIZE, &route, &[&picture.unwrap()]).unwrap();
    let mut file = format!("P6\n{} {}\n255\n", SIZE.0, SIZE.1).into_bytes();
    file.extend(pixels.chunks(4).flat_map(|p| [p[0], p[1], p[2]]));
    file
}

/// The size of a picture for the apps (UI-11).
const SMALL: (u16, u16) = (960, 540);

/// What a picture for the apps holds: the scene drawn by the same painter at the small size, its colours over black.
fn small(scene: &Value) -> Vec<u8> {
    let scene: Scene = serde_json::from_value(scene.clone()).unwrap();
    let drawing = Painter::new().draw(&scene, SMALL.0, SMALL.1);
    drawing
        .pixels
        .chunks(4)
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect()
}

/// The pixels of a picture message, as RGB, after its size and kind are checked.
fn unpacked(message: &Value) -> Vec<u8> {
    let text = message["png"].as_str().unwrap();
    let bytes = data_encoding::BASE64.decode(text.as_bytes()).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height), (960, 540));
    assert_eq!(info.color_type, png::ColorType::Rgb);
    pixels.truncate(info.buffer_size());
    pixels
}

/// One end of a connection with the daemon's contract: an app, or the fake daemon.
struct Link(WebSocket<TcpStream>);

impl Link {
    fn app(port: u16) -> Link {
        let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream.set_read_timeout(Some(LONG)).unwrap();
        Link(
            tungstenite::client("ws://127.0.0.1/", stream)
                .expect("the daemon answers")
                .0,
        )
    }

    /// The output as a fake daemon sees it come.
    fn output(listener: &TcpListener) -> Link {
        let (stream, _) = listener.accept().unwrap();
        stream.set_nonblocking(false).unwrap();
        stream.set_read_timeout(Some(LONG)).unwrap();
        let mut path = String::new();
        let check = |req: &tungstenite::handshake::server::Request, resp| {
            path = req.uri().path().to_string();
            assert!(!req.headers().contains_key("origin"));
            Ok(resp)
        };
        let socket = tungstenite::accept_hdr(stream, check).expect("the output says hello");
        assert_eq!(path, "/output");
        Link(socket)
    }

    /// Every message, pictures too.
    fn message(&mut self) -> Value {
        let message = self.0.read().expect("a message in time");
        let mut value: Value = serde_json::from_str(message.to_text().unwrap()).unwrap();
        // Of an answer only `on`, `ready` and `failed` are compared here; its `displays` and `outputs` (OUT-02,
        // OUT-09) are tested in `live.rs` and in the daemon.
        if value["type"] == "output" {
            if let Some(o) = value.as_object_mut() {
                o.remove("displays");
                o.remove("outputs");
            }
        }
        value
    }

    /// The next message that is no picture (UI-11).
    fn next(&mut self) -> Value {
        loop {
            let message = self.message();
            if message["type"] != "picture" {
                return message;
            }
        }
    }

    /// The first picture of `screen` that shows `scene` as the output draws it small, within `time`; anything else
    /// that comes first is passed by.
    fn picture(&mut self, screen: &str, scene: &Value, time: Duration) -> Value {
        let wanted = small(scene);
        let end = Instant::now() + time;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "no picture of {screen} with {scene}");
            self.0.get_ref().set_read_timeout(Some(left)).unwrap();
            let message = self.message();
            if message["type"] == "picture"
                && message["screen"] == screen
                && unpacked(&message) == wanted
            {
                self.0.get_ref().set_read_timeout(Some(LONG)).unwrap();
                return message;
            }
        }
    }

    /// When the first picture of `screen` that shows `scene` came (UI-11): the clock is read as each message is read,
    /// before the test draws `scene` itself to compare, so its own drawing is not counted.
    fn arrival(&mut self, screen: &str, scene: &Value) -> (Value, Instant) {
        let mut wanted = None;
        loop {
            let message = self.message();
            let at = Instant::now();
            if message["type"] == "picture" && message["screen"] == screen {
                let wanted = wanted.get_or_insert_with(|| small(scene));
                if unpacked(&message) == *wanted {
                    return (message, at);
                }
            }
        }
    }

    fn until(&mut self, wanted: impl Fn(&Value) -> bool) -> Value {
        loop {
            let message = self.next();
            if wanted(&message) {
                return message;
            }
        }
    }

    fn send(&mut self, message: Value) {
        self.0.send(Message::text(message.to_string())).unwrap();
    }

    /// Nothing but pictures for `time`.
    fn silent(&mut self, time: Duration) {
        let end = Instant::now() + time;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            self.0.get_ref().set_read_timeout(Some(left)).unwrap();
            match self.0.read() {
                Ok(m) => {
                    let m: Value = serde_json::from_str(m.to_text().unwrap()).unwrap();
                    assert_eq!(m["type"], "picture", "{m}");
                }
                Err(_) => break,
            }
        }
        self.0.get_ref().set_read_timeout(Some(LONG)).unwrap();
    }
}

fn in_step(state: &Value) -> bool {
    state["output"] == json!({"on": true, "ready": true})
}

fn lines(state: &Value) -> Vec<&str> {
    let all = state["messages"].as_array().unwrap();
    all.iter().map(|m| m["text"].as_str().unwrap()).collect()
}

#[test]
fn eng_03_a_whole_service_goes_by_from_the_app_to_the_picture() {
    let dir = folder();
    service(&dir, |_| {});
    // The output may come first: it goes on trying until there is a daemon.
    let port = {
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        free.local_addr().unwrap().port()
    };
    let output = output(port, &dir, &[]);
    std::thread::sleep(Duration::from_millis(300));
    let (_daemon, _) = daemon(port, &dir);
    let mut app = Link::app(port);
    let mut state = app.until(in_step);
    let mut slides = 0;
    while !state["next"].is_null() {
        app.send(json!({"v": 1, "cmd": "go"}));
        let next = state["next"].clone();
        state = app.until(|s| s["live"] == next && in_step(s));
        output.shows(&state["screens"]["room"]);
        slides += 1;
        std::thread::sleep(Duration::from_millis(160)); // LIV-05
    }
    assert_eq!(slides, 6);
    // Back, and a jump to a slide that nobody prepared.
    app.send(json!({"v": 1, "cmd": "back"}));
    let state = app.until(|s| s["live"]["index"] == 2 && in_step(s));
    output.shows(&state["screens"]["room"]);
    app.send(json!({"v": 1, "cmd": "slide", "item": "welcome", "index": 0}));
    let state = app.until(|s| s["live"]["item"] == "welcome" && in_step(s));
    output.shows(&state["screens"]["room"]);
    assert!(lines(&state).is_empty(), "{state}");
}

#[test]
fn eng_03_every_picture_that_changed_is_written_down_with_its_times() {
    let dir = folder();
    service(&dir, |_| {});
    let (_daemon, port) = daemon(0, &dir);
    let rows = dir.join("rows.csv");
    let _output = output(port, &dir, &["--rows", rows.to_str().unwrap()]);
    let mut app = Link::app(port);
    app.until(in_step);
    for index in [0, 1, 2] {
        app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": index}));
        app.until(|s| s["live"]["index"] == index && s["live"]["item"] == "song1" && in_step(s));
    }
    // The empty start and three slides; the refreshes between them are not in it.
    let text = std::fs::read_to_string(&rows).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("asked,handed,shown"));
    let times: Vec<Vec<f64>> = lines
        .map(|l| l.split(',').map(|n| n.parse().unwrap()).collect())
        .collect();
    assert_eq!(times.len(), 4, "{text}");
    for t in &times {
        assert!(0.0 < t[0] && t[0] <= t[1] && t[1] <= t[2], "{text}");
    }
}

#[test]
fn eng_04_the_output_shows_the_screen_it_is_told_to() {
    let dir = folder();
    service(&dir, |f| {
        f["library"]["looks"]["service"]["screens"] = json!({"room": "full", "stream": "lower"});
    });
    let (_daemon, port) = daemon(0, &dir);
    let output = output(port, &dir, &["--screen", "stream"]);
    let mut app = Link::app(port);
    app.until(|s| s["output"].is_object());
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 1}));
    let state = app.until(|s| s["live"]["item"] == "song1");
    output.shows(&state["screens"]["stream"]);
}

#[test]
fn eng_06_the_picture_stays_when_the_daemon_is_killed_and_follows_when_it_is_back() {
    let dir = folder();
    service(&dir, |_| {});
    let (first, port) = daemon(0, &dir);
    let mut output = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.until(in_step);
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 1}));
    let state = app.until(|s| s["live"]["item"] == "song1" && in_step(s));
    output.shows(&state["screens"]["room"]);
    drop(first);
    let on = output.seen();
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(output.seen(), on);
    assert!(output.program.0.try_wait().unwrap().is_none());

    let (_second, _) = daemon(port, &dir);
    let mut app = Link::app(port);
    let since = Instant::now();
    app.until(|s| s["output"].is_object());
    assert!(since.elapsed() < Duration::from_secs(5));
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 2}));
    let state = app.until(|s| s["live"]["index"] == 2 && in_step(s));
    output.shows(&state["screens"]["room"]);
}

/// A scene with one line of text.
fn scene(text: &str) -> Value {
    json!({"slide": {"width": 1920, "height": 1080, "boxes": [
        {"x": 160, "y": 140, "w": 1600, "h": 800, "text": text, "later": true}]}})
}

fn said(on: Value, ready: Value) -> Value {
    json!({"v": 1, "type": "output", "on": on, "ready": ready, "failed": []})
}

#[test]
fn eng_06_the_output_says_first_what_is_on_and_keeps_it() {
    let dir = folder();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut output = output(listener.local_addr().unwrap().port(), &dir, &[]);
    // Somebody who takes the connection and says nothing does not hold it up for ever.
    let (silent, _) = listener.accept().unwrap();
    let mut daemon = Link::output(&listener);
    drop(silent);
    assert_eq!(daemon.next(), said(json!({}), json!([])));
    let (a, b) = (scene("The first"), scene("The second"));
    let scenes = json!({"v": 1, "type": "scenes", "leading": "room", "screens": {
        "room": {"now": {"id": "a", "scene": a}, "next": {"id": "b", "scene": b}}}});
    daemon.send(scenes.clone());
    let whole = said(json!({"room": "a"}), json!(["b"]));
    daemon.until(|m| *m == whole);
    output.shows(&a);

    // It is gone and another one comes: the output tells what is on, and the same scenes ask for nothing.
    drop(daemon);
    let mut daemon = Link::output(&listener);
    assert_eq!(daemon.next(), whole);
    let written = std::fs::metadata(&output.picture).unwrap().modified();
    daemon.send(scenes);
    daemon.silent(Duration::from_millis(400));

    // What cannot be drawn, and what cannot be read, leave the picture.
    daemon.send(json!({"v": 1, "type": "scenes", "leading": "room", "screens": {"room": {"now": null, "next": null}}}));
    assert_eq!(daemon.next(), said(json!({"room": "a"}), json!([])));
    for nonsense in [
        json!({"v": 1, "type": "scenes", "screens": []}),
        json!({"v": 2, "type": "scenes", "screens": {}}),
        json!("scenes"),
    ] {
        daemon.send(nonsense);
    }
    let answer = daemon.next();
    assert_eq!(answer["failed"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(answer["on"], json!({"room": "a"}));
    // The daemon's word that something was wrong is not for the operator.
    daemon.send(json!({"v": 1, "type": "error", "message": "No."}));
    daemon.silent(Duration::from_millis(300));
    let after = std::fs::metadata(&output.picture).unwrap().modified();
    assert_eq!(written.unwrap(), after.unwrap());

    daemon.send(
        json!({"v": 1, "type": "scenes", "leading": "room", "screens": {
        "room": {"now": {"id": "b", "scene": b}, "next": null}}}),
    );
    daemon.until(|m| *m == said(json!({"room": "b"}), json!([])));
    output.shows(&b);
    assert!(output.program.0.try_wait().unwrap().is_none());
}

#[test]
fn eng_12_what_the_drawing_names_reaches_the_operator_once_until_it_is_solved() {
    let dir = folder();
    service(&dir, |f| {
        // One word of the song does not fit at this size and cannot be broken (SNG-06); the welcome does.
        f["library"]["layouts"]["full"]["boxes"][0]["style"] =
            json!({"size": 300, "smallest": 200, "same_size": true});
        f["service"]["items"][1]["slides"] = json!(["Hi", "Yo"]);
        f["library"]["songs"]["morning"]["parts"][0]["text"] = json!("Morning".repeat(40));
    });
    let (_daemon, port) = daemon(0, &dir);
    let _output = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.until(in_step);
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 1}));
    let state = app.until(|s| s["live"]["item"] == "song1" && in_step(s));
    let said = lines(&state);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("Screen room: "), "{said:?}");
    assert!(said[0].contains("smallest size is 200"), "{said:?}");
    app.send(json!({"v": 1, "cmd": "slide", "item": "welcome", "index": 0}));
    let state = app.until(|s| s["live"]["item"] == "welcome" && in_step(s));
    assert!(lines(&state).is_empty(), "{state}");
}

#[test]
fn out_03_words_that_are_not_understood_end_the_program_before_any_window() {
    for (words, why) in [
        (&["live", "--port", "many"][..], "many"),
        (&["live", "--daemon"], "--daemon"),
        (&["live", "--nonsense"], "--nonsense"),
        (
            &["live", "--memory", "x.ppm", "--display", "1"],
            "--display",
        ),
        // The window is for trying only: never by accident, and never together with a real display.
        (&["live", "--window", "--display", "1"], "--window"),
        (&["live", "--memory", "x.ppm", "--window"], "--window"),
    ] {
        let run = Command::new(env!("CARGO_BIN_EXE_cmverse-output"))
            .args(words)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&run.stderr);
        assert_eq!(run.status.code(), Some(1), "{said}");
        assert!(said.contains(why), "{said}");
    }
}

/// Waits until the daemon has saved that `live` is on (ENG-08). The disk of a shared CI machine can stall (FIX-65).
fn saved(dir: &Path, live: &Value) {
    let end = Instant::now() + LONG;
    let on = || -> Option<Value> {
        let file = std::fs::read(dir.join("data/live.json")).ok()?;
        let file: Value = serde_json::from_slice(&file).ok()?;
        Some(file["air"]["live"]["slide"].clone())
    };
    while on().as_ref() != Some(live) {
        assert!(Instant::now() < end, "not saved: {:?}", on());
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn eng_06_a_daemon_that_comes_back_leaves_the_picture_alone() {
    let dir = folder();
    service(&dir, |_| {});
    let (first, port) = daemon(0, &dir);
    let output = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.until(in_step);
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 1}));
    let before = app.until(|s| s["live"]["index"] == 1 && in_step(s));
    output.shows(&before["screens"]["room"]);
    saved(&dir, &before["live"]);
    drop(first);
    let on = output.seen();

    let (_second, _) = daemon(port, &dir);
    let mut app = Link::app(port);
    let back = app.until(|s| s["black"] == false && in_step(s));
    assert_eq!(back["screens"], before["screens"]);
    // Not a frame of black in between, and none after.
    let end = Instant::now() + Duration::from_secs(1);
    while Instant::now() < end {
        assert!(output.seen() == on, "the picture changed");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// FIX-86: the room on two outputs, of which one waits for its display since the start. A name that is no file name
/// cannot be made here, so that output waits as one without its display does.
#[test]
fn eng_06_a_daemon_that_comes_back_leaves_the_picture_alone_while_another_output_waits() {
    let dir = folder();
    service(&dir, |_| {});
    let whole = |name: &str, n: u32| {
        json!({"name": name, "display": format!("0610-a050-0000000{n}-1"), "width": SIZE.0, "height": SIZE.1,
               "routes": [{"screen": "room", "part": null, "place": null}]})
    };
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let routes = json!({"outputs": [whole("Wall", 1), whole("Side/wall", 2)]}).to_string();
    std::fs::write(dir.join("data/routes.json"), routes).unwrap();
    let (first, port) = daemon(0, &dir);
    let _output = output(port, &dir, &[]);
    let wall = dir.join("Wall.ppm");
    let mut app = Link::app(port);
    app.until(|s| s["output"].is_object());
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 1}));
    let before = app.until(|s| s["live"]["index"] == 1 && s["outputs"][0]["state"] == "on");
    assert_eq!(before["outputs"][1]["state"], "waiting", "{before}");
    file_shows(&wall, &before["screens"]["room"]);
    saved(&dir, &before["live"]);
    drop(first);
    let on = std::fs::read(&wall).unwrap();

    let (_second, _) = daemon(port, &dir);
    let mut app = Link::app(port);
    let back = app.until(|s| s["output"].is_object());
    // Not a frame of black, and the app has the room's real picture again (UI-11).
    let end = Instant::now() + Duration::from_secs(1);
    while Instant::now() < end {
        assert!(std::fs::read(&wall).unwrap() == on, "the picture changed");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(back["black"], false);
    assert_eq!(back["screens"], before["screens"]);
    // In any order: the picture, and, once the first answer did its work, that the room is not on (OUT-12).
    let room = small(&before["screens"]["room"]);
    let (mut pictured, mut off) = (false, back["output"]["on"] == false);
    while !(pictured && off) {
        let m = app.message();
        pictured |= m["type"] == "picture" && m["screen"] == "room" && unpacked(&m) == room;
        off |= m["type"] == "state" && m["output"]["on"] == false;
    }
}

/// Ends a process at once, as a crash does.
fn kill(pid: u32) {
    assert!(end(pid), "process {pid} could not be killed");
}

fn end(pid: u32) -> bool {
    let mut command = if cfg!(windows) {
        let mut taskkill = Command::new("taskkill");
        taskkill.args(["/F", "/PID", &pid.to_string()]);
        taskkill
    } else {
        let mut kill = Command::new("kill");
        kill.args(["-9", &pid.to_string()]);
        kill
    };
    let status = command.stdout(Stdio::null()).stderr(Stdio::null()).status();
    status.is_ok_and(|s| s.success())
}

/// The real daemon that starts the real output itself (ENG-05, ENG-06, ENG-07), with the picture in `dir`.
struct Watched {
    daemon: Running,
    port: u16,
    picture: PathBuf,
    /// Every line it says on stderr.
    said: Receiver<String>,
    dir: PathBuf,
    /// The outputs it has said it started, as far as `started` has read.
    outputs: RefCell<Vec<u32>>,
}

fn watched(dir: &Path) -> Watched {
    let picture = dir.join("picture.ppm");
    let mut child = Command::new(daemon_program())
        .args(["--port", "0", "--data"])
        .arg(dir.join("data"))
        .arg("--file")
        .arg(dir.join("service.json"))
        .arg("--output")
        .arg(env!("CARGO_BIN_EXE_cmverse-output"))
        .args(["--output-arg", "--memory", "--output-arg"])
        .arg(&picture)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let port: u16 = line.trim().rsplit(':').next().unwrap().parse().unwrap();
    let (tx, said) = channel();
    let stderr = BufReader::new(child.stderr.take().unwrap());
    std::thread::spawn(move || {
        for line in stderr.lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    Watched {
        daemon: Running(child),
        port,
        picture,
        said,
        dir: dir.to_path_buf(),
        outputs: RefCell::default(),
    }
}

impl Watched {
    /// The process id of the next output it says it started.
    fn started(&self) -> u32 {
        loop {
            let line = self.said.recv_timeout(LONG).unwrap();
            if let Some(pid) = output_pid(&line) {
                self.outputs.borrow_mut().push(pid);
                return pid;
            }
        }
    }

    fn shows(&self, scene: &Value) {
        comes(&self.picture, &drawn(scene));
    }

    fn seen(&self) -> Vec<u8> {
        std::fs::read(&self.picture).unwrap_or_default()
    }
}

/// The process id in a line in which a daemon says it started an output.
fn output_pid(line: &str) -> Option<u32> {
    let pid = line.split("the output runs as process ").nth(1)?;
    pid.trim().parse().ok()
}

/// Ends all that ran for the test, also when it fails: the daemon and the output start each other again (ENG-06).
impl Drop for Watched {
    fn drop(&mut self) {
        // In this order none starts another. Its own daemon first, so no output comes back.
        let _ = self.daemon.0.kill();
        let _ = self.daemon.0.wait();
        // Then its outputs, also those not yet read. Not for ever: on Windows the pipe may stay open.
        let mut outputs = self.outputs.take();
        while let Ok(line) = self.said.recv_timeout(Duration::from_millis(200)) {
            outputs.extend(output_pid(&line));
        }
        for pid in outputs {
            end(pid); // it may be gone already
        }
        // Last the daemons that an output started: they wait more than a second before they start one.
        for pid in daemons(&self.dir) {
            end(pid);
        }
    }
}

/// What the output started by the daemon said: its words go to `output.log` in the data folder.
fn output_log(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("data").join("output.log")).unwrap_or_default()
}

/// The daemons that the output says it started.
fn daemons(dir: &Path) -> Vec<u32> {
    let log = output_log(dir);
    // Whole lines only: the last one may still be written.
    let whole = &log[..log.rfind('\n').map_or(0, |end| end + 1)];
    whole
        .lines()
        .filter_map(|l| l.split("the daemon runs as process ").nth(1))
        .filter_map(|pid| pid.trim().parse().ok())
        .collect()
}

/// The first daemon that the output says it started, once the whole line is there.
fn first_daemon(dir: &Path) -> u32 {
    let end = Instant::now() + LONG;
    loop {
        if let Some(&pid) = daemons(dir).first() {
            return pid;
        }
        assert!(Instant::now() < end, "{}", output_log(dir));
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Waits until something listens on `port`, and says how long that took.
fn listening(port: u16, since: Instant, check: impl Fn()) -> Duration {
    // Briefly: Windows refuses a connection to a closed port only after a second or more.
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    while TcpStream::connect_timeout(&addr, Duration::from_millis(50)).is_err() {
        assert!(since.elapsed() < LONG, "no daemon came back");
        check();
        std::thread::sleep(Duration::from_millis(10));
    }
    since.elapsed()
}

/// A machine of GitHub's stalls now and then (once in some 400 starts, FIX-124): there it may try three times, and only
/// three slow ones in a row are the program's. Anywhere else the first one counts.
#[test]
fn eng_07_an_output_that_is_killed_is_back_within_3_s() {
    let tries = if std::env::var_os("GITHUB_ACTIONS").is_some() {
        3
    } else {
        1
    };
    let mut took = Vec::new();
    while took.len() < tries {
        let back = killed_and_back();
        if back < Duration::from_secs(3) {
            return;
        }
        took.push(back);
    }
    panic!("not back within 3 s: {took:?}");
}

/// How long the picture of a killed output is away, with a daemon of its own: one whose output keeps stopping waits longer.
fn killed_and_back() -> Duration {
    let dir = alone();
    service(&dir, |_| {});
    let watched = watched(&dir);
    let mut app = Link::app(watched.port);
    app.until(in_step);
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 1}));
    let state = app.until(|s| s["live"]["index"] == 1 && in_step(s));
    watched.shows(&state["screens"]["room"]);

    // Drawn before the clock runs: what the test draws is not the program's time.
    let wanted = drawn(&state["screens"]["room"]);
    let pid = watched.started();
    kill(pid);
    let since = Instant::now();
    std::fs::remove_file(&watched.picture).unwrap();
    let again = watched.started();
    let started = since.elapsed();
    while !watched.picture.exists() {
        assert!(since.elapsed() < LONG, "no picture at all");
        std::thread::sleep(Duration::from_millis(5));
    }
    let first = since.elapsed();
    comes(&watched.picture, &wanted);
    let back = since.elapsed();
    // Where the time went, also on a runner (FIX-117).
    note(format_args!(
        "ENG-07: started after {started:?}, a first picture after {first:?}, the slide after {back:?}"
    ));
    assert_ne!(again, pid);
    app.until(|s| lines(s) == ["The output stopped and was started again."] && in_step(s));
    back
}

#[test]
fn eng_06_the_output_starts_a_killed_daemon_again_within_2_s_and_the_picture_stays() {
    let dir = alone();
    service(&dir, |_| {});
    let watched = watched(&dir);
    watched.started();
    let mut app = Link::app(watched.port);
    app.until(in_step);
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 1}));
    let before = app.until(|s| s["live"]["index"] == 1 && in_step(s));
    watched.shows(&before["screens"]["room"]);
    saved(&dir, &before["live"]);
    let on = watched.seen();
    drop(app);

    // Killed, and nobody but the output starts it again.
    let mut watched = watched;
    watched.daemon.0.kill().unwrap();
    watched.daemon.0.wait().unwrap();
    let since = Instant::now();
    let unchanged = || assert!(watched.seen() == on, "the picture changed");
    let took = listening(watched.port, since, unchanged);
    note(format_args!("ENG-06: the daemon is back after {took:?}"));
    assert!(took < Duration::from_secs(2), "{took:?}");
    first_daemon(&dir);
    assert_eq!(daemons(&dir).len(), 1, "{}", output_log(&dir));

    let mut app = Link::app(watched.port);
    let back = app.until(|s| s["black"] == false && in_step(s));
    assert_eq!(back["screens"], before["screens"]);
    let end = Instant::now() + Duration::from_secs(1);
    while Instant::now() < end {
        unchanged();
        std::thread::sleep(Duration::from_millis(10));
    }
    // The same output: the daemon that came back found it connected and started none.
    assert!(!output_log(&dir).contains("the output runs as process"));
    // And it still follows.
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 2}));
    let state = app.until(|s| s["live"]["index"] == 2 && in_step(s));
    watched.shows(&state["screens"]["room"]);
}

#[test]
fn eng_06_a_daemon_that_comes_back_by_itself_is_not_started_twice() {
    // Also a time limit: the daemon must be back before the output's second is over.
    let dir = alone();
    service(&dir, |_| {});
    let mut watched = watched(&dir);
    watched.started();
    let mut app = Link::app(watched.port);
    app.until(in_step);
    drop(app);
    watched.daemon.0.kill().unwrap();
    watched.daemon.0.wait().unwrap();
    // As the app does: at once.
    let (_ours, _) = daemon(watched.port, &dir);
    std::thread::sleep(Duration::from_millis(2500));
    assert!(daemons(&dir).is_empty(), "{}", output_log(&dir));
    let mut app = Link::app(watched.port);
    app.until(in_step);
}

#[test]
fn eng_05_quit_ends_the_output_by_itself_and_nothing_starts_again() {
    let dir = folder();
    service(&dir, |_| {});
    let mut watched = watched(&dir);
    watched.started();
    let mut app = Link::app(watched.port);
    app.until(in_step);
    app.send(json!({"v": 1, "cmd": "quit"}));
    let end = Instant::now() + LONG;
    let ended = loop {
        if let Some(status) = watched.daemon.0.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < end, "the daemon did not end");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(ended.success(), "{ended}");
    // It says how its output went, never nothing (FIX-105): by itself, or stopped by the daemon when the machine was too
    // busy to clear it away within its second. That it goes by itself, however slow the machine, is the next test.
    let said: Vec<String> = watched.said.iter().collect();
    let left = |l: &&String| l.contains("the output stopped: ") && l.ends_with(": 0");
    let forced =
        |l: &&String| l.contains("the output did not leave within a second and was stopped");
    let ways = (
        said.iter().filter(left).count(),
        said.iter().filter(forced).count(),
    );
    assert!(matches!(ways, (1, 0) | (0, 1)), "{said:?}");
    std::thread::sleep(Duration::from_millis(2500));
    assert!(TcpStream::connect(("127.0.0.1", watched.port)).is_err());
    assert!(daemons(&dir).is_empty(), "{}", output_log(&dir));
}

#[test]
fn eng_05_quit_ends_the_output_also_while_it_cannot_start_the_daemon() {
    let dir = folder();
    // The port is held from the start, so no test beside this one can take it (FIX-26).
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let missing = dir.join("no-daemon-here");
    let mut output = output(
        port,
        &dir,
        &["--daemon", missing.to_str().unwrap(), "--daemon-arg", "--x"],
    );
    // No daemon answers for a while: each connection is closed at once. The one it should start is not there: it
    // keeps going.
    listener.set_nonblocking(true).unwrap();
    let end = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < end {
        drop(listener.accept());
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(output.program.0.try_wait().unwrap().is_none());
    listener.set_nonblocking(false).unwrap();
    let mut daemon = Link::output(&listener);
    assert_eq!(daemon.next(), said(json!({}), json!([])));
    daemon.send(json!({"v": 1, "type": "quit"}));
    // It ends at once; a loaded Windows machine may need more than a second to clear the process away (FIX-75).
    let end = Instant::now() + LONG;
    let ended = loop {
        if let Some(status) = output.program.0.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < end, "the output did not end");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(ended.success(), "{ended}");
}

#[test]
fn lay_10_each_slide_reaches_the_app_as_the_picture_the_output_drew_within_200_ms() {
    let dir = alone();
    // FIX-51: the slide after the last one shown is long, so it is made ready after the one before it is on: that
    // one's picture comes before the state that says the output is ready, as on a slow runner.
    service(&dir, |f| {
        let long = vec!["the harbour is waking in silence and every window"; 100].join("\n");
        f["library"]["songs"]["morning"]["parts"][3]["text"] = json!(long);
        f["library"]["songs"]["morning"]["arrangements"]["Standard"] = json!("V1 C V2 B");
    });
    let (_daemon, port) = daemon(0, &dir);
    let _output = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.until(in_step);
    for index in [0, 1, 2] {
        app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": index}));
        // The picture may come before the state that has the output ready (FIX-51): what comes first is kept.
        let mut early = vec![];
        let state = loop {
            let m = app.message();
            if m["type"] == "picture" {
                early.push((m, Instant::now()));
            } else if m["live"]["index"] == index && m["live"]["item"] == "song1" && in_step(&m) {
                break m;
            }
        };
        let on = Instant::now();
        let scene = &state["screens"]["room"];
        let wanted = small(scene);
        let kept = early
            .into_iter()
            .find(|(m, _)| m["screen"] == "room" && unpacked(m) == wanted);
        let (picture, at) = kept.unwrap_or_else(|| app.arrival("room", scene));
        // UI-11: the changed picture is in the app within 0.2 s of the screen showing it.
        let took = at.saturating_duration_since(on);
        // CI's Intel Macs are too slow for it (HAR-04); there only the picture itself is checked.
        if !cfg!(all(target_os = "macos", target_arch = "x86_64")) {
            assert!(took < Duration::from_millis(200), "{took:?}");
        }
        assert!(
            picture["id"].as_str().is_some_and(|id| !id.is_empty()),
            "{}",
            picture["id"]
        );
    }
}

#[test]
fn ui_11_a_screen_without_a_display_has_its_picture_too() {
    let dir = folder();
    service(&dir, |f| {
        f["library"]["looks"]["service"]["screens"] = json!({"room": "full", "stream": "lower"});
    });
    let (_daemon, port) = daemon(0, &dir);
    let _output = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.until(|s| s["output"].is_object());
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 1}));
    let state = app.until(|s| s["live"]["item"] == "song1");
    // In any order: the one without a display may well come first.
    let mut left: Vec<(&str, Vec<u8>)> = ["room", "stream"]
        .map(|screen| (screen, small(&state["screens"][screen])))
        .to_vec();
    while !left.is_empty() {
        let m = app.message();
        if m["type"] == "picture" {
            left.retain(|(screen, pixels)| m["screen"] != *screen || unpacked(&m) != *pixels);
        }
    }
}

#[test]
fn ui_11_the_output_sends_what_is_on_and_again_on_every_new_connection() {
    let dir = folder();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let _output = output(listener.local_addr().unwrap().port(), &dir, &[]);
    let mut daemon = Link::output(&listener);
    assert_eq!(daemon.next(), said(json!({}), json!([])));
    let (a, b) = (scene("The first"), scene("The second"));
    daemon.send(
        json!({"v": 1, "type": "scenes", "leading": "room", "screens": {
        "room": {"now": {"id": "a", "scene": a}, "next": {"id": "b", "scene": b}}}}),
    );
    // What Go will bring is not shown, so it has no picture yet.
    let picture = daemon.picture("room", &a, LONG);
    assert_eq!(picture["id"], "a");
    assert_eq!(picture["v"], 1);

    drop(daemon);
    let mut daemon = Link::output(&listener);
    assert_eq!(daemon.message(), said(json!({"room": "a"}), json!(["b"])));
    assert_eq!(daemon.picture("room", &a, LONG)["id"], "a");

    daemon.send(
        json!({"v": 1, "type": "scenes", "leading": "room", "screens": {
        "room": {"now": {"id": "b", "scene": b}, "next": null}}}),
    );
    assert_eq!(daemon.picture("room", &b, LONG)["id"], "b");
}

/// A colour of its own for each of eight screens.
fn colour(i: usize) -> [u8; 3] {
    let i = i as u8;
    [
        20 + 28 * i,
        240 - 26 * i,
        (60 + 90 * u32::from(i) % 196) as u8,
    ]
}

/// The pixel at `(x, y)` of a memory picture, when the file is there.
fn pixel(file: &Path, (x, y): (usize, usize)) -> Option<[u8; 3]> {
    let bytes = std::fs::read(file).ok()?;
    let text = String::from_utf8_lossy(bytes.get(..20)?);
    let width: usize = text.split_whitespace().nth(1)?.parse().ok()?;
    let header = text.match_indices('\n').nth(2)?.0 + 1;
    let at = header + 3 * (y * width + x);
    Some([*bytes.get(at)?, *bytes.get(at + 1)?, *bytes.get(at + 2)?])
}

fn close(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 3)
}

/// Waits until every `(file, place, colour)` holds.
fn shows_colours(wanted: &[(PathBuf, (usize, usize), [u8; 3])]) {
    let end = Instant::now() + LONG;
    loop {
        let seen: Vec<_> = wanted.iter().map(|(f, at, _)| pixel(f, *at)).collect();
        let all = wanted
            .iter()
            .zip(&seen)
            .all(|((_, _, c), s)| s.is_some_and(|s| close(s, *c)));
        if all {
            return;
        }
        assert!(Instant::now() < end, "not shown: {wanted:?}, seen {seen:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A route of a whole screen to a place of an output, in its pixels.
fn to(screen: &str, x: f64, y: f64, w: f64, h: f64) -> Value {
    json!({"screen": screen, "part": null, "place": {"x": x, "y": y, "w": w, "h": h}})
}

#[test]
fn out_01_eight_screens_on_three_outputs_with_black_where_no_route_lies() {
    let dir = folder();
    // Eight screens, each a full plate of its own colour under the slide.
    service(&dir, |f| {
        let mut screens = serde_json::Map::new();
        for i in 1..=8 {
            let [r, g, b] = colour(i);
            f["library"]["layouts"][format!("c{i}")] = json!({"id": format!("c{i}"), "name": format!("c{i}"),
                "width": 1920, "height": 1080, "boxes": [
                    {"x": 0, "y": 0, "w": 1920, "h": 1080, "content": {"shape": [r, g, b, 255]}}]});
            screens.insert(format!("s{i}"), json!(format!("c{i}")));
        }
        f["library"]["looks"]["service"]["screens"] = Value::Object(screens);
        f["library"]["looks"]["service"]["leading"] = json!("s1");
    });
    // Two splitters cut 480 x 270 in four; the second has a quarter without a route. A third output has the eighth
    // screen in its left half and the first again in its right half.
    let (w, h) = (240.0, 135.0);
    let quarters = |screens: [Option<&str>; 4]| -> Vec<Value> {
        let at = [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)];
        screens
            .iter()
            .zip(at)
            .filter_map(|(s, (x, y))| s.map(|s| to(s, x, y, w, h)))
            .collect()
    };
    let outputs = json!([
        {"name": "A", "display": "0610-a050-00000001-1", "width": 480, "height": 270,
         "routes": quarters([Some("s1"), Some("s2"), Some("s3"), Some("s4")])},
        {"name": "B", "display": "0610-a050-00000002-2", "width": 480, "height": 270,
         "routes": quarters([Some("s5"), Some("s6"), Some("s7"), None])},
        {"name": "C", "display": "0610-a050-00000003-3", "width": 480, "height": 270,
         "routes": [to("s8", 0.0, 0.0, 240.0, 270.0), to("s1", 240.0, 0.0, 240.0, 270.0)]}
    ]);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let routes = json!({"outputs": outputs}).to_string();
    std::fs::write(dir.join("data/routes.json"), routes).unwrap();
    let (_daemon, port) = daemon(0, &dir);
    let default = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.send(json!({"v": 1, "cmd": "go"}));
    // On only when all eight are on their routes (OUT-12).
    app.until(|s| s["live"].is_object() && in_step(s));
    let file = |name: &str| dir.join(format!("{name}.ppm"));
    let middle = [(120, 67), (360, 67), (120, 202), (360, 202)];
    let mut wanted = vec![];
    for (i, at) in middle.into_iter().enumerate() {
        wanted.push((file("A"), at, colour(i + 1)));
    }
    for (i, at) in middle.into_iter().take(3).enumerate() {
        wanted.push((file("B"), at, colour(i + 5)));
    }
    wanted.push((file("B"), middle[3], [0, 0, 0]));
    // The left half is 240 x 270: the screen keeps its shape in its middle, black above and below.
    wanted.push((file("C"), (120, 135), colour(8)));
    wanted.push((file("C"), (360, 135), colour(1)));
    wanted.push((file("C"), (120, 10), [0, 0, 0]));
    shows_colours(&wanted);
    // With routes set the output that was not told any is no display of its own.
    assert!(default.seen().is_empty(), "the default picture was written");
}

#[test]
fn out_01_until_a_route_is_set_the_leading_screen_is_the_whole_picture() {
    let dir = folder();
    service(&dir, |f| {
        f["library"]["looks"]["service"]["screens"] = json!({"room": "full", "stream": "lower"});
        f["library"]["looks"]["service"]["leading"] = json!("stream");
    });
    let (_daemon, port) = daemon(0, &dir);
    let output = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 1}));
    let state = app.until(|s| s["live"]["item"] == "song1" && in_step(s));
    output.shows(&state["screens"]["stream"]);
}

/// Waits until `file` holds what `scene` is when drawn at its own size and scaled once to `SIZE`.
fn file_shows(file: &Path, scene: &Value) {
    let wanted = drawn(scene);
    let end = Instant::now() + LONG;
    while std::fs::read(file).unwrap_or_default() != wanted {
        assert!(
            Instant::now() < end,
            "{} does not show {scene}",
            file.display()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn out_08_the_test_picture_takes_the_place_of_one_output_and_the_scene_is_back_at_once() {
    let dir = folder();
    service(&dir, |_| {});
    let whole = |name: &str, n: u32| {
        json!({"name": name, "display": format!("0610-a050-0000000{n}-1"), "width": SIZE.0, "height": SIZE.1,
               "routes": [{"screen": "room", "part": null, "place": null}]})
    };
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let routes = json!({"outputs": [whole("T", 1), whole("U", 2)]}).to_string();
    std::fs::write(dir.join("data/routes.json"), routes).unwrap();
    let (_daemon, port) = daemon(0, &dir);
    let _output = output(port, &dir, &[]);
    let (t, u) = (dir.join("T.ppm"), dir.join("U.ppm"));
    let mut app = Link::app(port);
    app.send(json!({"v": 1, "cmd": "go"}));
    let state = app.until(|s| s["live"].is_object() && in_step(s));
    file_shows(&t, &state["screens"]["room"]);
    // The service went live, so the lock is on (OUT-09): the operator opens it first.
    app.send(json!({"v": 1, "cmd": "lock", "on": false}));
    app.until(|s| s["locked"] == false);
    app.send(json!({"v": 1, "cmd": "test", "output": "T", "on": true}));
    app.until(|s| s["outputs"][0]["test"] == true);
    // The grey steps of 480 x 270: black, the middle grey and white, at 67 % of the height.
    let step = |i: f64| (72.0 + (i + 0.5) * 336.0 / 11.0) as usize;
    shows_colours(&[
        (t.clone(), (step(0.0), 181), [0, 0, 0]),
        (t.clone(), (step(5.0), 181), [128, 128, 128]),
        (t.clone(), (step(10.0), 181), [255, 255, 255]),
    ]);
    // On that output alone; Go goes on underneath and is on, as the daemon counts it.
    file_shows(&u, &state["screens"]["room"]);
    std::thread::sleep(Duration::from_millis(160)); // LIV-05
    app.send(json!({"v": 1, "cmd": "go"}));
    let next = state["next"].clone();
    let state = app.until(|s| s["live"] == next && in_step(s));
    file_shows(&u, &state["screens"]["room"]);
    shows_colours(&[(t.clone(), (step(10.0), 181), [255, 255, 255])]);
    // Taken away: the scene of now, without another Go. That it is at once is counted in steps, not on a clock that
    // a slow machine overruns (FIX-25): the loop sends it away in the step that hears it
    // (`live::tests::out_08_the_test_picture_goes_to_its_output_alone_at_its_size`), the feed shows the scene at the
    // next refresh (`feed::out_08_the_test_picture_takes_the_place_of_the_slide_with_a_line_that_moves`).
    app.send(json!({"v": 1, "cmd": "test", "output": "T", "on": false}));
    file_shows(&t, &state["screens"]["room"]);
}

/// A route of a part of a screen, in fractions of it, to the whole of an output.
fn part_of(screen: &str, x: f64, w: f64) -> Value {
    json!({"screen": screen, "part": {"x": x, "y": 0.0, "w": w, "h": 1.0}, "place": null})
}

#[test]
fn lay_07_a_wide_screen_is_drawn_once_at_its_own_size_and_its_routes_cut_it_at_1_to_1() {
    let dir = folder();
    // A room of 5760 x 1080: a third red, a third green, a third blue, and a white line one unit wide in the middle third.
    service(&dir, |f| {
        f["library"]["layouts"]["wide"] = json!({"id": "wide", "name": "wide", "width": 5760, "height": 1080,
            "boxes": [
                {"x": 0, "y": 0, "w": 1920, "h": 1080, "content": {"shape": [200, 30, 30, 255]}},
                {"x": 1920, "y": 0, "w": 1920, "h": 1080, "content": {"shape": [30, 200, 30, 255]}},
                {"x": 3840, "y": 0, "w": 1920, "h": 1080, "content": {"shape": [30, 30, 200, 255]}},
                {"x": 2020, "y": 0, "w": 1, "h": 1080, "content": {"shape": [255, 255, 255, 255]}}]});
        f["library"]["looks"]["service"]["screens"] = json!({"room": "wide"});
    });
    // A splitter's three outputs, each 1920 x 1080 and a third of the room.
    let third = |name: &str, n: u32, i: f64| {
        json!({"name": name, "display": format!("0610-a050-0000000{n}-{n}"), "width": 1920, "height": 1080,
               "routes": [part_of("room", i / 3.0, 1.0 / 3.0)]})
    };
    let outputs = json!([third("L", 1, 0.0), third("M", 2, 1.0), third("R", 3, 2.0)]);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let routes = json!({"outputs": outputs}).to_string();
    std::fs::write(dir.join("data/routes.json"), routes).unwrap();
    let (_daemon, port) = daemon(0, &dir);
    let _output = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.send(json!({"v": 1, "cmd": "go"}));
    app.until(|s| s["live"].is_object() && in_step(s));
    let file = |name: &str| dir.join(format!("{name}.ppm"));
    let (red, green, blue, white) = ([200, 30, 30], [30, 200, 30], [30, 30, 200], [255; 3]);
    shows_colours(&[
        (file("L"), (960, 540), red),
        (file("R"), (960, 540), blue),
        // The whole height: the room is not fitted into 1920 x 1080 first.
        (file("M"), (960, 4), green),
        (file("M"), (960, 1075), green),
        // One unit is one pixel: the line stands at 2020 - 1920 and is not smeared.
        (file("M"), (100, 540), white),
        (file("M"), (98, 540), green),
        (file("M"), (102, 540), green),
    ]);
}

#[test]
fn lay_07_a_canvas_over_8k_pixels_is_drawn_smaller_in_its_shape_and_said_once() {
    let dir = folder();
    // 16384 x 2160 has more pixels than 7680 x 4320: red on the left edge, blue on the right edge.
    service(&dir, |f| {
        f["library"]["layouts"]["huge"] = json!({"id": "huge", "name": "huge", "width": 16384, "height": 2160,
            "boxes": [
                {"x": 0, "y": 0, "w": 320, "h": 2160, "content": {"shape": [200, 30, 30, 255]}},
                {"x": 16064, "y": 0, "w": 320, "h": 2160, "content": {"shape": [30, 30, 200, 255]}}]});
        f["library"]["looks"]["service"]["screens"] = json!({"room": "huge"});
    });
    let outputs = json!([{"name": "A", "display": "0610-a050-00000001-1", "width": 1024, "height": 135,
                          "routes": [{"screen": "room", "part": null, "place": null}]}]);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let routes = json!({"outputs": outputs}).to_string();
    std::fs::write(dir.join("data/routes.json"), routes).unwrap();
    let (_daemon, port) = daemon(0, &dir);
    let _output = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.send(json!({"v": 1, "cmd": "go"}));
    let file = dir.join("A.ppm");
    // Never dark: the picture is there, in the canvas's shape, edge to edge.
    shows_colours(&[
        (file.clone(), (5, 67), [200, 30, 30]),
        (file.clone(), (1018, 67), [30, 30, 200]),
        (file, (512, 67), [0, 0, 0]),
    ]);
    let state = app.until(|s| lines(s).iter().any(|l| l.contains("16384 × 2160")));
    let said: Vec<&str> = lines(&state)
        .into_iter()
        .filter(|l| l.contains("16384 × 2160"))
        .collect();
    assert_eq!(said.len(), 1, "{said:?}");
}

#[test]
fn lay_07_a_screen_that_shows_a_zone_is_drawn_at_the_zones_size_at_1_to_1() {
    let dir = folder();
    // The room of 5760 x 1080 as above, with its middle third a zone; the stream shows that zone.
    service(&dir, |f| {
        f["library"]["layouts"]["wide"] = json!({"id": "wide", "name": "wide", "width": 5760, "height": 1080,
            "zones": [{"name": "Centre", "x": 1920, "y": 0, "w": 1920, "h": 1080}],
            "boxes": [
                {"x": 0, "y": 0, "w": 1920, "h": 1080, "content": {"shape": [200, 30, 30, 255]}},
                {"x": 1920, "y": 0, "w": 1920, "h": 1080, "content": {"shape": [30, 200, 30, 255]}},
                {"x": 3840, "y": 0, "w": 1920, "h": 1080, "content": {"shape": [30, 30, 200, 255]}},
                {"x": 100, "y": 0, "w": 1, "h": 1080, "zone": "Centre", "content": {"shape": [255, 255, 255, 255]}}]});
        f["library"]["looks"]["service"]["screens"] =
            json!({"room": "wide", "stream": {"zone": {"screen": "room", "zone": "Centre"}}});
    });
    let outputs = json!([{"name": "S", "display": "0610-a050-00000001-1", "width": 1920, "height": 1080,
                          "routes": [{"screen": "stream", "part": null, "place": null}]}]);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let routes = json!({"outputs": outputs}).to_string();
    std::fs::write(dir.join("data/routes.json"), routes).unwrap();
    let (_daemon, port) = daemon(0, &dir);
    let _output = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.send(json!({"v": 1, "cmd": "go"}));
    let file = dir.join("S.ppm");
    let (green, white) = ([30, 200, 30], [255; 3]);
    shows_colours(&[
        (file.clone(), (960, 4), green),
        (file.clone(), (960, 1075), green),
        (file.clone(), (4, 540), green),
        (file.clone(), (1915, 540), green),
        (file.clone(), (100, 540), white),
        (file.clone(), (98, 540), green),
        (file, (102, 540), green),
    ]);
}

/// The largest picture of a layout being edited (LAY-08): its real proportion inside 1920 x 1080.
const EDITED: (f64, f64) = (1920.0, 1080.0);

/// The size of the picture of a layout of `w` x `h` units.
fn edited_size(w: f64, h: f64) -> (u32, u32) {
    let scale = (EDITED.0 / w).min(EDITED.1 / h);
    (
        (w * scale).round().max(1.0) as u32,
        (h * scale).round().max(1.0) as u32,
    )
}

/// The size and the RGB pixels of a picture message.
fn decoded(message: &Value) -> ((u32, u32), Vec<u8>) {
    let text = message["png"].as_str().unwrap();
    let bytes = data_encoding::BASE64.decode(text.as_bytes()).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgb);
    pixels.truncate(info.buffer_size());
    ((info.width, info.height), pixels)
}

/// The next `layout_picture`, within `time`; anything else that comes first is passed by.
fn layout_picture(link: &mut Link, time: Duration) -> Value {
    let end = Instant::now() + time;
    loop {
        let left = end.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "no picture of the layout within {time:?}");
        link.0.get_ref().set_read_timeout(Some(left)).unwrap();
        let message = link.message();
        if message["type"] == "layout_picture" {
            link.0.get_ref().set_read_timeout(Some(LONG)).unwrap();
            return message;
        }
    }
}

/// A wide layout being edited: a green shape at `x` and a slide box.
fn wide(x: f64) -> Value {
    json!({"id": "wide", "name": "Wide", "width": 3840, "height": 1080,
        "boxes": [{"x": x, "y": 270, "w": 960, "h": 540, "content": {"shape": [0, 200, 0, 255]}},
                  {"x": 2880, "y": 140, "w": 800, "h": 800, "content": "slide"}]})
}

#[test]
fn lay_08_the_picture_of_a_change_of_a_layout_is_there_within_half_a_second_and_on_no_screen() {
    let dir = alone();
    service(&dir, |_| {});
    let (_daemon, port) = daemon(0, &dir);
    let output = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.until(in_step);
    app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": 0}));
    let state = app.until(|s| s["live"]["item"] == "song1" && in_step(s));
    output.shows(&state["screens"]["room"]);
    let screen = output.seen();
    for x in [0.0, 960.0, 1920.0] {
        let asked = Instant::now();
        app.send(json!({"v": 1, "cmd": "draw_layout", "layout": wide(x), "slide": null}));
        let picture = layout_picture(&mut app, LONG);
        let took = asked.elapsed();
        assert!(took < Duration::from_millis(500), "{took:?}");
        assert_eq!(picture["layout"], "wide");
        assert!(
            picture["id"].as_str().is_some_and(|id| !id.is_empty()),
            "{picture}"
        );
        // At its real proportion: 3840 x 1080 is 1920 x 540, half a unit a pixel.
        let ((w, h), pixels) = decoded(&picture);
        assert_eq!((w, h), (1920, 540));
        let at = |(px, py): (f64, f64)| {
            let i = 3 * (py as usize * w as usize + px as usize);
            [pixels[i], pixels[i + 1], pixels[i + 2]]
        };
        let (left, middle) = (x / 2.0, (x + 480.0) / 2.0);
        assert!(
            close(at((middle, 270.0)), [0, 200, 0]),
            "{x}: {:?}",
            at((middle, 270.0))
        );
        assert!(close(at((left + 4.0, 140.0)), [0, 200, 0]), "{x}");
        assert!(
            close(at((left + 4.0, 130.0)), [0, 0, 0]),
            "{x}: above the shape"
        );
        assert!(close(at((left + 476.0, 400.0)), [0, 200, 0]), "{x}");
        assert!(
            close(at((left + 476.0, 410.0)), [0, 0, 0]),
            "{x}: below the shape"
        );
        // The slide box has the fullest slide: some of its pixels are lit, none outside the two boxes but black.
        let lit = |x0: f64, x1: f64| {
            (x0 as u32..x1 as u32)
                .any(|px| (70..470).any(|py| at((f64::from(px), f64::from(py))) != [0, 0, 0]))
        };
        assert!(lit(1440.0, 1840.0), "{x}: no text");
        let free = if x < 1920.0 {
            (1440.0 - 2.0, 1440.0)
        } else {
            (0.0, 2.0)
        };
        assert!(!lit(free.0, free.1), "{x}");
    }
    // The screen never showed it.
    std::thread::sleep(Duration::from_millis(300));
    assert!(output.seen() == screen, "the screen changed");
}

#[test]
fn lay_10_the_picture_of_a_layout_being_edited_is_drawn_by_the_same_painter_at_its_proportion() {
    let dir = folder();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let output = output(listener.local_addr().unwrap().port(), &dir, &[]);
    let mut daemon = Link::output(&listener);
    daemon.next();
    let on = scene("On the screen");
    daemon.send(
        json!({"v": 1, "type": "scenes", "leading": "room", "screens": {
        "room": {"now": {"id": "a", "scene": on}, "next": null}}}),
    );
    output.shows(&on);
    for (w, h) in [
        (1920.0, 1080.0),
        (16384.0, 1080.0),
        (1080.0, 1920.0),
        (16.0, 16.0),
    ] {
        let edited = json!({"slide": {"width": w, "height": h, "safe": 0.05, "boxes": [
            {"x": w * 0.1, "y": h * 0.1, "w": w * 0.8, "h": h * 0.8, "text": "Being edited"}]}});
        let id = format!("e{w}x{h}");
        daemon
            .send(json!({"v": 1, "type": "draw_layout", "layout": "l", "id": id, "scene": edited}));
        let picture = layout_picture(&mut daemon, LONG);
        assert_eq!(
            (&picture["layout"], &picture["id"]),
            (&json!("l"), &json!(id))
        );
        let (size, pixels) = decoded(&picture);
        assert_eq!(size, edited_size(w, h), "{w} x {h}");
        let scene: Scene = serde_json::from_value(edited).unwrap();
        let drawing = Painter::new().draw(&scene, size.0 as u16, size.1 as u16);
        let wanted: Vec<u8> = drawing
            .pixels
            .chunks(4)
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
        assert!(pixels == wanted, "{w} x {h}: not the painter's picture");
    }
    // The screen still shows its scene, and the answer names nothing of the layout.
    assert!(output.seen() == drawn(&on), "the screen changed");
}

#[test]
fn lay_08_of_layouts_asked_quickly_the_newest_is_drawn_last() {
    let dir = folder();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let _output = output(listener.local_addr().unwrap().port(), &dir, &[]);
    let mut daemon = Link::output(&listener);
    daemon.next();
    for n in 1..=8 {
        let edited = scene(&format!("Change {n}"));
        daemon.send(json!({"v": 1, "type": "draw_layout", "layout": "l", "id": format!("e{n}"), "scene": edited}));
    }
    let mut seen = Vec::new();
    while seen.last() != Some(&json!("e8")) {
        seen.push(layout_picture(&mut daemon, LONG)["id"].clone());
    }
    // In the order asked, the last one last; those in between may be passed by.
    let numbers: Vec<u32> = seen
        .iter()
        .map(|id| id.as_str().unwrap()[1..].parse().unwrap())
        .collect();
    assert!(numbers.windows(2).all(|p| p[0] < p[1]), "{numbers:?}");
    daemon.silent(Duration::from_millis(300));
}

/// What the picture of a slide that is not on holds: its size inside 480 x 270, and the same painter's pixels.
fn slide_drawn(scene: &Value) -> ((u32, u32), Vec<u8>) {
    let scene: Scene = serde_json::from_value(scene.clone()).unwrap();
    let layer = scene.slide.as_ref().unwrap();
    let (w, h) = layer
        .view
        .as_ref()
        .map_or((layer.width, layer.height), |v| (v.w, v.h));
    let scale = (480.0 / f64::from(w)).min(270.0 / f64::from(h));
    let side = |v: f32| (f64::from(v) * scale).round().max(1.0) as u16;
    let drawing = Painter::new().draw(&scene, side(w), side(h));
    let rgb = drawing.pixels.chunks(4).flat_map(|p| [p[0], p[1], p[2]]);
    ((drawing.width.into(), drawing.height.into()), rgb.collect())
}

/// The next `slide_picture`; anything else that comes first is passed by.
fn slide_picture(link: &mut Link) -> Value {
    loop {
        let message = link.message();
        if message["type"] == "slide_picture" {
            return message;
        }
    }
}

fn ready(id: &str, scene: &Value) -> Value {
    json!({"id": id, "scene": scene})
}

#[test]
fn ui_08_the_pictures_of_slides_are_the_painters_small_ones_in_the_order_asked_and_on_no_screen() {
    let dir = folder();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let output = output(listener.local_addr().unwrap().port(), &dir, &[]);
    let mut daemon = Link::output(&listener);
    daemon.next();
    let on = scene("On the screen");
    daemon.send(
        json!({"v": 1, "type": "scenes", "leading": "room", "screens": {
        "room": {"now": {"id": "a", "scene": on}, "next": null}}}),
    );
    output.shows(&on);
    daemon.until(|m| m["on"] == json!({"room": "a"}));
    // A wide canvas, a tall one, and a zone of a wide one, as a leading screen may show it.
    let of = |w: f64, h: f64| {
        json!({"slide": {"width": w, "height": h, "safe": 0.05, "boxes": [
            {"x": w * 0.1, "y": h * 0.1, "w": w * 0.8, "h": h * 0.8, "text": "Not on"}]}})
    };
    let mut zone = of(3840.0, 1080.0);
    zone["slide"]["view"] = json!({"x": 1920.0, "y": 0.0, "w": 1920.0, "h": 1080.0});
    let asked = [
        ("s1", scene("The first"), (480, 270)),
        ("s2", of(5760.0, 1080.0), (480, 90)),
        ("s3", of(1080.0, 1920.0), (152, 270)),
        ("s4", zone, (480, 270)),
    ];
    let slides: Vec<Value> = asked.iter().map(|(id, s, _)| ready(id, s)).collect();
    daemon.send(json!({"v": 1, "type": "draw_slides", "slides": slides}));
    for (id, scene, size) in &asked {
        let picture = slide_picture(&mut daemon);
        assert_eq!((&picture["v"], &picture["id"]), (&json!(1), &json!(id)));
        let seen = decoded(&picture);
        assert_eq!(seen.0, *size, "{id}");
        assert!(
            seen == slide_drawn(scene),
            "{id}: not the painter's picture"
        );
    }
    // The screen still shows its scene, and the answer names nothing of the slides.
    daemon.silent(Duration::from_millis(300));
    assert!(output.seen() == drawn(&on), "the screen changed");
}

/// The real daemon between: each picture is what a click on that slide brings on the leading screen (LAY-10), also while
/// Go goes on, and Go does not wait for the pictures.
#[test]
fn ui_08_the_picture_of_a_slide_is_what_a_click_on_it_shows() {
    let dir = folder();
    service(&dir, |_| {});
    let (_daemon, port) = daemon(0, &dir);
    let output = output(port, &dir, &[]);
    let mut app = Link::app(port);
    app.until(in_step);
    app.send(json!({"v": 1, "cmd": "watch_slides", "item": "song1", "slides": [0, 1, 2, 3]}));
    let ids = app.until(|m| m["type"] == "slide_ids");
    let ids: Vec<Value> = ids["slides"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].clone())
        .collect();
    assert_eq!(ids[1], ids[3], "the chorus twice is one picture");
    app.send(json!({"v": 1, "cmd": "draw_slides", "ids": ids}));
    app.send(json!({"v": 1, "cmd": "slide", "item": "welcome", "index": 0}));
    let mut pictures = Vec::new();
    let mut live = Value::Null;
    while pictures.len() < 3 || live.is_null() {
        let message = app.message();
        if message["type"] == "slide_picture" {
            pictures.push(message);
        } else if message["live"]["item"] == "welcome" && in_step(&message) {
            live = message;
        }
    }
    output.shows(&live["screens"]["room"]);
    for (index, id) in ids.iter().enumerate().take(3) {
        app.send(json!({"v": 1, "cmd": "slide", "item": "song1", "index": index}));
        let state = app.until(|s| s["live"]["index"] == index && s["live"]["item"] == "song1");
        let picture = pictures.iter().find(|p| p["id"] == *id).unwrap();
        assert!(
            decoded(picture) == slide_drawn(&state["screens"]["room"]),
            "slide {index}"
        );
    }
}

#[test]
fn ui_08_newer_slides_take_the_place_of_those_not_drawn_yet() {
    let dir = folder();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let _output = output(listener.local_addr().unwrap().port(), &dir, &[]);
    let mut daemon = Link::output(&listener);
    daemon.next();
    // Slow ones: each is fitted with all the texts of a long item.
    let texts: Vec<String> = (0..40)
        .map(|n| format!("{n} {}", "a long line of the slide ".repeat(12)))
        .collect();
    let slow = |n: usize| {
        json!({"slide": {"width": 1920, "height": 1080, "safe": 0.05, "boxes": [
            {"x": 160, "y": 140, "w": 1600, "h": 800, "text": texts[n], "style": {"same_size": true, "fill_box": true},
             "same_size_as": texts}]}})
    };
    let many: Vec<Value> = (0..16)
        .map(|n| ready(&format!("old{n}"), &slow(n)))
        .collect();
    daemon.send(json!({"v": 1, "type": "draw_slides", "slides": many}));
    assert_eq!(slide_picture(&mut daemon)["id"], "old0");
    daemon.send(json!({"v": 1, "type": "draw_slides", "slides": [ready("new", &scene("New"))]}));
    let mut old = 0;
    while slide_picture(&mut daemon)["id"] != "new" {
        old += 1;
    }
    // Those on their way when the newer came, not the row.
    assert!(old < 8, "{old} of the old ones came first");
    daemon.silent(Duration::from_millis(500));
    // None wanted any more ends it too.
    daemon.send(json!({"v": 1, "type": "draw_slides", "slides": many}));
    assert_eq!(slide_picture(&mut daemon)["id"], "old0");
    daemon.send(json!({"v": 1, "type": "draw_slides", "slides": []}));
    daemon.send(json!({"v": 1, "type": "draw_slides", "slides": [ready("end", &scene("End"))]}));
    let mut old = 0;
    while slide_picture(&mut daemon)["id"] != "end" {
        old += 1;
    }
    assert!(old < 8, "{old} of the old ones came first");
}

#[test]
fn lay_08_a_layout_being_edited_goes_before_the_slides_that_wait() {
    let dir = folder();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let _output = output(listener.local_addr().unwrap().port(), &dir, &[]);
    let mut daemon = Link::output(&listener);
    daemon.next();
    let many: Vec<Value> = (0..16)
        .map(|n| {
            ready(
                &format!("s{n}"),
                &scene(&"a long line of the slide ".repeat(40 + n)),
            )
        })
        .collect();
    daemon.send(json!({"v": 1, "type": "draw_slides", "slides": many}));
    daemon.send(
        json!({"v": 1, "type": "draw_layout", "layout": "l", "id": "e", "scene": scene("Edited")}),
    );
    let (mut before, mut slides) = (None, 0);
    while slides < 16 {
        let message = daemon.message();
        match message["type"].as_str() {
            Some("layout_picture") => before = Some(slides),
            Some("slide_picture") => slides += 1,
            _ => {}
        }
    }
    assert!(
        before.is_some_and(|n| n < 8),
        "{before:?} slides came before the layout"
    );
}

/// FIX-89: the log is read while it is written, and a line goes into it in pieces.
#[test]
fn eng_06_a_line_of_the_log_that_is_half_written_is_not_read() {
    let dir = folder();
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let log = |text: &str| std::fs::write(dir.join("data/output.log"), text).unwrap();
    for half in [
        "the daemon runs as process ",
        "the daemon runs as process 12",
    ] {
        log(half);
        assert_eq!(daemons(&dir), [0; 0], "{half}");
    }
    log("the daemon runs as process 123\nthe daemon runs as process 4");
    assert_eq!(daemons(&dir), [123]);
}

/// FIX-89: what a failing test does, which ends wherever it is: all that ran for it stops, also the daemon that the
/// output started, and nothing starts again.
#[test]
fn eng_06_a_test_that_fails_leaves_no_program_running() {
    let dir = folder();
    service(&dir, |_| {});
    let mut watched = watched(&dir);
    let output = watched.started();
    watched.daemon.0.kill().unwrap();
    watched.daemon.0.wait().unwrap();
    let again = first_daemon(&dir);
    drop(watched);
    std::thread::sleep(Duration::from_millis(2500));
    let left: Vec<u32> = [output, again].into_iter().filter(|&p| end(p)).collect();
    assert!(left.is_empty(), "{left:?} of {output} and {again}");
    let log = output_log(&dir);
    assert_eq!(daemons(&dir), [again], "{log}");
    assert!(!log.contains("the output runs as process"), "{log}");
}
