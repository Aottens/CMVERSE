//! The own copy (ENG-09): SQLite in the data folder holds songs, services, layouts and looks. The daemon reads it at
//! the start and writes every change after it, in one transaction, from a thread of its own, so that nothing in the
//! main loop waits for a disk.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender, SyncSender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cmverse_core::{Layout, Library, Look, Service, Song};
use rusqlite::{params, Connection, ErrorCode, Transaction, TransactionBehavior};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::edits::{self, Edit, Who};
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
    CREATE TABLE IF NOT EXISTS edits (name TEXT PRIMARY KEY);
    CREATE TABLE IF NOT EXISTS heads (kind TEXT NOT NULL, id TEXT NOT NULL, edit TEXT NOT NULL, time INTEGER NOT NULL,
        PRIMARY KEY (kind, id));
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
    /// The edit each thing (kind, id) is at now: its name and time.
    pub heads: BTreeMap<(String, String), (String, u64)>,
    /// The names of every edit the own copy has.
    pub known: BTreeSet<String>,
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

/// Why a library file could not be used: SQLite says it is damaged, or anything else (permissions, a newer CMVERSE).
enum Bad {
    Damaged(String),
    Other(String),
}

impl From<rusqlite::Error> for Bad {
    fn from(e: rusqlite::Error) -> Bad {
        match &e {
            rusqlite::Error::SqliteFailure(f, _)
                if matches!(f.code, ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) =>
            {
                Bad::Damaged(e.to_string())
            }
            _ => Bad::Other(e.to_string()),
        }
    }
}

/// The library file at `path`, checked, and what it held.
fn try_open(path: &Path) -> Result<(Connection, Stored), Bad> {
    let conn = Connection::open(path)?;
    // The default waits 5 s. The writer may meet a copy being made on another connection (FIX-62); it still tries
    // again by itself after this.
    conn.busy_timeout(Duration::from_secs(1))?;
    let check: String = conn.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
    if check != "ok" {
        return Err(Bad::Damaged(format!("quick_check: {check}")));
    }
    conn.pragma_update(None, "synchronous", "FULL")?;
    conn.execute_batch(SCHEMA)?;
    let stored = read(&conn)?;
    Ok((conn, stored))
}

/// The library file, open, what it held and the operator's line when it was damaged and replaced; the operator's line
/// when it cannot be opened. A damaged one is set aside and the last good copy in `backups` is opened (ENG-09).
pub fn open(data: &Path, backups: &Path) -> Result<(Connection, Stored, Option<String>), String> {
    let path = data.join(FILE);
    let cannot = |e: String| {
        log(format_args!("{}: {e}", path.display()));
        format!(
            "The library in “{}” cannot be opened: changes are not kept.",
            data.display()
        )
    };
    std::fs::create_dir_all(data).map_err(|e| cannot(e.to_string()))?;
    match try_open(&path) {
        Ok((conn, stored)) => Ok((conn, stored, None)),
        Err(Bad::Other(e)) => Err(cannot(e)),
        Err(Bad::Damaged(e)) => {
            log(format_args!("{}: damaged: {e}", path.display()));
            let aside = set_aside(data).map_err(|e| cannot(e.to_string()))?;
            replace(data, backups, &aside).map_err(cannot)
        }
    }
}

/// (year, month, day, hour, minute) of seconds since the epoch, in UTC.
// ponytail: UTC; the operator's own midnight needs a piece per system for local time.
// From CMDMX `shows.rs` `civil`.
fn civil(secs: u64) -> (u64, u64, u64, u64, u64) {
    let (days, rem) = (secs / 86_400, secs % 86_400);
    // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day, rem / 3600, rem % 3600 / 60)
}

/// Now, as `civil`.
fn now() -> (u64, u64, u64, u64, u64) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    civil(secs)
}

/// Today as `YYYY-MM-DD`.
fn today() -> String {
    let (y, mo, d, _, _) = now();
    format!("{y:04}-{mo:02}-{d:02}")
}

/// Moves the damaged library (and its journal) to `library damaged <date> <time>.sqlite`; that name.
fn set_aside(data: &Path) -> std::io::Result<String> {
    let (y, mo, d, h, mi) = now();
    let base = format!("library damaged {y:04}-{mo:02}-{d:02} {h:02}{mi:02}");
    let mut name = format!("{base}.sqlite");
    let mut n = 1;
    while data.join(&name).exists() {
        n += 1;
        name = format!("{base} {n}.sqlite");
    }
    std::fs::rename(data.join(FILE), data.join(&name))?;
    let journal = format!("{FILE}-journal");
    if std::fs::rename(data.join(&journal), data.join(format!("{name}-journal"))).is_err() {
        // A stale journal must never meet another file.
        let _ = std::fs::remove_file(data.join(&journal));
    }
    Ok(name)
}

/// After a library was set aside as `aside`: opens the newest good copy as the library, or a new one.
fn replace(
    data: &Path,
    backups: &Path,
    aside: &str,
) -> Result<(Connection, Stored, Option<String>), String> {
    let (path, tmp) = (data.join(FILE), data.join(format!("{FILE}.tmp")));
    let kept = format!("The library was damaged: it is kept as “{aside}” and");
    for name in copy_names(backups).iter().rev() {
        // A copy that is no good is passed, and left where it is.
        // The checked copy is closed before it is renamed: Windows renames no open file.
        let checked = std::fs::copy(backups.join(name), &tmp).is_ok() && {
            let opened = try_open(&tmp);
            opened.is_ok()
        };
        let good = checked && std::fs::rename(&tmp, &path).is_ok();
        let _ = std::fs::remove_file(&tmp);
        if let (true, Ok((conn, stored))) = (good, try_open(&path)) {
            let date = name.get(8..18).unwrap_or_default();
            return Ok((
                conn,
                stored,
                Some(format!("{kept} the copy of {date} is opened.")),
            ));
        }
    }
    match try_open(&path) {
        Ok((conn, stored)) => Ok((
            conn,
            stored,
            Some(format!("{kept} the library starts again.")),
        )),
        Err(Bad::Damaged(e) | Bad::Other(e)) => {
            log(format_args!("{}: {e}", path.display()));
            Err(format!(
                "The library in “{}” cannot be opened: changes are not kept.",
                data.display()
            ))
        }
    }
}

/// Whether `name` is `library YYYY-MM-DD.sqlite`.
fn is_copy(name: &str) -> bool {
    let date = name.get(8..18).unwrap_or_default();
    name.len() == 25
        && name.starts_with("library ")
        && name.ends_with(".sqlite")
        && date.char_indices().all(|(i, c)| {
            if i == 4 || i == 7 {
                c == '-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// The names of the copies in `backups`, the oldest first.
fn copy_names(backups: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(backups)
        .map(|dir| {
            dir.filter_map(|e| e.ok()?.file_name().into_string().ok())
                .filter(|n| is_copy(n))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// How many daily copies are kept.
const KEPT: usize = 30;

/// Makes today's copy of the library when there is none, and removes the oldest until `KEPT` are left.
fn copy_today(conn: &Connection, backups: &Path) -> Result<(), String> {
    let e = |e: &dyn std::fmt::Display| e.to_string();
    let name = format!("library {}.sqlite", today());
    if !backups.join(&name).exists() {
        std::fs::create_dir_all(backups).map_err(|x| e(&x))?;
        let tmp = backups.join(format!("{name}.tmp"));
        let _ = std::fs::remove_file(&tmp);
        let text = tmp.to_str().ok_or("the folder has no plain name")?;
        conn.execute("VACUUM INTO ?1", [text]).map_err(|x| e(&x))?;
        std::fs::rename(&tmp, backups.join(&name)).map_err(|x| e(&x))?;
    }
    let all = copy_names(backups);
    for old in all.iter().take(all.len().saturating_sub(KEPT)) {
        let _ = std::fs::remove_file(backups.join(old));
    }
    Ok(())
}

/// Takes today's copy if it is due; tells the main loop when copying starts failing or works again. False when the
/// main loop is gone. No connection counts as a failed copy.
fn daily(
    conn: Option<&Connection>,
    backups: &Path,
    failing: &mut bool,
    events: &SyncSender<Event>,
) -> bool {
    let result = match conn {
        Some(conn) => copy_today(conn, backups),
        None => Err("the library cannot be opened".to_string()),
    };
    if let (Err(e), false) = (&result, *failing) {
        log(format_args!("cannot copy the library: {e}"));
    }
    if result.is_err() != *failing {
        *failing = !*failing;
        return events.send(Event::Copying(*failing)).is_ok();
    }
    true
}

/// Starts the thread of the copies: its own connection, a copy a day (and one at the start), checked every hour for a
/// daemon that runs past midnight. The writer never makes a copy: a copy can wait for the system, an edit cannot
/// (FIX-62). The thread ends when the main loop is gone.
pub fn copies(data: &Path, backups: PathBuf, events: SyncSender<Event>) -> std::io::Result<()> {
    let path = data.join(FILE);
    std::thread::Builder::new()
        .name("copies".into())
        .spawn(move || {
            let mut conn = None;
            let mut copying = false;
            loop {
                if conn.is_none() {
                    conn = Connection::open(&path).ok();
                }
                if !daily(conn.as_ref(), &backups, &mut copying, &events) {
                    return;
                }
                std::thread::sleep(Duration::from_secs(3600));
            }
        })?;
    Ok(())
}

fn read_table<T: DeserializeOwned>(
    conn: &Connection,
    table: &str,
) -> Result<BTreeMap<String, T>, Bad> {
    let mut query = conn.prepare(&format!("SELECT id, body FROM {table}"))?;
    let rows = query.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut all = BTreeMap::new();
    for row in rows {
        let (id, body) = row?;
        // A body that does not parse may come from a newer CMVERSE: not damage.
        let body =
            serde_json::from_str(&body).map_err(|e| Bad::Other(format!("{table} {id}: {e}")))?;
        all.insert(id, body);
    }
    Ok(all)
}

fn read(conn: &Connection) -> Result<Stored, Bad> {
    let gone = conn.prepare("SELECT id FROM gone").and_then(|mut q| {
        q.query_map([], |r| r.get(0))?
            .collect::<Result<BTreeSet<String>, _>>()
    })?;
    let open = conn
        .query_row("SELECT value FROM meta WHERE key = 'open'", [], |r| {
            r.get(0)
        })
        .ok();
    let known = conn.prepare("SELECT name FROM edits").and_then(|mut q| {
        q.query_map([], |r| r.get(0))?
            .collect::<Result<BTreeSet<String>, _>>()
    })?;
    let heads = conn
        .prepare("SELECT kind, id, edit, time FROM heads")
        .and_then(|mut q| {
            q.query_map([], |r| {
                Ok((
                    (r.get(0)?, r.get(1)?),
                    (r.get(2)?, r.get::<_, i64>(3)?.unsigned_abs()),
                ))
            })?
            .collect::<Result<BTreeMap<_, _>, _>>()
        })?;
    Ok(Stored {
        library: Library {
            songs: read_table(conn, "songs")?,
            layouts: read_table(conn, "layouts")?,
            looks: read_table(conn, "looks")?,
            gone,
            breaks: BTreeMap::new(),
        },
        services: read_table(conn, "services")?,
        open,
        heads,
        known,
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
    for name in new.known.difference(&old.known) {
        tx.execute(
            "INSERT OR IGNORE INTO edits (name) VALUES (?1)",
            params![name],
        )
        .map_err(e)?;
    }
    for ((kind, id), (edit, time)) in new
        .heads
        .iter()
        .filter(|(k, h)| old.heads.get(*k) != Some(h))
    {
        tx.execute(
            "INSERT OR REPLACE INTO heads (kind, id, edit, time) VALUES (?1, ?2, ?3, ?4)",
            params![kind, id, edit, i64::try_from(*time).unwrap_or(i64::MAX)],
        )
        .map_err(e)?;
    }
    tx.commit().map_err(e)
}

/// The edits that turn `old` into `new`: every thing new or changed, every thing removed, and every thing that has no
/// head yet (a library from before edits).
fn make(old: &Stored, new: &Stored, who: &Who) -> Vec<Edit> {
    let time = edits::now_ms();
    let mut out = Vec::new();
    diff(
        &mut out,
        "song",
        &old.library.songs,
        &new.library.songs,
        (old, who, time),
    );
    diff(
        &mut out,
        "service",
        &old.services,
        &new.services,
        (old, who, time),
    );
    diff(
        &mut out,
        "layout",
        &old.library.layouts,
        &new.library.layouts,
        (old, who, time),
    );
    diff(
        &mut out,
        "look",
        &old.library.looks,
        &new.library.looks,
        (old, who, time),
    );
    out
}

fn diff<T: Serialize + PartialEq>(
    out: &mut Vec<Edit>,
    kind: &str,
    old: &BTreeMap<String, T>,
    new: &BTreeMap<String, T>,
    (heads, who, time): (&Stored, &Who, u64),
) {
    let head = |id: &String| heads.heads.get(&(kind.to_string(), id.clone()));
    for (id, value) in new {
        if head(id).is_none() || old.get(id) != Some(value) {
            if let Ok(body) = serde_json::to_value(value) {
                let after = head(id).map(|h| h.0.clone());
                out.push(Edit::new(kind, id, after, time, Some(body), who));
            }
        }
    }
    for id in old.keys().filter(|id| !new.contains_key(*id)) {
        let after = head(id).map(|h| h.0.clone());
        out.push(Edit::new(kind, id, after, time, None, who));
    }
}

/// The edits tried for one snapshot, kept while its transaction keeps failing: the files are not written again.
struct Round {
    who: Who,
    dir: PathBuf,
    tried: Option<(Stored, Vec<Edit>)>,
    /// Names of edits made for a snapshot that never got committed; their files go once a transaction succeeds.
    stale: Vec<String>,
    /// Where the names of committed edits go, to be delivered to the folder.
    folder: Option<Sender<Vec<String>>>,
    /// The names of the edits of the last commit, in the order they were made.
    sent: Vec<String>,
}

/// Writes `next` over `written`: the edits' files first, then ONE transaction. What the file holds after it.
fn attempt(
    conn: &mut Connection,
    written: &Stored,
    next: &Snapshot,
    round: &mut Round,
) -> Result<Stored, String> {
    let target = written.with(next);
    if round.tried.as_ref().is_none_or(|(t, _)| *t != target) {
        if let Some((_, old)) = round.tried.take() {
            round.stale.extend(old.into_iter().map(|e| e.name));
        }
        let made = make(written, &target, &round.who);
        round.tried = Some((target.clone(), made));
    }
    let made: Vec<&Edit> = round.tried.iter().flat_map(|(_, made)| made).collect();
    // Every file is on the disk before the transaction that names it.
    edits::write_all(&round.dir, &made).map_err(|e| format!("{}: {e}", round.dir.display()))?;
    let mut done = target;
    for edit in made {
        done.known.insert(edit.name.clone());
        done.heads.insert(
            (edit.kind.clone(), edit.id.clone()),
            (edit.name.clone(), edit.time),
        );
    }
    write(conn, written, &done)?;
    let names = round.tried.iter().flat_map(|(_, made)| made);
    round.sent = names.map(|e| e.name.clone()).collect();
    if let Some(folder) = &round.folder {
        let _ = folder.send(round.sent.clone());
    }
    round.tried = None;
    for name in round.stale.drain(..) {
        edits::remove(&round.dir, &name);
    }
    Ok(done)
}

/// Puts the body of `edit` in `map`, or removes the thing; whether the edit could be used.
fn put<T: serde::de::DeserializeOwned>(map: &mut BTreeMap<String, T>, edit: &Edit) -> bool {
    if edit.gone {
        map.remove(&edit.id);
        return true;
    }
    let Some(body) = edit.body.clone() else {
        return false;
    };
    match serde_json::from_value(body) {
        Ok(thing) => {
            map.insert(edit.id.clone(), thing);
            true
        }
        Err(e) => {
            log(format_args!("edit {}: {e}", edit.name));
            false
        }
    }
}

/// Takes the `lacking` edits, oldest first, into `stored` and the library file, in ONE transaction; on a
/// failure `stored` stays as it was read. Called before the start's own edits are made, so that these make none.
pub fn take_in_edits(conn: &mut Connection, stored: &mut Stored, lacking: Vec<Edit>) {
    if lacking.is_empty() {
        return;
    }
    let mut next = stored.clone();
    for edit in lacking {
        let key = (edit.kind.clone(), edit.id.clone());
        // ponytail: the newest edit wins; two edits of one thing from two computers are joined in VSA-04k.
        let used = next
            .heads
            .get(&key)
            .is_none_or(|(head, time)| edit.after.as_ref() == Some(head) || edit.time >= *time);
        let ok = !used
            || match edit.kind.as_str() {
                "song" => put::<Song>(&mut next.library.songs, &edit),
                "service" => put::<Service>(&mut next.services, &edit),
                "layout" => put::<Layout>(&mut next.library.layouts, &edit),
                "look" => put::<Look>(&mut next.library.looks, &edit),
                _ => false,
            };
        if !ok {
            continue;
        }
        if used {
            if edit.gone && edit.kind != "service" {
                next.library.gone.insert(edit.id.clone());
            }
            next.heads.insert(key, (edit.name.clone(), edit.time));
        }
        next.known.insert(edit.name);
    }
    match write(conn, stored, &next) {
        Ok(()) => *stored = next,
        Err(e) => log(format_args!("cannot take in the edits: {e}")),
    }
}

/// The library file after the start: the connection, what the file holds now, and what the writer still has to
/// write when the start's transaction failed.
pub struct Started {
    conn: Connection,
    written: Stored,
    pending: Option<Snapshot>,
    round: Round,
}

impl Started {
    /// The start's transaction failed: the writer is trying again.
    pub fn failed(&self) -> bool {
        self.pending.is_some()
    }

    /// The names of the outbox files the library knows: they are to be delivered to the folder.
    pub fn waiting(&self) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(&self.round.dir) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter_map(|f| f.strip_suffix(".json").map(String::from))
            .filter(|name| self.written.known.contains(name))
            .collect();
        // Older ones first, then those of the start's commit as they were made.
        names.sort_by_key(|n| {
            self.round
                .sent
                .iter()
                .position(|s| s == n)
                .map_or(0, |p| p + 1)
        });
        names
    }
}

/// Writes the start's result: the edits' files, then one transaction: what was `read` became `now`. Whether it was
/// committed.
pub fn commit(
    mut conn: Connection,
    read: Stored,
    now: Snapshot,
    who: Who,
    dir: PathBuf,
) -> (Started, bool) {
    let mut round = Round {
        who,
        dir,
        tried: None,
        stale: Vec::new(),
        folder: None,
        sent: Vec::new(),
    };
    let started = match attempt(&mut conn, &read, &now, &mut round) {
        Ok(written) => Started {
            conn,
            written,
            pending: None,
            round,
        },
        Err(e) => {
            log(format_args!("cannot save the library at the start: {e}"));
            Started {
                conn,
                written: read,
                pending: Some(now),
                round,
            }
        }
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
/// transaction. After a failure it tries again soon, 50 ms later for the first second, then
/// every second; it tells the main loop only when it starts failing or works again. Only a commit counts as written.
/// It ends when the sender is dropped, once what it was sent last is written (`finish`).
pub fn start(
    started: Started,
    folder: Option<Sender<Vec<String>>>,
    events: SyncSender<Event>,
) -> std::io::Result<(Sender<Snapshot>, JoinHandle<()>)> {
    let (tx, rx) = channel::<Snapshot>();
    let thread = std::thread::Builder::new()
        .name("library".into())
        .spawn(move || {
            let Started {
                mut conn,
                mut written,
                pending,
                mut round,
            } = started;
            round.folder = folder;
            let mut failing = pending.is_some();
            let mut since: Option<Instant> = None;
            // How many snapshots came, so that the main loop knows which of them are written (SNG-18).
            let mut received = 0u64;
            let mut next = match pending {
                Some(first) => first,
                None => match rx.recv() {
                    Ok(first) => {
                        received += 1;
                        first
                    }
                    Err(_) => return,
                },
            };
            loop {
                while let Ok(newer) = rx.try_recv() {
                    next = newer;
                    received += 1;
                }
                let failed = match attempt(&mut conn, &written, &next, &mut round) {
                    Ok(done) => {
                        written = done;
                        false
                    }
                    Err(e) => {
                        if !failing {
                            log(format_args!("cannot save the library: {e}"));
                        }
                        true
                    }
                };
                if failed != failing {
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
                        Ok(newer) => {
                            next = newer;
                            received += 1;
                        }
                        Err(RecvTimeoutError::Timeout) => {}
                        // Quit: what failed is still to be written.
                        Err(RecvTimeoutError::Disconnected) => std::thread::sleep(wait),
                    }
                } else {
                    since = None;
                    if events.send(Event::LibraryWritten(received)).is_err() {
                        return;
                    }
                    match rx.recv() {
                        Ok(newer) => {
                            next = newer;
                            received += 1;
                        }
                        Err(_) => return,
                    }
                }
            }
        })?;
    Ok((tx, thread))
}

/// At Quit: lets the writer write what it was sent last, and waits for that, `FINISH` at most (UI-14); with an
/// import being saved, `FINISH_IMPORT` (SNG-18).
pub fn finish(writer: Option<Sender<Snapshot>>, thread: Option<JoinHandle<()>>, importing: bool) {
    drop(writer);
    let Some(thread) = thread else { return };
    let began = Instant::now();
    let most = if importing { FINISH_IMPORT } else { FINISH };
    while !thread.is_finished() && began.elapsed() < most {
        std::thread::sleep(Duration::from_millis(10));
    }
}

const FINISH: Duration = Duration::from_secs(3);
const FINISH_IMPORT: Duration = Duration::from_secs(60);

/// The operator's line when the library cannot be saved.
pub fn failing_line(data: &Path) -> String {
    format!(
        "The library cannot be saved in “{}”: after a restart the changes would be lost.",
        data.display()
    )
}

/// The operator's line when the daily copy cannot be made.
pub fn copying_line(backups: &Path) -> String {
    format!(
        "No copy of the library can be made in “{}”.",
        backups.display()
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use cmverse_core::Song;
    use std::sync::mpsc::sync_channel;

    /// FIX-62: the copy a day is not the writer's. A copy can wait (macOS may ask the operator whether CMVERSE may
    /// write in the documents first); an edit cannot. Started without the thread of the copies, the writer writes
    /// the edit and makes no copy.
    #[test]
    fn eng_09_the_writer_of_the_library_makes_no_copy() {
        let data = std::env::temp_dir().join(format!("cmverse-fix-62-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let backups = data.join("Backups");
        let (conn, read, _) = open(&data, &backups).unwrap();
        let who = Who {
            by: "me".into(),
            computer: "here".into(),
        };
        let (started, ok) = commit(
            conn,
            read,
            (Library::default(), Service::default()),
            who,
            data.join("Edits"),
        );
        assert!(ok);
        let (events, _heard) = sync_channel(16);
        let (writer, _) = start(started, None, events).unwrap();
        let mut library = Library::default();
        let song: Song = serde_json::from_str(r#"{"id": "dawn", "title": "Dawn"}"#).unwrap();
        library.songs.insert(song.id.clone(), song);
        writer.send((library, Service::default())).unwrap();
        let reader = Connection::open(data.join(FILE)).unwrap();
        let end = Instant::now() + Duration::from_secs(2);
        while reader
            .query_row("SELECT count(*) FROM songs WHERE id = 'dawn'", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap_or(0)
            == 0
        {
            assert!(Instant::now() < end, "the edit is not written");
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!backups.exists(), "the writer made a copy");
        let _ = std::fs::remove_dir_all(&data);
    }
}
