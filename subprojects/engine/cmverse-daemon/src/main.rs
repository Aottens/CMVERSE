//! The CMVERSE daemon: holds the show and talks to the apps (`INTERFACE.md`).

mod output;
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

/// An app, or an output when `output` is there.
struct Client {
    id: u64,
    queue: SyncSender<Message>,
    /// What the output said last and the scenes it was sent last.
    output: Option<Heard>,
}

#[derive(Default)]
struct Heard {
    answer: Option<output::Answer>,
    told: Option<String>,
}

/// Give each client the message `say` has for it, if any; one whose queue is full or gone is let go.
fn tell(clients: &mut Vec<Client>, mut say: impl FnMut(&mut Client) -> Option<Message>) {
    clients.retain_mut(|c| {
        let Some(message) = say(c) else { return true };
        let kept = c.queue.try_send(message).is_ok();
        if !kept {
            log(format_args!(
                "client {} does not keep up or is gone: let go",
                c.id
            ));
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
    let mut clients: Vec<Client> = Vec::new();
    let mut last = Utf8Bytes::from("");
    let mut refused: Option<String> = None;
    // A first event of nothing happening gives the saver its first text and `last` its first state.
    for event in std::iter::once(Event::Saving(false)).chain(rx) {
        match event {
            Event::Connected(id, is_output, queue) => {
                let output = is_output.then(Heard::default);
                clients.push(Client { id, queue, output });
                // An output hears nothing until it has said what is on.
                tell(&mut clients, |c| {
                    (c.id == id && c.output.is_none()).then(|| Message::Text(last.clone()))
                });
                continue;
            }
            Event::Gone(id) => clients.retain(|c| c.id != id),
            Event::Saving(now) => failing = now,
            Event::Message(id, message) => {
                let is_output = clients.iter().any(|c| c.id == id && c.output.is_some());
                let text = match &message {
                    Message::Text(text) => Ok(text.as_str()),
                    _ => Err("Send JSON as text, not as binary.".to_string()),
                };
                let wrong = if is_output {
                    match text.and_then(output::answer) {
                        Ok(answer) => {
                            let heard = clients.iter_mut().find(|c| c.id == id);
                            if let Some(heard) = heard.and_then(|c| c.output.as_mut()) {
                                heard.answer = Some(answer);
                            }
                            None
                        }
                        Err(e) => Some(e),
                    }
                } else {
                    match text.and_then(state::command) {
                        Ok(command) => {
                            let now =
                                u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
                            refused = show.apply(now, command).err().map(|e| e.to_string());
                            None
                        }
                        Err(e) => Some(e),
                    }
                };
                if let Some(e) = wrong {
                    // A fault of the sender, not of the show: the operator hears nothing.
                    tell(&mut clients, |c| {
                        (c.id == id).then(|| Message::text(state::error(&e)))
                    });
                    continue;
                }
            }
        }
        // One place for what a change leads to: the saver gets the new text, the outputs the new scenes and
        // then the apps the new state.
        if let Some(text) = save::text(&show).filter(|t| handed.as_ref() != Some(t)) {
            let sent = saver.as_ref().is_some_and(|s| s.send(text.clone()).is_ok());
            failing |= !sent;
            handed = Some(text);
        }
        let scenes = output::scenes(&show);
        tell(&mut clients, |c| {
            let heard = c.output.as_mut()?;
            if heard.answer.is_none() || heard.told.as_ref() == Some(&scenes.text) {
                return None;
            }
            heard.told = Some(scenes.text.clone());
            Some(Message::text(scenes.text.clone()))
        });
        let answers: Vec<&output::Answer> = clients
            .iter()
            .filter_map(|c| c.output.as_ref()?.answer.as_ref())
            .collect();
        let in_step = (!answers.is_empty()).then(|| {
            (
                answers.iter().all(|a| scenes.is_on(a)),
                answers.iter().all(|a| scenes.is_ready(a)),
            )
        });
        let failed: Vec<String> = answers
            .iter()
            .flat_map(|a| a.failed.iter().map(|f| f.text.clone()))
            .collect();
        let mut all = lines.clone();
        all.extend(failing.then(|| saving.clone()));
        let now = Utf8Bytes::from(state::state(
            &show,
            &all,
            &failed,
            in_step,
            refused.as_deref(),
            !failing,
        ));
        if now != last {
            last = now;
            tell(&mut clients, |c| {
                c.output.is_none().then(|| Message::Text(last.clone()))
            });
        }
    }
    ExitCode::SUCCESS
}
