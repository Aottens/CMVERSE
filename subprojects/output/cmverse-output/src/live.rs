//! The output on the daemon's contract (`engine/INTERFACE.md`): it follows the scenes the daemon tells it and says what
//! is on, what is ready and what it cannot do (ENG-03, ENG-04, ENG-06, ENG-12). Threads: the link to the daemon, the
//! painter, the feed (made by the caller) and this loop, which owns the decisions and talks only through channels. A
//! thread that stops changes nothing on the screens: the feed goes on with the picture it has.

use std::fs::File;
use std::io::Write;
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use cmverse_core::{Scene, Scenes};
use serde_json::{json, Value};
use tungstenite::protocol::Role;
use tungstenite::{Message, WebSocket};

use crate::feed::Order;
use crate::follow::{Do, Follow};
use crate::gpu::{Gpu, Picture};
use crate::measure::Row;
use crate::paint::{make, renewing};
use crate::system;

/// Every screen is drawn at this size, as `show` does.
const SCREEN: (u16, u16) = (1920, 1080);
/// A peer that says nothing does not hold the link up longer than this.
const PATIENCE: Duration = Duration::from_secs(1);
const AGAIN: Duration = Duration::from_millis(250);

enum Event {
    /// A new connection; the loop writes on this half.
    Linked(WebSocket<TcpStream>),
    Lost,
    /// A text from the daemon, and when it came.
    Heard(String, f64),
    Drawn(String, Option<Picture>, Vec<String>),
    Row(Row),
    Said(String),
}

/// Starts the link, the painter and the loop, and returns. The feed is the caller's: `orders` goes to it, and its rows
/// and its lines come in as `rows` and `said`.
pub fn start(
    gpu: Arc<Gpu>,
    port: u16,
    told: Option<String>,
    orders: Sender<Order>,
    rows: Receiver<Row>,
    said: Receiver<String>,
    written: Option<File>,
) {
    let (events, from) = channel();
    let (jobs, work) = channel::<(String, Scene)>();
    let e = events.clone();
    std::thread::spawn(move || {
        let mut draw = renewing();
        for (id, scene) in work {
            let (picture, lines) = make(&mut draw, &gpu, &scene, SCREEN);
            if e.send(Event::Drawn(id, picture, lines)).is_err() {
                return;
            }
        }
    });
    let e = events.clone();
    std::thread::spawn(move || rows.iter().for_each(|r| drop(e.send(Event::Row(r)))));
    let e = events.clone();
    std::thread::spawn(move || said.iter().for_each(|l| drop(e.send(Event::Said(l)))));
    std::thread::spawn(move || link(port, &events));
    std::thread::spawn(move || Loop::new(told, orders, jobs, written).run(from));
}

/// The two halves of a connection: one reads (the link thread), one writes (the loop). The daemon never pings, so only
/// one side ever writes.
fn connect(port: u16) -> Result<(WebSocket<TcpStream>, WebSocket<TcpStream>), String> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let io = |e: std::io::Error| e.to_string();
    let stream = TcpStream::connect_timeout(&addr, PATIENCE).map_err(io)?;
    stream.set_nodelay(true).map_err(io)?;
    stream.set_write_timeout(Some(PATIENCE)).map_err(io)?;
    stream.set_read_timeout(Some(PATIENCE)).map_err(io)?;
    let half = stream.try_clone().map_err(io)?;
    let (reader, _) = tungstenite::client(format!("ws://127.0.0.1:{port}/output"), stream)
        .map_err(|e| e.to_string())?;
    reader.get_ref().set_read_timeout(None).map_err(io)?;
    Ok((reader, WebSocket::from_raw_socket(half, Role::Client, None)))
}

/// Connects, for ever. Nothing about a loss is for the operator (ENG-06).
fn link(port: u16, events: &Sender<Event>) {
    loop {
        // Whatever goes wrong costs one connection and never the next one.
        let _ = catch_unwind(AssertUnwindSafe(|| listen(port, events)));
        if events.send(Event::Lost).is_err() {
            return;
        }
        std::thread::sleep(AGAIN);
    }
}

/// One connection, until it is lost.
fn listen(port: u16, events: &Sender<Event>) {
    let Ok((mut reader, writer)) = connect(port) else {
        return;
    };
    let mut going = events.send(Event::Linked(writer)).is_ok();
    while going {
        going = match reader.read() {
            Ok(Message::Text(text)) => events
                .send(Event::Heard(text.to_string(), system::now()))
                .is_ok(),
            Ok(_) => true,
            Err(_) => false,
        };
    }
}

struct Loop {
    follow: Follow<Picture>,
    orders: Sender<Order>,
    jobs: Sender<(String, Scene)>,
    writer: Option<WebSocket<TcpStream>>,
    sent: Option<String>,
    /// When the last scenes came: the Go that the slides to be shown now belong to.
    asked: f64,
    /// The rows that brought a picture, written as they come: `asked,handed,shown` (ENG-03).
    written: Option<File>,
}

impl Loop {
    fn new(
        told: Option<String>,
        orders: Sender<Order>,
        jobs: Sender<(String, Scene)>,
        written: Option<File>,
    ) -> Loop {
        Loop {
            follow: Follow::new(told),
            orders,
            jobs,
            writer: None,
            sent: None,
            asked: 0.0,
            written,
        }
    }

    fn run(mut self, events: Receiver<Event>) {
        for event in events {
            let todo = match event {
                Event::Linked(writer) => {
                    (self.writer, self.sent) = (Some(writer), None);
                    vec![]
                }
                Event::Lost => {
                    self.writer = None;
                    vec![]
                }
                Event::Heard(text, at) => self.heard(&text, at),
                Event::Drawn(id, picture, lines) => self.follow.drawn(&id, picture, lines),
                Event::Row(row) => {
                    // Before the answer that says it is on, so whoever waits for that finds the line.
                    if let (Some(file), Some(_)) = (&mut self.written, &row.scene) {
                        let line = format!("{:.6},{:.6},{:.6}\n", row.asked, row.handed, row.shown);
                        if file.write_all(line.as_bytes()).is_err() {
                            self.written = None;
                        }
                    }
                    self.follow.handed(row.handed, row.scene.as_deref());
                    vec![]
                }
                Event::Said(line) => {
                    self.follow.trouble(system::now(), line);
                    vec![]
                }
            };
            for each in todo {
                // The feed or the painter gone changes nothing on the screens.
                let _ = match each {
                    Do::Draw(r) => self.jobs.send((r.id, r.scene)).is_ok(),
                    Do::Show(scene, picture) => {
                        let asked = self.asked;
                        let order = Order::Show {
                            picture,
                            asked,
                            scene,
                        };
                        self.orders.send(order).is_ok()
                    }
                };
            }
            self.tell();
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
                    return self.follow.scenes(scenes);
                }
                Err(_) => self.follow.garbled(),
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
        let answer = self.follow.answer();
        let text = json!({"v": 1, "type": "output", "on": answer.on, "ready": answer.ready, "failed": answer.failed})
            .to_string();
        let Some(writer) = &mut self.writer else {
            return;
        };
        if self.sent.as_ref() == Some(&text) {
            return;
        }
        if writer.send(Message::text(text.clone())).is_ok() {
            self.sent = Some(text);
        } else {
            let _ = writer.get_ref().shutdown(Shutdown::Both);
            self.writer = None;
        }
    }
}
