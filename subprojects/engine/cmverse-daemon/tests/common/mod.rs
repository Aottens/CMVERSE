//! What the tests of the real program share: the daemon as a process, and an app on a socket. After CMDMX's
//! (`cmdmx-daemon/tests/client_loss.rs`).

#![allow(dead_code)] // each test file uses its own part of it

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tungstenite::{Message, WebSocket};

pub fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/service.json")
}

/// The fixture after `change`, in a file of its own.
pub fn changed(name: &str, change: impl FnOnce(&mut Value)) -> PathBuf {
    let mut file: Value =
        serde_json::from_str(&std::fs::read_to_string(fixture()).unwrap()).unwrap();
    change(&mut file);
    written(name, &file.to_string())
}

pub fn written(name: &str, text: &str) -> PathBuf {
    let path = folder().join(name);
    std::fs::write(&path, text).unwrap();
    path
}

/// An empty folder, another one each time.
pub fn folder() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cmverse-daemon-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The real program on a free port, killed when the test ends: to it that is a power cut.
pub struct Daemon {
    child: Child,
    pub addr: SocketAddr,
}

impl Daemon {
    /// One that never ran before.
    pub fn start(file: &Path) -> Daemon {
        Daemon::start_in(&folder(), Some(file))
    }

    /// One that finds in `data` what the last one there saved.
    pub fn start_in(data: &Path, file: Option<&Path>) -> Daemon {
        Daemon::run(0, data, file, &[])
    }

    /// On `port`, 0 for a free one, with `more` arguments.
    pub fn run(port: u16, data: &Path, file: Option<&Path>, more: &[&OsStr]) -> Daemon {
        Daemon::run_into(port, data, file, more, Stdio::piped())
    }

    /// The same, with its log going to `log`; a pipe is closed at once.
    pub fn run_into(
        port: u16,
        data: &Path,
        file: Option<&Path>,
        more: &[&OsStr],
        log: Stdio,
    ) -> Daemon {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cmverse-daemon"));
        command
            .args(["--port", &port.to_string(), "--data"])
            .arg(data);
        if let Some(file) = file {
            command.arg("--file").arg(file);
        }
        command.args(more);
        let mut child = command.stdout(Stdio::piped()).stderr(log).spawn().unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        // Both pipes close here, as when the process that started the daemon dies: it must not mind.
        drop(child.stderr.take());
        let addr = line
            .trim()
            .strip_prefix("listening on ")
            .unwrap_or_else(|| panic!("the daemon said “{line}”"))
            .parse()
            .unwrap();
        Daemon { child, addr }
    }

    pub fn app(&self) -> App {
        self.connect("/")
    }

    pub fn output(&self) -> Output {
        Output {
            link: self.connect("/output"),
            on: BTreeMap::new(),
            ready: Vec::new(),
            failed: Vec::new(),
        }
    }

    fn connect(&self, path: &str) -> App {
        let stream = TcpStream::connect(self.addr).unwrap();
        // Shorter than the 2 s the daemon may wait for one app, so that another app's wait is seen.
        stream
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let url = format!("ws://127.0.0.1{path}");
        App(tungstenite::client(url, stream).unwrap().0)
    }
}

impl Daemon {
    /// Its exit code, when it ended by itself within `time`.
    pub fn ended(&mut self, time: Duration) -> Option<i32> {
        let end = Instant::now() + time;
        while Instant::now() < end {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status.code();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        None
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct App(pub WebSocket<TcpStream>);

impl App {
    pub fn next(&mut self) -> Value {
        let message = self.0.read().expect("a message in the time set for it");
        let message: Value = serde_json::from_str(message.to_text().unwrap()).unwrap();
        assert_eq!(message["v"], 1, "{message}");
        message
    }

    pub fn state(&mut self) -> Value {
        let message = self.next();
        assert_eq!(message["type"], "state", "{message}");
        message
    }

    /// The first state that `wanted` is true for, within `time`. Pictures (UI-11) are passed by.
    pub fn until(&mut self, time: Duration, wanted: impl Fn(&Value) -> bool) -> Value {
        let end = Instant::now() + time;
        self.0.get_ref().set_read_timeout(Some(time)).unwrap();
        loop {
            let state = self.next();
            if state["type"] == "picture" {
                continue;
            }
            assert_eq!(state["type"], "state", "{state}");
            if wanted(&state) {
                self.0
                    .get_ref()
                    .set_read_timeout(Some(Duration::from_secs(1)))
                    .unwrap();
                return state;
            }
            assert!(Instant::now() < end, "not within {time:?}: {state}");
        }
    }

    pub fn error(&mut self) -> String {
        let message = self.next();
        assert_eq!(message["type"], "error", "{message}");
        message["message"].as_str().unwrap().to_string()
    }

    pub fn text(&mut self, text: &str) {
        self.0.send(Message::text(text)).unwrap();
    }

    pub fn send(&mut self, mut command: Value) {
        command["v"] = json!(1);
        self.text(&command.to_string());
    }

    /// The state after a command that changes something.
    pub fn after(&mut self, command: Value) -> Value {
        self.send(command);
        self.state()
    }

    /// Nothing was said since the last message: the next one is the answer to something that is no command.
    pub fn nothing_said(&mut self) {
        self.text("are you there");
        self.error();
    }
}

/// A small fake output: it holds what the contract asks an output to hold, and draws nothing.
pub struct Output {
    pub link: App,
    /// Screen to the id of the scene that is on.
    pub on: BTreeMap<String, String>,
    pub ready: Vec<String>,
    pub failed: Vec<String>,
}

impl Output {
    /// Its whole state, as it is sent first thing and after every change.
    pub fn say(&mut self) {
        let failed: Vec<Value> = self.failed.iter().map(|t| json!({"text": t})).collect();
        self.link
            .send(json!({"type": "output", "on": self.on, "ready": self.ready, "failed": failed}));
    }

    pub fn scenes(&mut self) -> Value {
        let message = self.link.next();
        assert_eq!(message["type"], "scenes", "{message}");
        message
    }

    /// Does what the daemon asks: a `now` of null leaves the picture, a screen that is not named goes.
    pub fn take(&mut self, scenes: &Value) {
        let id = |scene: &Value| scene["id"].as_str().map(String::from);
        let screens = scenes["screens"].as_object().unwrap();
        self.on.retain(|name, _| screens.contains_key(name));
        for (name, screen) in screens {
            if let Some(id) = id(&screen["now"]) {
                self.on.insert(name.clone(), id);
            }
        }
        self.ready = screens.values().filter_map(|s| id(&s["next"])).collect();
    }

    pub fn follow(&mut self) -> Value {
        let scenes = self.scenes();
        self.take(&scenes);
        self.say();
        scenes
    }

    /// The daemon says nothing for this long.
    pub fn silent(&mut self, time: Duration) {
        let set = |s: &TcpStream, time| s.set_read_timeout(Some(time)).unwrap();
        set(self.link.0.get_ref(), time);
        let heard = self.link.0.read();
        assert!(heard.is_err(), "{heard:?}");
        set(self.link.0.get_ref(), Duration::from_secs(1));
    }
}

/// What is wrong, as the operator reads it.
pub fn lines(state: &Value) -> Vec<&str> {
    let messages = state["messages"].as_array().expect("a list of messages");
    messages
        .iter()
        .map(|m| m["text"].as_str().unwrap())
        .collect()
}

/// The text of the slide on a screen.
pub fn on(state: &Value, screen: &str) -> String {
    let text = &state["screens"][screen]["slide"]["boxes"][0]["text"];
    text.as_str()
        .unwrap_or_else(|| panic!("nothing on {screen}: {state}"))
        .to_string()
}

/// How long a test on the real program waits for what comes on the disk. No limit of a criterion: the disk of a shared
/// CI machine stalls for up to a second on one file (measured on Windows, FIX-65). That the daemon itself saves within
/// ENG-08's and OUT-13's second is tested in `save.rs`, with a disk of the test's own.
pub const DISK: Duration = Duration::from_secs(20);

/// Does something to a file or folder that the daemon also uses, as soon as the system lets it. Windows refuses to rename,
/// remove or hold what another program has open, if only for a moment: the daemon at its work, a virus scanner (FIX-75).
pub fn on_disk<T>(what: &str, mut act: impl FnMut() -> std::io::Result<T>) -> T {
    let start = Instant::now();
    loop {
        match act() {
            Ok(done) => return done,
            Err(e) => assert!(start.elapsed() < DISK, "{what}: {e}"),
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Waits until `slide` is the saved place.
pub fn saved_at(data: &Path, slide: &Value) {
    let saved = || -> Option<Value> {
        serde_json::from_slice(&std::fs::read(data.join("live.json")).ok()?).ok()
    };
    let start = Instant::now();
    while saved().is_none_or(|s| s["air"]["live"]["slide"] != *slide) {
        assert!(start.elapsed() < DISK, "not saved: {:?}", saved());
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The fake output program (`examples/fake_output.rs`), which `cargo test` builds beside the daemon.
pub fn fake_program() -> PathBuf {
    let daemon = Path::new(env!("CARGO_BIN_EXE_cmverse-daemon"));
    let name = format!("fake_output{}", std::env::consts::EXE_SUFFIX);
    let program = daemon.parent().unwrap().join("examples").join(name);
    assert!(
        program.exists(),
        "{} is not built: run all of `cargo test`, or `cargo build --example fake_output` first",
        program.display()
    );
    program
}

/// What the fake output program wrote in `file` last: its process id, what it shows and a beat that goes up
/// while it runs.
pub fn shown(file: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

/// The process ids of the fake output programs that were started with `file`, in order.
pub fn starts(file: &Path) -> Vec<u32> {
    let text = std::fs::read_to_string(format!("{}.starts", file.display())).unwrap_or_default();
    text.lines().filter_map(|l| l.trim().parse().ok()).collect()
}

/// The first of what the fake output wrote in `file` that `wanted` is true for, within `time`.
pub fn shown_until(file: &Path, time: Duration, wanted: impl Fn(&Value) -> bool) -> Value {
    let end = Instant::now() + time;
    loop {
        if let Some(shown) = shown(file).filter(|s| wanted(s)) {
            return shown;
        }
        assert!(
            Instant::now() < end,
            "not within {time:?}: {:?}",
            shown(file)
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Ends a process at once, as a crash does.
pub fn kill(pid: u32) {
    let status = if cfg!(windows) {
        Command::new("taskkill")
            .args(["/F", "/PID", &pid.to_string()])
            .stdout(Stdio::null())
            .status()
    } else {
        Command::new("kill").args(["-9", &pid.to_string()]).status()
    };
    assert!(
        status.unwrap().success(),
        "process {pid} could not be killed"
    );
}

/// A program that writes its beat in `file` has stopped: the beat does not go up any more.
pub fn stopped(file: &Path) -> bool {
    let beat = |f| shown(f).map(|s| s["beat"].clone());
    let before = beat(file);
    std::thread::sleep(Duration::from_millis(500));
    before == beat(file)
}

/// The library in `data` as one value: `{"songs": {id: song}, "services": …, "layouts": …, "looks": …, "gone": [id, …]}`,
/// read as another program would; none while it cannot be read.
pub fn library(data: &Path) -> Option<Value> {
    use rusqlite::{Connection, OpenFlags};
    let db = Connection::open_with_flags(
        data.join("library.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .ok()?;
    let mut all = json!({});
    for table in ["songs", "services", "layouts", "looks"] {
        let mut rows = serde_json::Map::new();
        let mut query = db.prepare(&format!("SELECT id, body FROM {table}")).ok()?;
        let found = query
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .ok()?;
        for row in found {
            let (id, body) = row.ok()?;
            rows.insert(id, serde_json::from_str(&body).ok()?);
        }
        all[table] = Value::Object(rows);
    }
    let mut query = db.prepare("SELECT id FROM gone ORDER BY id").ok()?;
    let gone: Vec<String> = query
        .query_map([], |row| row.get(0))
        .ok()?
        .collect::<Result<_, _>>()
        .ok()?;
    all["gone"] = json!(gone);
    Some(all)
}
