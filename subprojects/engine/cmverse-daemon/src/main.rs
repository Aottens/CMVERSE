//! The CMVERSE daemon: holds the show and talks to the apps (`INTERFACE.md`).

mod server;
mod state;

use std::fmt::Display;
use std::io::{ErrorKind, Write};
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

/// The show from the file, and the operator's line when the file cannot be used: the daemon runs on.
fn load(path: Option<&str>) -> Result<(Show, Option<String>), String> {
    let read = |path: &str| -> Result<(Library, Service), String> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            log(format_args!("{path}: {e}"));
            if e.kind() == ErrorKind::NotFound {
                format!("The file “{path}” does not exist.")
            } else {
                format!("The file “{path}” cannot be read.")
            }
        })?;
        let file: File = serde_json::from_str(&text).map_err(|e| {
            log(format_args!("{path}: {e}"));
            format!("The file “{path}” is damaged.")
        })?;
        Ok((file.library, file.service))
    };
    let used = path.map(|path| {
        let (library, service) = read(path)?;
        Show::new(library, service).map_err(|e| format!("The file “{path}” cannot be used: {e}"))
    });
    match used {
        Some(Ok(show)) => Ok((show, None)),
        Some(Err(line)) => Ok((empty()?, Some(line))),
        None => Ok((empty()?, None)),
    }
}

fn empty() -> Result<Show, String> {
    Show::new(Library::default(), Service::default()).map_err(|e| e.to_string())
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
    let (mut show, file_line) = match load(file.as_deref()) {
        Ok(loaded) => loaded,
        Err(e) => {
            log(e);
            return ExitCode::from(1);
        }
    };
    let (events, rx) = sync_channel(256); // a flooding app waits in its own thread
    let addr = match server::start(port, events) {
        Ok(addr) => addr,
        Err(e) => {
            if e.kind() == ErrorKind::AddrInUse {
                log(format_args!(
                    "Port {port} is in use already: is CMVERSE running?"
                ));
            } else {
                log(format_args!("Cannot listen on port {port}: {e}"));
            }
            return ExitCode::from(1);
        }
    };
    let _ = writeln!(std::io::stdout(), "listening on {addr}");
    let _ = std::io::stdout().flush();

    let started = Instant::now();
    let mut clients = Vec::new();
    let mut last = Utf8Bytes::from(state::state(&show, file_line.as_deref(), None));
    let mut refused;
    for event in rx {
        match event {
            Event::Connected(id, queue) => {
                clients.push((id, queue));
                send(&mut clients, Some(id), &Message::Text(last.clone()));
            }
            Event::Gone(id) => clients.retain(|(c, _)| *c != id),
            Event::Message(id, message) => {
                let command = match &message {
                    Message::Text(text) => state::command(text.as_str()),
                    _ => Err("Send commands as JSON text, not as binary.".to_string()),
                };
                let command = match command {
                    Ok(command) => command,
                    // A fault of the app, not of the show: the operator hears nothing.
                    Err(e) => {
                        send(&mut clients, Some(id), &Message::text(state::error(&e)));
                        continue;
                    }
                };
                let now = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
                refused = show.apply(now, command).err().map(|e| e.to_string());
                let now = Utf8Bytes::from(state::state(
                    &show,
                    file_line.as_deref(),
                    refused.as_deref(),
                ));
                if now != last {
                    last = now;
                    send(&mut clients, None, &Message::Text(last.clone()));
                }
            }
        }
    }
    ExitCode::SUCCESS
}
