//! What the tests of the real program share: the daemon as a process, and an app on a socket. After CMDMX's
//! (`cmdmx-daemon/tests/client_loss.rs`).

#![allow(dead_code)] // each test file uses its own part of it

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
        let mut command = Command::new(env!("CARGO_BIN_EXE_cmverse-daemon"));
        command.args(["--port", "0", "--data"]).arg(data);
        if let Some(file) = file {
            command.arg("--file").arg(file);
        }
        let mut child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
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
        let stream = TcpStream::connect(self.addr).unwrap();
        // Shorter than the 2 s the daemon may wait for one app, so that another app's wait is seen.
        stream
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        App(tungstenite::client("ws://127.0.0.1/", stream).unwrap().0)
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
        let message = self.0.read().expect("a message within a second");
        let message: Value = serde_json::from_str(message.to_text().unwrap()).unwrap();
        assert_eq!(message["v"], 1, "{message}");
        message
    }

    pub fn state(&mut self) -> Value {
        let message = self.next();
        assert_eq!(message["type"], "state", "{message}");
        message
    }

    /// The first state that `wanted` is true for, within `time`.
    pub fn until(&mut self, time: Duration, wanted: impl Fn(&Value) -> bool) -> Value {
        let end = Instant::now() + time;
        self.0.get_ref().set_read_timeout(Some(time)).unwrap();
        loop {
            let state = self.state();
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
