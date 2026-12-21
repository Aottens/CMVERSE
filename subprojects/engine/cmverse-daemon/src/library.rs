//! The own copy (ENG-09): SQLite in the data folder holds songs, services, layouts and looks. The daemon reads it at
//! the start and writes every change after it, in one transaction, from a thread of its own, so that nothing in the
//! main loop waits for a disk.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender, SyncSender};
use std::time::{Duration, Instant};

use cmverse_core::{Layout, Library, Service};
use rusqlite::{params, Connection, Transaction, TransactionBehavior};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::log;
use crate::server::Event;

const FILE: &str = "library.sqlite";
const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS songs (id TEXT PRIMARY KEY, body TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS services (id TEXT PRIMARY KEY, body TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS layouts (id TEXT PRIMARY KEY, body TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS looks (id TEXT PRIMARY KEY, body TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS gone (id TEXT PRIMARY KEY);
    CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
    PRAGMA user_version = 1;";

/// A snapshot of what the library holds: the library and the open service.
pub type Snapshot = (Library, Service);

/// Everything the library file holds.
#[derive(Clone, Default, PartialEq)]
pub struct Stored {
    pub library: Library,
    pub services: BTreeMap<String, Service>,
    /// The id of the open service.
    pub open: Option<String>,
}

impl Stored {
    pub fn is_empty(&self) -> bool {
        self.library == Library::default() && self.services.is_empty() && self.open.is_none()
    }

    /// What the file holds once `library` and the open `service` are written over this.
    fn with(&self, (library, service): &Snapshot) -> Stored {
        let mut new = self.clone();
        new.library = library.clone();
        new.services.insert(service.id.clone(), service.clone());
        new.open = Some(service.id.clone());
        new
    }
}

/// The library file, open, and what it held; the operator's line when it cannot be opened.
// ponytail: a library that cannot be read is run without, as is. The next task sets it aside and takes the last
// good copy (daily backups) here.
pub fn open(data: &Path) -> Result<(Connection, Stored), String> {
    let path = data.join(FILE);
    let opened = std::fs::create_dir_all(data)
        .map_err(|e| e.to_string())
        .and_then(|()| Connection::open(&path).map_err(|e| e.to_string()))
        .and_then(|conn| {
            // The default waits 5 s; the writer tries again by itself.
            conn.busy_timeout(Duration::from_millis(50))
                .map_err(|e| e.to_string())?;
            conn.pragma_update(None, "synchronous", "FULL")
                .map_err(|e| e.to_string())?;
            conn.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
            let stored = read(&conn)?;
            Ok((conn, stored))
        });
    opened.map_err(|e| {
        log(format_args!("{}: {e}", path.display()));
        format!(
            "The library in “{}” cannot be opened: changes are not kept.",
            data.display()
        )
    })
}

fn read_table<T: DeserializeOwned>(
    conn: &Connection,
    table: &str,
) -> Result<BTreeMap<String, T>, String> {
    let mut query = conn
        .prepare(&format!("SELECT id, body FROM {table}"))
        .map_err(|e| e.to_string())?;
    let rows = query
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|e| e.to_string())?;
    let mut all = BTreeMap::new();
    for row in rows {
        let (id, body) = row.map_err(|e| e.to_string())?;
        let body = serde_json::from_str(&body).map_err(|e| format!("{table} {id}: {e}"))?;
        all.insert(id, body);
    }
    Ok(all)
}

fn read(conn: &Connection) -> Result<Stored, String> {
    let gone = conn
        .prepare("SELECT id FROM gone")
        .and_then(|mut q| {
            q.query_map([], |r| r.get(0))?
                .collect::<Result<BTreeSet<String>, _>>()
        })
        .map_err(|e| e.to_string())?;
    let open = conn
        .query_row("SELECT value FROM meta WHERE key = 'open'", [], |r| {
            r.get(0)
        })
        .ok();
    Ok(Stored {
        library: Library {
            songs: read_table(conn, "songs")?,
            layouts: read_table(conn, "layouts")?,
            looks: read_table(conn, "looks")?,
            gone,
        },
        services: read_table(conn, "services")?,
        open,
    })
}

/// Writes what differs between `old` and `new` into `table`.
fn write_table<T: Serialize + PartialEq>(
    tx: &Transaction,
    table: &str,
    old: &BTreeMap<String, T>,
    new: &BTreeMap<String, T>,
) -> Result<(), String> {
    for (id, value) in new.iter().filter(|(id, v)| old.get(*id) != Some(v)) {
        let body = serde_json::to_string(value).map_err(|e| e.to_string())?;
        tx.execute(
            &format!("INSERT OR REPLACE INTO {table} (id, body) VALUES (?1, ?2)"),
            params![id, body],
        )
        .map_err(|e| e.to_string())?;
    }
    for id in old.keys().filter(|id| !new.contains_key(*id)) {
        tx.execute(&format!("DELETE FROM {table} WHERE id = ?1"), params![id])
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The difference between `old` and `new`, in ONE transaction.
fn write(conn: &mut Connection, old: &Stored, new: &Stored) -> Result<(), String> {
    let e = |e: rusqlite::Error| e.to_string();
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(e)?;
    write_table(&tx, "songs", &old.library.songs, &new.library.songs)?;
    write_table(&tx, "layouts", &old.library.layouts, &new.library.layouts)?;
    write_table(&tx, "looks", &old.library.looks, &new.library.looks)?;
    write_table(&tx, "services", &old.services, &new.services)?;
    for id in new.library.gone.difference(&old.library.gone) {
        tx.execute("INSERT OR IGNORE INTO gone (id) VALUES (?1)", params![id])
            .map_err(e)?;
    }
    if let Some(open) = new.open.as_ref().filter(|_| old.open != new.open) {
        tx.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES ('open', ?1)",
            params![open],
        )
        .map_err(e)?;
    }
    tx.commit().map_err(e)
}

/// The library file after the start: the connection, what the file holds now, and what the writer still has to
/// write when the start's transaction failed.
pub struct Started {
    conn: Connection,
    written: Stored,
    pending: Option<Snapshot>,
}

impl Started {
    /// The start's transaction failed: the writer is trying again.
    pub fn failed(&self) -> bool {
        self.pending.is_some()
    }
}

/// Writes the start's result, in one transaction: what was `read` became `now`. Whether it was committed.
pub fn commit(mut conn: Connection, read: Stored, now: Snapshot) -> (Started, bool) {
    let new = read.with(&now);
    let done = write(&mut conn, &read, &new);
    if let Err(e) = &done {
        log(format_args!("cannot save the library at the start: {e}"));
    }
    let started = match done {
        Ok(()) => Started {
            conn,
            written: new,
            pending: None,
        },
        Err(_) => Started {
            conn,
            written: read,
            pending: Some(now),
        },
    };
    let ok = started.pending.is_none();
    (started, ok)
}

/// The layouts saved and the ids removed in the editor: `layouts.json` (LAY-08), taken in once.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Edited {
    layouts: BTreeMap<String, Layout>,
    removed: BTreeSet<String>,
}

/// Takes `layouts.json` into `library`; the file to set aside once the library holds it. `Err` is the operator's
/// line: the file is kept as `layouts.json.damaged`.
pub fn take_in(data: &Path, library: &mut Library) -> Result<Option<PathBuf>, String> {
    let path = data.join("layouts.json");
    if !path.exists() {
        return Ok(None);
    }
    let read = std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|text| serde_json::from_str::<Edited>(&text).map_err(|e| e.to_string()));
    match read {
        Ok(edited) => {
            library.layouts.extend(edited.layouts);
            for id in edited.removed {
                library.layouts.remove(&id);
                library.gone.insert(id);
            }
            Ok(Some(path))
        }
        Err(e) => {
            log(format_args!("{}: {e}", path.display()));
            let _ = std::fs::rename(&path, data.join("layouts.json.damaged"));
            Err(
                "The file “layouts.json” cannot be used: the layouts of the editor are not there."
                    .into(),
            )
        }
    }
}

/// Starts the thread that writes what it is sent to the library file, the difference to what it wrote before, in one
/// transaction. After a failure it tries again soon, 50 ms later for the first second, then every second; it tells the
/// main loop only when it starts failing or works again. Only a commit counts as written.
pub fn start(started: Started, events: SyncSender<Event>) -> std::io::Result<Sender<Snapshot>> {
    let (tx, rx) = channel::<Snapshot>();
    std::thread::Builder::new()
        .name("library".into())
        .spawn(move || {
            let Started {
                mut conn,
                mut written,
                pending,
            } = started;
            let mut failing = pending.is_some();
            let mut since: Option<Instant> = None;
            let mut next = match pending {
                Some(first) => first,
                None => match rx.recv() {
                    Ok(first) => first,
                    Err(_) => return,
                },
            };
            loop {
                while let Ok(newer) = rx.try_recv() {
                    next = newer;
                }
                let new = written.with(&next);
                let result = write(&mut conn, &written, &new);
                if let Err(e) = &result {
                    if !failing {
                        log(format_args!("cannot save the library: {e}"));
                    }
                } else {
                    written = new;
                }
                if result.is_err() != failing {
                    failing = !failing;
                    if events.send(Event::SavingLibrary(failing)).is_err() {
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
                        Ok(newer) => next = newer,
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                } else {
                    since = None;
                    match rx.recv() {
                        Ok(newer) => next = newer,
                        Err(_) => return,
                    }
                }
            }
        })?;
    Ok(tx)
}

/// The operator's line when the library cannot be saved.
pub fn failing_line(data: &Path) -> String {
    format!(
        "The library cannot be saved in “{}”: after a restart the changes would be lost.",
        data.display()
    )
}
