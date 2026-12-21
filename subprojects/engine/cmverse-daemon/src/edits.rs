//! Edits as files (LIB-03): each saved edit of a song, service, layout or look is a new file that never changes,
//! with the whole thing, the edit it builds on, the time, who and which computer.

use std::collections::hash_map::RandomState;
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::log;

/// Who made an edit, on which computer; worked out once at the start.
#[derive(Clone)]
pub struct Who {
    pub by: String,
    pub computer: String,
}

/// The user and the computer this daemon runs for; never empty.
pub fn who() -> Who {
    let env = |key: &str| std::env::var(key).ok().filter(|v| !v.trim().is_empty());
    let host = || {
        let out = Command::new("hostname").output().ok()?;
        let name = String::from_utf8(out.stdout).ok()?.trim().to_string();
        (!name.is_empty()).then_some(name)
    };
    Who {
        by: env("USER")
            .or_else(|| env("USERNAME"))
            .unwrap_or_else(|| "unknown".into()),
        computer: env("COMPUTERNAME")
            .or_else(host)
            .unwrap_or_else(|| "unknown".into()),
    }
}

/// Until a folder is chosen: `Library/Edits` in the data folder.
pub fn folder(data: &Path) -> PathBuf {
    data.join("Library").join("Edits")
}

/// Where edits wait to go to the folder: `Outbox` in the data folder, on this computer.
pub fn outbox(data: &Path) -> PathBuf {
    data.join("Outbox")
}

/// Now, in milliseconds since the epoch.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(0))
}

/// One edit: the file's content, and its name (the file without `.json`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Edit {
    #[serde(skip)]
    pub name: String,
    pub v: u32,
    pub kind: String,
    pub id: String,
    /// The name of the edit this one builds on.
    pub after: Option<String>,
    pub time: u64,
    pub by: String,
    pub computer: String,
    /// The thing whole; none when the edit removes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gone: bool,
}

impl Edit {
    /// A new edit with a name of its own; no `body` is a removal.
    pub fn new(
        kind: &str,
        id: &str,
        after: Option<String>,
        time: u64,
        body: Option<Value>,
        who: &Who,
    ) -> Edit {
        let random = RandomState::new().build_hasher().finish();
        Edit {
            name: format!("{time:013}-{random:016x}"),
            v: 1,
            kind: kind.into(),
            id: id.into(),
            after,
            time,
            by: who.by.clone(),
            computer: who.computer.clone(),
            gone: body.is_none(),
            body,
        }
    }
}

/// Writes the edit as a file in `dir`, whole or not at all; one that is there is never written again. After
/// `save.rs` `write`.
pub fn write(dir: &Path, edit: &Edit) -> io::Result<()> {
    let path = dir.join(format!("{}.json", edit.name));
    if path.exists() {
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    write_bytes(
        dir,
        &edit.name,
        &serde_json::to_vec(edit).map_err(io::Error::other)?,
    )
}

/// Writes the file of an edit in `dir`, which must be there: a temporary file, synced, renamed.
pub fn write_bytes(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    let path = dir.join(format!("{name}.json"));
    let tmp = dir.join(format!("{name}.json.tmp"));
    let mut file = File::create(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, &path)?;
    // The rename itself must survive a power cut; not every system lets a folder be synced.
    #[cfg(unix)]
    let _ = File::open(dir).and_then(|folder| folder.sync_all());
    Ok(())
}

/// Removes the file of an edit that was never committed.
pub fn remove(dir: &Path, name: &str) {
    let _ = fs::remove_file(dir.join(format!("{name}.json")));
}

/// The edits in `dir` whose names are not in `known`, the oldest first. A file that cannot be read or is no edit is
/// passed by.
pub fn lacking(dir: &Path, known: &BTreeSet<String>) -> Vec<Edit> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut all: Vec<Edit> = entries
        .filter_map(|e| {
            let path = e.ok()?.path();
            let name = path
                .file_name()?
                .to_str()?
                .strip_suffix(".json")?
                .to_string();
            if known.contains(&name) {
                return None;
            }
            let edit = fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|text| serde_json::from_str::<Edit>(&text).map_err(|e| e.to_string()));
            match edit {
                Ok(edit) => Some(Edit { name, ..edit }),
                Err(e) => {
                    log(format_args!("{}: {e}", path.display()));
                    None
                }
            }
        })
        .collect();
    all.sort_by(|a, b| (a.time, &a.name).cmp(&(b.time, &b.name)));
    all
}
