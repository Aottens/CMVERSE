//! The CMVERSE daemon: holds the show and talks to the apps (`INTERFACE.md`).

mod server;
mod state;

use std::fmt::Display;
use std::io::Write;
use std::process::ExitCode;
use std::sync::mpsc::{sync_channel, SyncSender};
use std::time::Instant;

use cmverse_core::{Library, Service, Show};
use serde::Deserialize;
use server::Event;
use tungstenite::protocol::frame::Utf8Bytes;
use tungstenite::Message;

/// A log line. `eprintln!` panics when the pipe is gone, and whoever started us may be dead.
pub fn log(line: impl Display) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

#[derive(Deserialize)]
struct File {
    library: Library,
    service: Service,
}

fn load(path: Option<String>) -> Result<Show, String> {
    let (library, service) = match path {
        None => (Library::default(), Service::default()),
        Some(path) => {
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("Cannot read {path}: {e}"))?;
            let file: File =
                serde_json::from_str(&text).map_err(|e| format!("{path} is damaged: {e}"))?;
            (file.library, file.service)
        }
    };
    Show::new(library, service).map_err(|e| e.to_string())
}

/// Tell `who` (or everyone) something; an app whose queue is full or gone is let go.
fn send(clients: &mut Vec<(u64, SyncSender<Message>)>, who: Option<u64>, message: &Message) {
    clients.retain(|(id, queue)| {
        if who.is_some_and(|w| w != *id) {
            return true;
        }
        let kept = queue.try_send(message.clone()).is_ok();
        if !kept {
            log(format_args!("app {id} does not keep up or is gone: let go"));
        }
        kept
    });
}

fn main() -> ExitCode {
    let (mut port, mut file) = (7330u16, None);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let understood = match (arg.as_str(), args.next()) {
            ("--port", Some(n)) => n.parse().map(|n| port = n).is_ok(),
            ("--file", Some(path)) => {
                file = Some(path);
                true
            }
            _ => false,
        };
        if !understood {
            log("usage: cmverse-daemon [--port <n>] [--file <path>]");
            return ExitCode::from(2);
        }
    }
    let mut show = match load(file) {
        Ok(show) => show,
        Err(e) => {
            log(e);
            return ExitCode::from(1);
        }
    };
    let (events, rx) = sync_channel(256); // a flooding app waits in its own thread
    let addr = match server::start(port, events) {
        Ok(addr) => addr,
        Err(e) => {
            log(format_args!("Cannot listen on port {port}: {e}"));
            return ExitCode::from(1);
        }
    };
    let _ = writeln!(std::io::stdout(), "listening on {addr}");
    let _ = std::io::stdout().flush();

    let started = Instant::now();
    let mut clients = Vec::new();
    let mut last = Utf8Bytes::from(state::state(&show));
    for event in rx {
        match event {
            Event::Connected(id, queue) => {
                clients.push((id, queue));
                send(&mut clients, Some(id), &Message::Text(last.clone()));
            }
            Event::Gone(id) => clients.retain(|(c, _)| *c != id),
            Event::Message(id, message) => {
                let result = match &message {
                    Message::Text(text) => state::command(text.as_str()),
                    _ => Err("Send commands as JSON text, not as binary.".to_string()),
                };
                let now = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
                match result.and_then(|command| show.apply(now, command).map_err(|e| e.to_string()))
                {
                    Ok(()) => {
                        let now = Utf8Bytes::from(state::state(&show));
                        if now != last {
                            last = now;
                            send(&mut clients, None, &Message::Text(last.clone()));
                        }
                    }
                    Err(e) => send(&mut clients, Some(id), &Message::text(state::error(&e))),
                }
            }
        }
    }
    ExitCode::SUCCESS
}
