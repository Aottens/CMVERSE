//! The disk work of ENG-08: the saved file, read at the start and written by a thread of its own, so that
//! nothing in the main loop waits for a disk.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender, SyncSender};
use std::time::{Duration, Instant};

use cmverse_core::{Air, Service, Show};
use serde::Deserialize;
use serde_json::json;

use crate::log;
use crate::server::Event;

const FILE: &str = "live.json";

#[derive(Deserialize)]
struct Saved {
    service: Service,
    air: Air,
}

/// What `show` is, as the text that is saved.
pub fn text(show: &Show) -> Option<String> {
    serde_json::to_string(&json!({"service": show.service(), "air": show.air()})).ok()
}

/// A file that cannot be used is kept as `live.json.damaged` for who wants to look; the operator's line
/// says so, and the service starts from its beginning.
pub fn damaged(data: &Path, why: impl std::fmt::Display) -> String {
    log(format_args!("{FILE} in {}: {why}", data.display()));
    let _ = fs::rename(data.join(FILE), data.join("live.json.damaged"));
    "The file with what was on last time is damaged: the service starts from its beginning.".into()
}

/// The saved service and air; nothing when nothing was saved. The `Err` is the operator's line.
pub fn read(data: &Path) -> Result<Option<(Service, Air)>, String> {
    let path = data.join(FILE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        // Nothing saved yet, or no folder (saving will say so).
        Err(_) if !path.exists() => return Ok(None),
        Err(e) => return Err(damaged(data, e)),
    };
    match serde_json::from_str::<Saved>(&text) {
        Ok(saved) => Ok(Some((saved.service, saved.air))),
        Err(e) => Err(damaged(data, e)),
    }
}

/// After CMDMX (`cmdmx-daemon/src/shows.rs`, `write_atomic`): the file is the old one or the new one, whole.
fn write(data: &Path, name: &str, text: &str) -> io::Result<()> {
    fs::create_dir_all(data)?;
    let tmp = data.join(format!("{name}.tmp"));
    let mut file = File::create(&tmp)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, data.join(name))?;
    // The rename itself must survive a power cut; not every system lets a folder be synced.
    #[cfg(unix)]
    let _ = File::open(data).and_then(|folder| folder.sync_all());
    Ok(())
}

/// Starts the thread that writes the newest text it is sent to the file `name` (`live.json`, `routes.json`);
/// `event` is what it tells the main loop when it starts or stops failing. After a failure it tries again soon, 50 ms
/// later for the first second after it began failing, so that a short refusal of the disk still saves within ENG-08's
/// second, and then every second; it tells the main loop only when it starts failing or works again.
// ponytail: a write that hangs for ever (a dead network disk) holds up no one, but is not said either; the
// folder is on this computer. If that changes, let the main loop miss an answer after a second.
pub fn start(
    data: PathBuf,
    name: &'static str,
    events: SyncSender<Event>,
    event: fn(bool) -> Event,
) -> io::Result<Sender<String>> {
    let (tx, rx) = channel::<String>();
    std::thread::Builder::new()
        .name("saver".into())
        .spawn(move || {
            let mut failing = false;
            let mut since: Option<Instant> = None;
            let Ok(mut text) = rx.recv() else { return };
            loop {
                while let Ok(newer) = rx.try_recv() {
                    text = newer;
                }
                let result = write(&data, name, &text);
                if let Err(e) = &result {
                    if !failing {
                        log(format_args!(
                            "cannot save {name} in {}: {e}",
                            data.display()
                        ));
                    }
                }
                if result.is_err() != failing {
                    failing = !failing;
                    if events.send(event(failing)).is_err() {
                        return;
                    }
                }
                if failing {
                    let began = *since.get_or_insert_with(Instant::now);
                    let wait = if began.elapsed() < Duration::from_secs(1) {
                        Duration::from_millis(50)
                    } else {
                        Duration::from_secs(1)
                    };
                    match rx.recv_timeout(wait) {
                        Ok(newer) => text = newer,
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                } else {
                    since = None;
                    match rx.recv() {
                        Ok(newer) => text = newer,
                        Err(_) => return,
                    }
                }
            }
        })?;
    Ok(tx)
}

/// The operator's line when what is on cannot be saved.
pub fn failing_line(data: &Path) -> String {
    format!(
        "What is on cannot be saved in “{}”: after a power cut it would be lost.",
        data.display()
    )
}

/// The operator's line when the routes cannot be saved.
pub fn routes_failing_line(data: &Path) -> String {
    format!(
        "The routes cannot be saved in “{}”: after a restart they would be lost.",
        data.display()
    )
}

/// The operator's line when the layouts cannot be saved.
pub fn layouts_failing_line(data: &Path) -> String {
    format!(
        "The layouts cannot be saved in “{}”: after a restart the changes would be lost.",
        data.display()
    )
}
