//! A fake output program for the daemon's tests of the watch (ENG-05, ENG-06, ENG-07). It takes the arguments the
//! daemon gives the real one, `live --port N`, then its own: `--memory FILE` says where it writes what it shows,
//! `--crash` ends it at once, as a program that cannot start, and `--stubborn` lets it ignore *Quit*. It holds what the
//! contract asks an output to hold, draws nothing and connects again for ever, as the real one.
//!
//! `FILE` holds `{"pid": …, "on": {…}, "beat": n}`, written whole every 50 ms, so a beat that stands still is a
//! program that stopped. `FILE.starts` gets its process id, one line per start. Unlike the real one it ends when it has
//! found no daemon for 5 s, so that a test leaves nothing running.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::io::{ErrorKind, Write};
use std::net::TcpStream;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};
use tungstenite::{Message, WebSocket};

struct Held {
    on: Map<String, Value>,
    ready: Vec<Value>,
    beat: u64,
}

fn write(file: &Path, held: &mut Held) {
    held.beat += 1;
    let text = json!({"pid": std::process::id(), "on": held.on, "beat": held.beat}).to_string();
    let tmp = file.with_extension("tmp");
    // A reader on Windows may hold the file for a moment: the next beat writes it again.
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, file);
    }
}

fn say(ws: &mut WebSocket<TcpStream>, held: &Held) -> bool {
    let answer =
        json!({"v": 1, "type": "output", "on": held.on, "ready": held.ready, "failed": []});
    ws.send(Message::text(answer.to_string())).is_ok()
}

/// Does what the daemon asks: a `now` of null leaves the picture, a screen that is not named goes.
fn take(held: &mut Held, scenes: &Value) {
    let Some(screens) = scenes["screens"].as_object() else {
        return;
    };
    held.on.retain(|name, _| screens.contains_key(name));
    for (name, screen) in screens {
        if let Some(id) = screen["now"]["id"].as_str() {
            held.on.insert(name.clone(), json!(id));
        }
    }
    held.ready = screens
        .values()
        .filter(|s| s["next"]["id"].is_string())
        .map(|s| s["next"]["id"].clone())
        .collect();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let value = |flag: &str| {
        let at = args.iter().position(|a| a == flag)?;
        args.get(at + 1).cloned()
    };
    let has = |flag: &str| args.iter().any(|a| a == flag);
    assert_eq!(args.get(1).map(String::as_str), Some("live"), "{args:?}");
    let port: u16 = value("--port").unwrap().parse().unwrap();
    let file = value("--memory").unwrap();
    let file = Path::new(&file);
    let mut starts = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("{}.starts", file.display()))
        .unwrap();
    writeln!(starts, "{}", std::process::id()).unwrap();
    drop(starts);
    if has("--crash") {
        std::process::exit(1);
    }
    let mut held = Held {
        on: Map::new(),
        ready: Vec::new(),
        beat: 0,
    };
    let mut alone = Instant::now();
    loop {
        write(file, &mut held);
        let Ok(stream) = TcpStream::connect(("127.0.0.1", port)) else {
            if alone.elapsed() > Duration::from_secs(5) {
                std::process::exit(0);
            }
            std::thread::sleep(Duration::from_millis(50));
            continue;
        };
        stream
            .set_read_timeout(Some(Duration::from_millis(50)))
            .unwrap();
        let Ok((mut ws, _)) = tungstenite::client("ws://127.0.0.1/output", stream) else {
            continue;
        };
        if !say(&mut ws, &held) {
            continue;
        }
        loop {
            alone = Instant::now();
            write(file, &mut held);
            let text = match ws.read() {
                Ok(Message::Text(text)) => text,
                Ok(_) => continue,
                Err(tungstenite::Error::Io(e))
                    if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
                {
                    continue
                }
                Err(_) => break, // lost: connect again, and keep what is on
            };
            let message: Value = serde_json::from_str(&text).unwrap_or_default();
            match message["type"].as_str() {
                Some("quit") if !has("--stubborn") => std::process::exit(0),
                Some("scenes") => {
                    take(&mut held, &message);
                    write(file, &mut held);
                    if !say(&mut ws, &held) {
                        break;
                    }
                }
                _ => {}
            }
        }
    }
}
