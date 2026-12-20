//! The CMVERSE daemon: holds the show and talks to the apps (`INTERFACE.md`).

mod output;
mod save;
mod server;
mod state;
mod watch;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{sync_channel, Sender, SyncSender};
use std::time::Instant;

use cmverse_core::{Command, Layout, Library, Output, Service, Show};
use serde::{Deserialize, Serialize};
use serde_json::json;
use server::Event;
use state::Asked;
use tungstenite::protocol::frame::Utf8Bytes;
use tungstenite::Message;
use watch::{Notice, Tell};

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

/// The layouts saved and the ids removed in the editor: `layouts.json` (LAY-08).
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Edited {
    layouts: BTreeMap<String, Layout>,
    removed: BTreeSet<String>,
}

/// `layouts.json`; the operator's line, and what is empty, when it cannot be used.
fn read_layouts(data: &Path) -> (Edited, Option<String>) {
    let path = data.join("layouts.json");
    if !path.exists() {
        return (Edited::default(), None);
    }
    let read = std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|e| e.to_string()));
    read.map(|edited| (edited, None)).unwrap_or_else(|e| {
        log(format_args!("{}: {e}", path.display()));
        let line =
            "The file “layouts.json” cannot be used: the layouts of the editor are not there.";
        (Edited::default(), Some(line.to_string()))
    })
}

/// The library with the layouts of the editor, then what CMVERSE begins with (LAY-09), then without what the editor
/// removed: `layouts.json` wins over both (LAY-08).
fn begun(mut library: Library, edited: &Edited) -> Library {
    library.layouts.extend(edited.layouts.clone());
    library.begin();
    for id in &edited.removed {
        library.layouts.remove(id);
    }
    library
}

/// The show and the operator's lines about what could not be used: the daemon runs on. What was saved wins
/// over the service of the file, unless the file holds another service (ENG-08).
fn load(path: Option<&str>, data: &Path, edited: &Edited) -> Result<(Show, Vec<String>), String> {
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
        let library = begun(library, edited);
        Show::new(library, service).map_err(|e| e.to_string())
    };
    let show = match saved {
        Some((service, air)) if file.as_ref().is_none_or(|(_, f)| f.id == service.id) => {
            let library = begun(file.clone().unwrap_or_default().0, edited);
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

#[derive(Deserialize)]
struct Routes {
    outputs: Vec<Output>,
}

/// The routes of this computer (OUT-01): `routes.json` in the data folder. None without the file; the operator's
/// line, and none, when it cannot be used.
fn read_routes(data: &Path) -> Result<Vec<Output>, String> {
    let path = data.join("routes.json");
    // A data folder that is no folder is the saver's line, not this one's.
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) => {
            log(format_args!("{}: {e}", path.display()));
            return Err("The file “routes.json” cannot be read: no screen is routed.".to_string());
        }
    };
    serde_json::from_str::<Routes>(&text)
        .map(|routes| routes.outputs)
        .map_err(|e| {
            log(format_args!("{}: {e}", path.display()));
            "The file “routes.json” is damaged: no screen is routed.".to_string()
        })
}

/// Hands `layouts.json` to its saver; whether it could.
fn save_layouts(saver: &Option<Sender<String>>, edited: &Edited) -> bool {
    serde_json::to_string(edited)
        .is_ok_and(|text| saver.as_ref().is_some_and(|s| s.send(text).is_ok()))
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
    /// The last picture of each screen, as the text it came in (UI-11).
    pictures: BTreeMap<String, String>,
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

/// Tells the watch how many outputs there are, when that changed.
fn count(clients: &[Client], reported: &mut usize, watch: Option<&Sender<Tell>>) {
    let n = clients.iter().filter(|c| c.output.is_some()).count();
    if n != *reported {
        *reported = n;
        if let Some(watch) = watch {
            let _ = watch.send(Tell::Outputs(n));
        }
    }
}

/// ENG-06: the show that the first answer of an output agrees with, when the screens are black after a start.
/// What was saved comes first; then the Go after it, for a crash that came before the save.
fn found(show: &Show, outputs: &[Output], answer: &output::Answer, now: u64) -> Option<Show> {
    let none = BTreeSet::new();
    let mut kept = show.clone();
    kept.keep();
    let mut gone = show.clone();
    let gone = gone.apply(now, Command::Go).is_ok().then_some(gone);
    [Some(kept), gone]
        .into_iter()
        .flatten()
        .find(|candidate| output::scenes(candidate, outputs, &none).shows(answer))
}

fn main() -> ExitCode {
    let (mut port, mut file, mut data) = (7330u16, None, default_data());
    let (mut program, mut words) = (None, Vec::new());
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
            ("--output", Some(path)) => {
                program = Some(path);
                true
            }
            ("--output-arg", Some(word)) => {
                words.push(word);
                true
            }
            _ => false,
        };
        if !understood {
            log("usage: cmverse-daemon [--port <n>] [--file <path>] [--data <folder>] [--output <program>] [--output-arg <word>]...");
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
    let (mut edited, layouts_unread) = read_layouts(&data);
    let (mut show, mut lines) = match load(file.as_deref(), &data, &edited) {
        Ok(loaded) => loaded,
        Err(e) => {
            log(e);
            return ExitCode::from(1);
        }
    };
    lines.extend(layouts_unread);
    let mut routes_unread = None;
    let mut routes = read_routes(&data).unwrap_or_else(|line| {
        routes_unread = Some(line);
        Vec::new()
    });
    let spec = watch::Spec {
        program,
        args: words,
        port: addr.port(),
        data: data.clone(),
    };
    let watch = match watch::start(spec, events.clone()) {
        Ok(watch) => Some(watch),
        Err(e) => {
            log(format_args!("cannot start the watch: {e}"));
            None
        }
    };
    let route_saver = match save::start(
        data.clone(),
        "routes.json",
        events.clone(),
        Event::SavingRoutes,
    ) {
        Ok(saver) => Some(saver),
        Err(e) => {
            log(format_args!("cannot start the routes saver: {e}"));
            None
        }
    };
    let layout_saver = match save::start(
        data.clone(),
        "layouts.json",
        events.clone(),
        Event::SavingLayouts,
    ) {
        Ok(saver) => Some(saver),
        Err(e) => {
            log(format_args!("cannot start the layouts saver: {e}"));
            None
        }
    };
    let saver = match save::start(data.clone(), "live.json", events, Event::Saving) {
        Ok(saver) => Some(saver),
        Err(e) => {
            log(format_args!("cannot start the saver: {e}"));
            None
        }
    };
    let saving = save::failing_line(&data);
    let routes_saving = save::routes_failing_line(&data);
    let layouts_saving = save::layouts_failing_line(&data);
    let (mut routes_failing, mut layouts_failing) = (false, false);
    let (mut failing, mut handed) = (false, None::<String>);
    let _ = writeln!(std::io::stdout(), "listening on {addr}");
    let _ = std::io::stdout().flush();

    let started = Instant::now();
    let mut clients: Vec<Client> = Vec::new();
    let mut last = Utf8Bytes::from("");
    let mut refused: Option<String> = None;
    // *Lock screens* (OUT-09): the engine's, not saved.
    let (mut locked, mut was_on) = (false, false);
    // The outputs that show the test picture (OUT-08): not saved.
    let mut test: BTreeSet<String> = BTreeSet::new();
    // What the watch said about the output, and whether its first answer has decided about ENG-06.
    let (mut restarted, mut keeps, mut cannot) = (false, false, None::<String>);
    let (mut decided, mut reported) = (false, 0);
    let clock = || u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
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
                // Then the pictures of every output, to this app.
                let pictures: Vec<String> = clients
                    .iter()
                    .filter_map(|c| c.output.as_ref())
                    .flat_map(|h| h.pictures.values().cloned())
                    .collect();
                for text in pictures {
                    tell(&mut clients, |c| {
                        (c.id == id && c.output.is_none()).then(|| Message::text(text.clone()))
                    });
                }
                count(&clients, &mut reported, watch.as_ref());
                continue;
            }
            Event::Gone(id) => {
                clients.retain(|c| c.id != id);
                count(&clients, &mut reported, watch.as_ref());
            }
            Event::Saving(now) => failing = now,
            Event::SavingRoutes(now) => routes_failing = now,
            Event::SavingLayouts(now) => layouts_failing = now,
            Event::Watch(Notice::Restarted) => restarted = true,
            Event::Watch(Notice::Keeps(now)) => keeps = now,
            Event::Watch(Notice::Cannot(line)) => cannot = line,
            Event::Done => return ExitCode::SUCCESS,
            Event::Message(id, message) => {
                let is_output = clients.iter().any(|c| c.id == id && c.output.is_some());
                let text = match &message {
                    Message::Text(text) => Ok(text.as_str()),
                    _ => Err("Send JSON as text, not as binary.".to_string()),
                };
                let wrong = if is_output {
                    match text.and_then(|t| Ok((t, output::seen(t)?))) {
                        // A picture changes no state: it goes to the apps as it came.
                        Ok((t, output::Seen::Picture(screen))) => {
                            let heard = clients.iter_mut().find(|c| c.id == id);
                            if let Some(heard) = heard.and_then(|c| c.output.as_mut()) {
                                heard.pictures.insert(screen, t.to_string());
                            }
                            tell(&mut clients, |c| {
                                c.output.is_none().then(|| Message::text(t))
                            });
                            continue;
                        }
                        Ok((t, output::Seen::LayoutPicture)) => {
                            tell(&mut clients, |c| {
                                c.output.is_none().then(|| Message::text(t))
                            });
                            continue;
                        }
                        Ok((t, output::Seen::Other)) => match output::answer(t) {
                            Ok(answer) => {
                                if !std::mem::replace(&mut decided, true) && show.live().black {
                                    show = found(&show, &routes, &answer, clock()).unwrap_or(show);
                                }
                                let heard = clients.iter_mut().find(|c| c.id == id);
                                if let Some(heard) = heard.and_then(|c| c.output.as_mut()) {
                                    heard.answer = Some(answer);
                                }
                                None
                            }
                            Err(e) => Some(e),
                        },
                        Err(e) => Some(e),
                    }
                } else {
                    match text.and_then(state::command) {
                        Ok(Asked::Live(command)) => {
                            refused = show.apply(clock(), command).err().map(|e| e.to_string());
                            restarted &= refused.is_some();
                            None
                        }
                        Ok(Asked::Edit(command)) => {
                            refused = show.apply(clock(), command).err().map(|e| e.to_string());
                            None
                        }
                        Ok(Asked::Lock(on)) => {
                            locked = on;
                            refused = None;
                            None
                        }
                        Ok(Asked::Test { .. }) if locked => {
                            refused = Some(
                                "Lock screens is on: open it to switch the test picture.".into(),
                            );
                            None
                        }
                        Ok(Asked::Identify(_)) if locked => {
                            refused =
                                Some("Lock screens is on: open it to identify a display.".into());
                            None
                        }
                        // A name that is no output is taken out again below, so it changes nothing.
                        Ok(Asked::Test { output, on }) => {
                            if on {
                                test.insert(output);
                            } else {
                                test.remove(&output);
                            }
                            refused = None;
                            None
                        }
                        Ok(Asked::Identify(display)) => {
                            let identify =
                                json!({"v": state::VERSION, "type": "identify", "display": display})
                                    .to_string();
                            tell(&mut clients, |c| {
                                c.output.is_some().then(|| Message::text(identify.clone()))
                            });
                            refused = None;
                            None
                        }
                        // A layout being edited is only drawn: not refused while locked, nothing changes.
                        Ok(Asked::DrawLayout(layout, slide)) => {
                            match show.edited(&layout, slide.as_ref()) {
                                Ok(scene) => {
                                    let draw = output::draw_layout(&layout.id, scene);
                                    tell(&mut clients, |c| {
                                        c.output.is_some().then(|| Message::text(draw.clone()))
                                    });
                                }
                                Err(e) => log(format!("A layout could not be drawn: {e}.")),
                            }
                            continue;
                        }
                        Ok(Asked::Layout(_) | Asked::RemoveLayout(_)) if locked => {
                            refused =
                                Some("Lock screens is on: open it to change the layouts.".into());
                            None
                        }
                        Ok(Asked::Layout(layout)) => {
                            let (id, copy) = (layout.id.clone(), layout.clone());
                            refused = show.save_layout(layout).err().map(|e| e.to_string());
                            if refused.is_none() {
                                edited.removed.remove(&id);
                                edited.layouts.insert(id, copy);
                                layouts_failing |= !save_layouts(&layout_saver, &edited);
                            }
                            None
                        }
                        Ok(Asked::RemoveLayout(id)) => {
                            let there = show.layouts().any(|l| l.id == id);
                            refused = show.delete_layout(&id).err().map(|e| e.to_string());
                            if refused.is_none() && there {
                                edited.layouts.remove(&id);
                                edited.removed.insert(id);
                                layouts_failing |= !save_layouts(&layout_saver, &edited);
                            }
                            None
                        }
                        Ok(Asked::Routes(_)) if locked => {
                            refused =
                                Some("Lock screens is on: open it to change the routes.".into());
                            None
                        }
                        Ok(Asked::Routes(outputs)) => {
                            let text = json!({"outputs": outputs}).to_string();
                            routes_failing |=
                                !route_saver.as_ref().is_some_and(|s| s.send(text).is_ok());
                            routes = outputs;
                            routes_unread = None;
                            refused = None;
                            None
                        }
                        Ok(Asked::Quit) => {
                            let quit = json!({"v": state::VERSION, "type": "quit"}).to_string();
                            tell(&mut clients, |c| {
                                c.output.is_some().then(|| Message::text(quit.clone()))
                            });
                            // Without a watch there is no output of ours to wait for.
                            if !watch.as_ref().is_some_and(|w| w.send(Tell::Quit).is_ok()) {
                                return ExitCode::SUCCESS;
                            }
                            continue;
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
        // A service goes live when a slide comes on while none was: the lock comes on (OUT-09).
        let on = show.live().slide.is_some() && !show.live().black;
        locked |= on && !was_on;
        was_on = on;
        if let Some(text) = save::text(&show).filter(|t| handed.as_ref() != Some(t)) {
            let sent = saver.as_ref().is_some_and(|s| s.send(text.clone()).is_ok());
            failing |= !sent;
            handed = Some(text);
        }
        // An output that is no output any more loses its test picture.
        test.retain(|name| {
            if routes.is_empty() {
                name.is_empty()
            } else {
                routes.iter().any(|o| &o.name == name)
            }
        });
        let scenes = output::scenes(&show, &routes, &test);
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
        all.extend(routes_unread.clone());
        all.extend(failing.then(|| saving.clone()));
        all.extend(layouts_failing.then(|| layouts_saving.clone()));
        all.extend(routes_failing.then(|| routes_saving.clone()));
        all.extend(restarted.then(|| "The output stopped and was started again.".to_string()));
        all.extend(keeps.then(|| {
            "The output keeps stopping: it is started again less often, at most every 30 s."
                .to_string()
        }));
        all.extend(cannot.clone());
        let now = Utf8Bytes::from(state::state(
            &show,
            &all,
            &failed,
            in_step,
            refused.as_deref(),
            (!failing, locked),
            (
                answers
                    .iter()
                    .find(|a| !a.displays.is_empty())
                    .map_or(&[][..], |a| &a.displays),
                output::outputs(&show, &routes, &answers, &test),
                &routes,
            ),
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
