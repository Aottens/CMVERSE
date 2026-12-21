//! The folder thread (LIB-04): edits wait in the outbox on this computer and go to the library folder from a thread of
//! its own, so that a slow or vanished (cloud) folder is never in the way of the main loop or the writer.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender, SyncSender};
use std::time::{Duration, Instant};

use crate::edits;
use crate::server::Event;

/// The operator's line when the library folder cannot be reached.
pub fn failing_line(dir: &Path) -> String {
    format!(
        "The library folder “{}” cannot be reached: edits are kept on this computer until it is back.",
        dir.parent().unwrap_or(dir).display()
    )
}

/// Delivers one edit: the outbox file whole into `dir`, then out of the outbox. One already in `dir` is not written
/// again. `dir` is made only when the library folder around it is there.
fn deliver(outbox: &Path, dir: &Path, name: &str) -> io::Result<()> {
    let file = format!("{name}.json");
    if !dir.join(&file).exists() {
        let bytes = match std::fs::read(outbox.join(&file)) {
            Ok(bytes) => bytes,
            // Delivered before: nothing left to do.
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
        };
        if !dir.exists() {
            match dir.parent() {
                Some(parent) if parent.exists() => std::fs::create_dir(dir)?,
                _ => return Err(io::ErrorKind::NotFound.into()),
            }
        }
        edits::write_bytes(dir, name, &bytes)?;
    }
    edits::remove(outbox, name);
    Ok(())
}

/// Starts the thread that delivers the edits whose names it is sent. While delivering fails it keeps the names and
/// tries again every second; it tells the main loop only when it has been failing for a second or works again.
pub fn start(
    outbox: PathBuf,
    dir: PathBuf,
    events: SyncSender<Event>,
) -> io::Result<Sender<Vec<String>>> {
    let (tx, rx) = channel::<Vec<String>>();
    std::thread::Builder::new()
        .name("folder".into())
        .spawn(move || {
            let mut waiting: Vec<String> = Vec::new();
            let mut failing = false;
            let mut since: Option<Instant> = None;
            loop {
                let got = if waiting.is_empty() {
                    rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
                } else {
                    rx.recv_timeout(Duration::from_secs(1))
                };
                match got {
                    Ok(names) => waiting.extend(names),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
                while let Ok(names) = rx.try_recv() {
                    waiting.extend(names);
                }
                // The first failure stops the round: the rest would only wait as long.
                let mut failed = false;
                waiting.retain(|name| {
                    failed = failed || deliver(&outbox, &dir, name).is_err();
                    failed
                });
                // A blip is not worth a line: it is told once delivering has failed for a second.
                since = failed.then(|| since.unwrap_or_else(Instant::now));
                let long = since.is_some_and(|s| s.elapsed() >= Duration::from_secs(1));
                if long != failing {
                    failing = long;
                    if events.send(Event::Folder(failing)).is_err() {
                        return;
                    }
                }
            }
        })?;
    Ok(tx)
}
