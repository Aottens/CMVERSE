//! The CMVERSE daemon: holds the show and talks to the apps (`INTERFACE.md`).

mod save;
mod server;
mod state;

use std::fmt::Display;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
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

/// The service and library of the file, or the operator's line when it cannot be used.
fn read_file(path: &str) -> Result<(Library, Service), String> {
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
    Show::new(file.library.clone(), file.service.clone())
        .map_err(|e| format!("The file “{path}” cannot be used: {e}"))?;
    Ok((file.library, file.service))
}

/// The show and the operator's lines about what could not be used: the daemon runs on. What was saved wins
/// over the service of the file, unless the file holds another service (ENG-08).
fn load(path: Option<&str>, data: &Path) -> Result<(Show, Vec<String>), String> {
    let mut lines = Vec::new();
    let file = match path.map(read_file) {
        Some(Ok(file)) => Some(file),
        Some(Err(line)) => {
            lines.push(line);
            None
        }
        None => None,
    };
    let saved = save::read(data).unwrap_or_else(|line| {
        lines.push(line);
        None
    });
    let fresh = |file: Option<(Library, Service)>| {
        let (library, service) = file.unwrap_or_default();
        Show::new(library, service).map_err(|e| e.to_string())
    };
    let show = match saved {
        Some((service, air)) if file.as_ref().is_none_or(|(_, f)| f.id == service.id) => {
            let library = file.clone().unwrap_or_default().0;
            match Show::restore(library, service, air) {
                Ok(show) => show,
                Err(e) => {
                    lines.push(save::damaged(data, e));
                    fresh(file)?
                }
            }
        }
        _ => fresh(file)?,
    };
    Ok((show, lines))
}

/// Where what is on is saved, unless `--data` says otherwise.
fn default_data() -> PathBuf {
    let var = |name| std::env::var_os(name).map(PathBuf::from);
    let found = if cfg!(target_os = "macos") {
        var("HOME").map(|home| home.join("Library/Application Support/CMVERSE"))
    } else if cfg!(windows) {
        var("APPDATA").map(|dir| dir.join("CMVERSE"))
    } else {
        var("HOME").map(|home| home.join(".local/share/CMVERSE"))
    };
    found.unwrap_or_else(|| std::env::temp_dir().join("CMVERSE"))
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
    let (mut port, mut file, mut data) = (7330u16, None, default_data());
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let understood = match (arg.as_str(), args.next()) {
            ("--port", Some(n)) => n.parse().map(|n| port = n).is_ok(),
            ("--file", Some(path)) => {
                file = Some(path);
                true
            }
            ("--data", Some(path)) => {
                data = PathBuf::from(path);
                true
            }
            _ => false,
        };
        if !understood {
            log("usage: cmverse-daemon [--port <n>] [--file <path>] [--data <folder>]");
            return ExitCode::from(2);
        }
    }
    let (events, rx) = sync_channel(256); // a flooding app waits in its own thread
    let addr = match server::start(port, events.clone()) {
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
    // The port is the lock: only now may this daemon touch the saved file.
    let (mut show, lines) = match load(file.as_deref(), &data) {
        Ok(loaded) => loaded,
        Err(e) => {
            log(e);
            return ExitCode::from(1);
        }
    };
    let saver = match save::start(data.clone(), events) {
        Ok(saver) => Some(saver),
        Err(e) => {
            log(format_args!("cannot start the saver: {e}"));
            None
        }
    };
    let saving = save::failing_line(&data);
    let (mut failing, mut handed) = (false, None::<String>);
    let _ = writeln!(std::io::stdout(), "listening on {addr}");
    let _ = std::io::stdout().flush();

    let started = Instant::now();
    let mut clients = Vec::new();
    let mut last = Utf8Bytes::from("");
    let mut refused: Option<String> = None;
    // A first event of nothing happening gives the saver its first text and `last` its first state.
    for event in std::iter::once(Event::Saving(false)).chain(rx) {
        match event {
            Event::Connected(id, queue) => {
                clients.push((id, queue));
                send(&mut clients, Some(id), &Message::Text(last.clone()));
                continue;
            }
            Event::Gone(id) => {
                clients.retain(|(c, _)| *c != id);
                continue;
            }
            Event::Saving(now) => failing = now,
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
            }
        }
        // One place for what a change leads to: the saver gets the new text, the apps the new state.
        if let Some(text) = save::text(&show).filter(|t| handed.as_ref() != Some(t)) {
            let sent = saver.as_ref().is_some_and(|s| s.send(text.clone()).is_ok());
            failing |= !sent;
            handed = Some(text);
        }
        let mut all = lines.clone();
        all.extend(failing.then(|| saving.clone()));
        let now = Utf8Bytes::from(state::state(&show, &all, refused.as_deref()));
        if now != last {
            last = now;
            send(&mut clients, None, &Message::Text(last.clone()));
        }
    }
    ExitCode::SUCCESS
}
