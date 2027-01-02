//! The CMVERSE daemon: holds the show and talks to the apps (`INTERFACE.md`).

mod edits;
mod folder;
mod import;
mod library;
mod output;
mod save;
mod server;
mod slides;
mod state;
mod watch;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::io::{ErrorKind, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, Sender, SyncSender};
use std::time::Instant;

use cmverse_core::{Command, Layer, Library, Output, Service, Show};
use cmverse_draw::Painter;
use library::{Started, Stored};
use serde::Deserialize;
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

/// The edits the own copy lacks: those in the outbox, and those in the folder, which is read on a thread of its own
/// and waited for only a moment. Oldest first, each name once.
fn lacking(data: &Path, known: &BTreeSet<String>) -> Vec<edits::Edit> {
    let dir = edits::folder(data);
    // The library folder is made at the start, only in its default place.
    if let Some(parent) = dir.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let known_there = known.clone();
    let reader = std::thread::Builder::new()
        .name("folder-read".into())
        .spawn(move || {
            let _ = tx.send(edits::lacking(&dir, &known_there));
        });
    let mut all = edits::lacking(&edits::outbox(data), known);
    if reader.is_ok() {
        match rx.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok(more) => all.extend(more),
            // ponytail: taking in while running is LIB-11/LIB-14, phase 2.
            Err(_) => {
                log("the library folder answers late: its edits are taken in at the next start")
            }
        }
    }
    all.sort_by(|a, b| (a.time, &a.name).cmp(&(b.time, &b.name)));
    all.dedup_by(|a, b| a.name == b.name);
    all
}

/// The show, the operator's lines about what could not be used, and the library's writer once it is started:
/// the daemon runs on. The library is the first place; `--file` only fills an empty one; `layouts.json` is taken in
/// once (ENG-09). What was saved of what is on (ENG-08) comes back on top.
fn load(
    path: Option<&str>,
    data: &Path,
    backups: &Path,
) -> Result<(Show, Vec<String>, Option<Started>), String> {
    let mut lines = Vec::new();
    let (conn, mut stored) = match library::open(data, backups) {
        Ok((mut conn, mut stored, line)) => {
            lines.extend(line);
            let lacking = lacking(data, &stored.known);
            library::take_in_edits(&mut conn, &mut stored, lacking);
            (Some(conn), stored)
        }
        Err(line) => {
            // A data folder that is no folder is the saver's line, not this one's.
            if data.is_dir() || !data.exists() {
                lines.push(line);
            }
            (None, Stored::default())
        }
    };
    let read = stored.clone();
    let mut filled = None;
    if stored.is_empty() {
        match path.map(read_file) {
            Some(Ok((library, service))) => {
                stored.library = library;
                filled = Some(service);
            }
            Some(Err(line)) => lines.push(line),
            None => {}
        }
    }
    let taken = library::take_in(data, &mut stored.library).unwrap_or_else(|line| {
        lines.push(line);
        None
    });
    stored.library.begin();
    let saved = save::read(data).unwrap_or_else(|line| {
        lines.push(line);
        None
    });
    let open = stored.open.as_ref().and_then(|id| stored.services.get(id));
    let service = open.cloned().or(filled).unwrap_or_default();
    let fresh = |library: &Library, service: Service| {
        Show::new(library.clone(), service).map_err(|e| e.to_string())
    };
    let show = match saved {
        Some((live, air)) => match Show::restore(stored.library.clone(), live, air) {
            Ok(show) => show,
            Err(e) => {
                lines.push(save::damaged(data, e));
                fresh(&stored.library, service)?
            }
        },
        None => fresh(&stored.library, service)?,
    };
    let started = conn.map(|conn| {
        let now = (show.library().clone(), show.service().clone());
        let (started, ok) = library::commit(conn, read, now, edits::who(), edits::outbox(data));
        // Set aside only once the library holds it: if the commit failed it is taken in next time.
        if let Some(file) = taken.filter(|_| ok) {
            let _ = std::fs::rename(&file, data.join("layouts.json.taken"));
        }
        started
    });
    Ok((show, lines, started))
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

/// How many snapshots the writer was sent; it counts them too (`Event::LibraryWritten`).
static HANDED: AtomicU64 = AtomicU64::new(0);

/// Hands the library as it is now to its writer; whether it could. Without a writer the line that the library cannot
/// be opened says it already.
// ponytail: a whole library is cloned per edit; an Arc per song when 10 000 songs make an edit slow.
fn hand(writer: &Option<Sender<library::Snapshot>>, show: &Show) -> bool {
    let now = (show.library().clone(), show.service().clone());
    writer.as_ref().is_none_or(|w| {
        let sent = w.send(now).is_ok();
        HANDED.fetch_add(u64::from(sent), Ordering::Relaxed);
        sent
    })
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

/// Where the daily copies of the library go: `Backups` next to `data` when `--data` was given, else in the documents.
fn default_backups() -> PathBuf {
    let var = |name| std::env::var_os(name).map(PathBuf::from);
    let home = if cfg!(windows) {
        var("USERPROFILE")
    } else {
        var("HOME")
    };
    home.map_or_else(
        || std::env::temp_dir().join("CMVERSE/Backups"),
        |home| home.join("Documents/CMVERSE/Backups"),
    )
}

/// An app, or an output when `output` is there.
struct Client {
    id: u64,
    queue: SyncSender<Message>,
    /// What the output said last and the scenes it was sent last.
    output: Option<Heard>,
    /// The slides an app has in sight and waits for (UI-08).
    slides: slides::Watched,
}

#[derive(Default)]
struct Heard {
    answer: Option<output::Answer>,
    told: Option<String>,
    /// The last picture of each screen, as the text it came in (UI-11).
    pictures: BTreeMap<String, String>,
    /// Whether it has been told the slides to draw that were asked before its first answer (ENG-07).
    greeted: bool,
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

/// Each message to the app it is for.
fn say(clients: &mut Vec<Client>, messages: Vec<(u64, String)>) {
    for (id, message) in messages {
        tell(clients, |c| {
            (c.id == id).then(|| Message::text(message.clone()))
        });
    }
}

/// Has the outputs draw what all apps wait for, when an ask changed that; `told` is what they were told last.
fn redraw(clients: &mut Vec<Client>, told: &mut Vec<String>) {
    let (ids, message) = slides::asked(clients.iter().map(|c| &c.slides));
    if ids != *told {
        *told = ids;
        tell(clients, |c| {
            (c.output.as_ref()?.greeted).then(|| Message::text(message.clone()))
        });
    }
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

/// SNG-06: the screens' own text layout measures the breaks. After a panic there it starts anew and says it fits, so
/// that the show goes on.
fn fits(painter: &mut Painter, layer: &Layer, size: f32) -> bool {
    catch_unwind(AssertUnwindSafe(|| painter.fits(layer, size))).unwrap_or_else(|_| {
        log("a slide could not be measured");
        *painter = Painter::new();
        true
    })
}

fn main() -> ExitCode {
    let (mut port, mut file, mut data) = (7330u16, None, default_data());
    let mut given = false;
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
                given = true;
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
    let backups = if given {
        data.join("Backups")
    } else {
        default_backups()
    };
    let (mut show, lines, started) = match load(file.as_deref(), &data, &backups) {
        Ok(loaded) => loaded,
        Err(e) => {
            log(e);
            return ExitCode::from(1);
        }
    };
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
    let mut copy_failing = false;
    let mut folder_failing = false;
    let folder_line = folder::failing_line(&edits::folder(&data));
    let mut library_failing = started.as_ref().is_some_and(Started::failed);
    if started.is_some() {
        if let Err(e) = library::copies(&data, backups.clone(), events.clone()) {
            log(format_args!("cannot start the copies of the library: {e}"));
        }
    }
    let folder_saver = started.as_ref().and_then(|started| {
        let tx = folder::start(edits::outbox(&data), edits::folder(&data), events.clone())
            .map_err(|e| log(format_args!("cannot start the folder thread: {e}")))
            .ok()?;
        let _ = tx.send(started.waiting());
        Some(tx)
    });
    let (library_saver, library_writer) = started
        .and_then(|started| {
            library::start(started, folder_saver, events.clone())
                .map_err(|e| log(format_args!("cannot start the library writer: {e}")))
                .ok()
        })
        .unzip();
    let mut imports = import::Imports::new(events.clone());
    let saver = match save::start(data.clone(), "live.json", events, Event::Saving) {
        Ok(saver) => Some(saver),
        Err(e) => {
            log(format_args!("cannot start the saver: {e}"));
            None
        }
    };
    let saving = save::failing_line(&data);
    let routes_saving = save::routes_failing_line(&data);
    let library_saving = library::failing_line(&data);
    let copying = library::copying_line(&backups);
    let mut routes_failing = false;
    let (mut failing, mut handed) = (false, None::<String>);
    // Looking up the fonts can take over a second at a first start: it and the breaks come before the line (ENG-05).
    let mut painter = Painter::new();
    show.break_songs(&mut |layer, size| fits(&mut painter, layer, size));
    let _ = writeln!(std::io::stdout(), "listening on {addr}");
    let _ = std::io::stdout().flush();

    let started = Instant::now();
    let mut clients: Vec<Client> = Vec::new();
    let mut last = Utf8Bytes::from("");
    let mut refused: Option<String> = None;
    // *Lock screens* (OUT-09): the engine's, not saved.
    let (mut locked, mut was_on) = (false, false);
    let mut search = String::new();
    // The outputs that show the test picture (OUT-08): not saved.
    let mut test: BTreeSet<String> = BTreeSet::new();
    // What the watch said about the output, and whether its first answer has decided about ENG-06.
    let (mut restarted, mut keeps, mut cannot) = (false, false, None::<String>);
    let (mut decided, mut reported) = (false, 0);
    // The ids of the slides the outputs are to draw.
    let mut drawing: Vec<String> = Vec::new();
    let clock = || u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    // A first event of nothing happening gives the saver its first text and `last` its first state.
    for event in std::iter::once(Event::Saving(false)).chain(rx) {
        // Whether this can have changed a slide's picture: a command of an app that is not Go or the like.
        let mut repaint = false;
        match event {
            Event::Connected(id, is_output, queue) => {
                let output = is_output.then(Heard::default);
                let slides = slides::Watched::default();
                clients.push(Client {
                    id,
                    queue,
                    output,
                    slides,
                });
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
                imports.gone(id);
                clients.retain(|c| c.id != id);
                redraw(&mut clients, &mut drawing);
                count(&clients, &mut reported, watch.as_ref());
            }
            Event::Saving(now) => failing = now,
            Event::SavingRoutes(now) => routes_failing = now,
            Event::SavingLibrary(now) => {
                library_failing = now;
                if now {
                    imports.failing(&library_saving);
                }
            }
            Event::LibraryWritten(n) => {
                imports.written(n);
                say(&mut clients, imports.due());
                continue;
            }
            Event::Import(id, serial, said) => {
                imports.heard(id, serial, said);
                say(&mut clients, imports.due());
                continue;
            }
            Event::Copying(now) => copy_failing = now,
            Event::Folder(now) => folder_failing = now,
            Event::Watch(Notice::Restarted) => restarted = true,
            Event::Watch(Notice::Keeps(now)) => keeps = now,
            Event::Watch(Notice::Cannot(line)) => cannot = line,
            Event::Done => {
                let importing = imports.saving() && !library_failing;
                library::finish(library_saver, library_writer, importing);
                return ExitCode::SUCCESS;
            }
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
                        // Passed on as it came, to each app that still waits for it.
                        Ok((t, output::Seen::SlidePicture(slide))) => {
                            drawing.retain(|d| *d != slide);
                            tell(&mut clients, |c| {
                                c.slides.drawn(&slide).then(|| Message::text(t))
                            });
                            continue;
                        }
                        Ok((t, output::Seen::Other)) => match output::answer(t) {
                            Ok(answer) => {
                                if !std::mem::replace(&mut decided, true)
                                    && show.live().after_start()
                                {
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
                    let asked = text.and_then(state::command);
                    repaint = !matches!(
                        asked,
                        Ok(Asked::Live(
                            Command::Go
                                | Command::Back
                                | Command::ToSlide { .. }
                                | Command::ToPart(_)
                                | Command::ShowSong(_)
                                | Command::ClearSlide
                                | Command::ClearAll
                                | Command::Restore
                                | Command::Black(_)
                                | Command::UpdateLive
                        ))
                    );
                    match asked {
                        Ok(Asked::Live(command)) => {
                            // Its slides are measured before it is shown (LIV-03, SNG-06).
                            if let Command::ShowSong(song) = &command {
                                show.break_one(song, &mut |layer, size| {
                                    fits(&mut painter, layer, size)
                                });
                            }
                            refused = show.apply(clock(), command).err().map(|e| e.to_string());
                            restarted &= refused.is_some();
                            None
                        }
                        Ok(Asked::Edit(command)) => {
                            refused = show.apply(clock(), command).err().map(|e| e.to_string());
                            if refused.is_none() {
                                library_failing |= !hand(&library_saver, &show);
                            }
                            None
                        }
                        Ok(Asked::Search(text)) => {
                            // Only the state's songs change: no screen, no line of a refused command (SNG-04).
                            search = text;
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
                        Ok(Asked::WatchSlides(what, asked)) => {
                            tell(&mut clients, |c| {
                                (c.id == id)
                                    .then(|| Message::text(c.slides.watch(&show, &what, &asked)))
                            });
                            redraw(&mut clients, &mut drawing);
                            continue;
                        }
                        Ok(Asked::DrawSlides(ids)) => {
                            if let Some(c) = clients.iter_mut().find(|c| c.id == id) {
                                c.slides.want(&ids);
                            }
                            redraw(&mut clients, &mut drawing);
                            continue;
                        }
                        // Finding songs to add changes nothing: told to that app alone.
                        Ok(Asked::FindSongs { text, from }) => {
                            let answer = state::songs_found(&show, &text, from);
                            tell(&mut clients, |c| {
                                (c.id == id).then(|| Message::text(answer.clone()))
                            });
                            continue;
                        }
                        Ok(Asked::OpenSong(song)) => match show.library().songs.get(&song) {
                            Some(song) => {
                                let answer = state::song(song);
                                tell(&mut clients, |c| {
                                    (c.id == id).then(|| Message::text(answer.clone()))
                                });
                                continue;
                            }
                            None => Some(format!("There is no song “{song}”.")),
                        },
                        // A song being typed is only broken: nothing changes.
                        Ok(Asked::BreakSong(song)) => {
                            let (song, wrong, known) = song.read(show.library());
                            let parts = show
                                .broken(&song, &mut |layer, size| fits(&mut painter, layer, size));
                            let why = show.check_song(&song).err().map(|e| e.to_string());
                            let there = show.same_title(&song);
                            let answer =
                                state::broken(&song, &wrong, &known, parts.clone(), why, there);
                            tell(&mut clients, |c| {
                                (c.id == id).then(|| Message::text(answer.clone()))
                            });
                            // Its slides may be in sight (SNG-05): kept, so that they are broken once.
                            if let Some(c) = clients.iter_mut().find(|c| c.id == id) {
                                c.slides.typed(song, parts);
                            }
                            tell(&mut clients, |c| {
                                (c.id == id)
                                    .then(|| c.slides.say(&show))
                                    .flatten()
                                    .map(Message::text)
                            });
                            redraw(&mut clients, &mut drawing);
                            continue;
                        }
                        // The editor's *Save* is not refused while locked. Its answer goes before the state.
                        Ok(Asked::Song(song)) => {
                            let (song, ..) = song.read(show.library());
                            let saved = song.id.clone();
                            refused = show.save_song(song).err().map(|e| e.to_string());
                            if refused.is_none() {
                                library_failing |= !hand(&library_saver, &show);
                                if let Some(song) = show.library().songs.get(&saved) {
                                    let answer = state::song(song);
                                    tell(&mut clients, |c| {
                                        (c.id == id).then(|| Message::text(answer.clone()))
                                    });
                                }
                            }
                            None
                        }
                        Ok(Asked::Layout(_) | Asked::RemoveLayout(_)) if locked => {
                            refused =
                                Some("Lock screens is on: open it to change the layouts.".into());
                            None
                        }
                        Ok(Asked::Layout(layout)) => {
                            refused = show.save_layout(layout).err().map(|e| e.to_string());
                            if refused.is_none() {
                                library_failing |= !hand(&library_saver, &show);
                            }
                            None
                        }
                        Ok(Asked::RemoveLayout(id)) => {
                            refused = show.delete_layout(&id).err().map(|e| e.to_string());
                            if refused.is_none() {
                                library_failing |= !hand(&library_saver, &show);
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
                        Ok(Asked::Import(ask)) => match imports.ask(id, ask, &mut show) {
                            // Songs came in: the writer gets them, the apps the state and then the answer.
                            Ok(Some(added)) => {
                                let kept = hand(&library_saver, &show);
                                library_failing |= !kept;
                                let at = (kept && library_saver.is_some())
                                    .then(|| HANDED.load(Ordering::Relaxed));
                                let why = library_failing.then_some(library_saving.as_str());
                                imports.handed(id, added, at, why);
                                None
                            }
                            Ok(None) => {
                                say(&mut clients, imports.due());
                                continue;
                            }
                            Err(e) => Some(e),
                        },
                        Ok(Asked::Quit) => {
                            let quit = json!({"v": state::VERSION, "type": "quit"}).to_string();
                            tell(&mut clients, |c| {
                                c.output.is_some().then(|| Message::text(quit.clone()))
                            });
                            // Without a watch there is no output of ours to wait for.
                            if !watch.as_ref().is_some_and(|w| w.send(Tell::Quit).is_ok()) {
                                let importing = imports.saving() && !library_failing;
                                library::finish(library_saver, library_writer, importing);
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
        // The songs that came with this change get their slides before anything is made of them (SNG-06).
        show.break_songs(&mut |layer, size| fits(&mut painter, layer, size));
        // A service goes live when a slide comes on while none was: the lock comes on (OUT-09).
        let on = show.live().slide.is_some() && !show.live().after_start();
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
        // ENG-07: an output that answered for the first time draws what is still asked, after its scenes.
        let new =
            |c: &Client| (c.output.as_ref()).is_some_and(|h| h.answer.is_some() && !h.greeted);
        if clients.iter().any(new) {
            let (ids, message) = slides::asked(clients.iter().map(|c| &c.slides));
            tell(&mut clients, |c| {
                let first = new(c);
                if let Some(heard) = &mut c.output {
                    heard.greeted |= first;
                }
                (first && !ids.is_empty()).then(|| Message::text(message.clone()))
            });
        }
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
        all.extend(library_failing.then(|| library_saving.clone()));
        all.extend(copy_failing.then(|| copying.clone()));
        all.extend(folder_failing.then(|| folder_line.clone()));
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
            (!failing, locked, &search),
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
        say(&mut clients, imports.due());
        // After the state: the slides in sight that would be drawn otherwise now (UI-08).
        if repaint {
            tell(&mut clients, |c| c.slides.say(&show).map(Message::text));
            redraw(&mut clients, &mut drawing);
        }
    }
    ExitCode::SUCCESS
}
