//! Importing songs (SNG-10, SNG-16 to 18). The files are read, compared and made ready on a thread of their own; the
//! main loop only starts it, passes its messages on to the app that asked and takes the finished songs in. A thread
//! that is forgotten stops at the next file; when it hangs on a disk that does not answer, nothing waits for it.

use std::collections::hash_map::RandomState;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hasher};
use std::io::Read;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::SyncSender;
use std::sync::Arc;
use std::time::{Duration, Instant};

use cmverse_core::{phrase, Library, Prepared, Show, Song};
use cmverse_import::{Differs, Format, Found, Is, Known, Verdict};
use serde_json::{json, Value};

use crate::edits::now_ms;
use crate::log;
use crate::server::Event;
use crate::state::VERSION;

/// SNG-18.
const MOST_FILES: usize = 10_000;
const DEEPEST: usize = 8;
const FILE_LIMIT: u64 = 5 * 1024 * 1024;
const ENDINGS: [&str; 7] = ["txt", "xml", "cho", "crd", "chopro", "chordpro", "pro"];
/// At most five messages of progress a second.
const PROGRESS_EVERY: Duration = Duration::from_millis(200);

/// The lines an operator reads beside a row, but for the reader's own.
mod lines {
    pub const NEARLY: &str = "Only capitals, punctuation or breaks differ from yours.";
    pub const OTHER_WORDS: &str = "The same number, but other words than yours.";
    pub const SAME_TITLE: &str = "You already have a song with this title.";

    pub fn others(titles: &str) -> String {
        format!("Also like it in your library: {titles}.")
    }

    pub fn copy(title: &str, file: &str) -> String {
        if file.is_empty() {
            format!("The same as “{title}”, which is in this import too.")
        } else {
            format!("The same as “{title}” ({file}), which is in this import too.")
        }
    }

    pub fn alike(title: &str, file: &str) -> String {
        if file.is_empty() {
            format!("Like “{title}”, which is in this import too.")
        } else {
            format!("Like “{title}” ({file}), which is in this import too.")
        }
    }

    pub const CANNOT_OPEN: &str = "The file cannot be opened: it may be gone, or not be yours.";
    pub const CANNOT_LOOK: &str = "This folder cannot be looked into.";
    pub const NOT_A_FILE: &str = "This is not a file, so no song can be read from it.";
    pub const TOO_LARGE: &str = "The file is over 5 MB, which is too large for a song.";
    pub const BROKE: &str = "This file could not be read: something in it stopped the reader.";
    pub const NO_LIBRARY: &str = "The library cannot be opened: the songs are not kept.";
    pub const STOPPED: &str = "The import stopped: something went wrong in it.";
}

/// A command of an app about an import.
pub enum Ask {
    Read {
        import: String,
        paths: Vec<PathBuf>,
        text: Option<String>,
    },
    Row {
        import: String,
        row: usize,
    },
    Save {
        import: String,
        leave: Vec<usize>,
        both: Vec<usize>,
    },
    Cancel {
        import: String,
    },
}

/// What the thread of an import tells the main loop.
pub enum Said {
    /// A message for the app.
    Progress(String),
    Listed(Box<Listed>),
    /// The thread stopped by a fault.
    Broke,
}

/// What was found, ready to be saved.
pub struct Listed {
    list: String,
    rows: Vec<Row>,
}

struct Row {
    /// The answer to `import_row`; none for a file that was not read.
    texts: Option<String>,
    /// The song to save, and whether it is beside one of yours (`changed`).
    song: Option<(bool, Prepared)>,
}

struct Current {
    import: String,
    serial: u64,
    stop: Arc<AtomicBool>,
    listed: Option<Box<Listed>>,
}

/// Songs that are taken in and not yet known to be on the disk.
struct Waiting {
    /// None once the app has gone on to another import, or is gone.
    app: Option<u64>,
    import: String,
    added: usize,
    /// The number of the snapshot that has them; none when there is no writer.
    at: Option<u64>,
    told_failed: bool,
}

pub struct Imports {
    events: SyncSender<Event>,
    serial: u64,
    /// One per app.
    current: HashMap<u64, Current>,
    /// The import whose songs were just taken in, until `handed`.
    taken: Option<String>,
    waiting: Vec<Waiting>,
    due: Vec<(u64, String)>,
}

fn imported(import: &str, added: usize, why: Option<&str>) -> String {
    json!({"v": VERSION, "type": "imported", "import": import, "added": added,
           "saved": why.is_none(), "why": why})
    .to_string()
}

fn progress(import: &str, phase: &str, done: usize, of: Option<usize>) -> String {
    json!({"v": VERSION, "type": "import_progress", "import": import, "phase": phase,
           "done": done, "of": of})
    .to_string()
}

impl Imports {
    pub fn new(events: SyncSender<Event>) -> Imports {
        Imports {
            events,
            serial: 0,
            current: HashMap::new(),
            taken: None,
            waiting: Vec::new(),
            due: Vec::new(),
        }
    }

    /// Does what `app` asks. `Some` when songs came into the show: the caller hands the library to its writer and
    /// calls `handed`. The `Err` is for the app.
    pub fn ask(&mut self, app: u64, ask: Ask, show: &mut Show) -> Result<Option<usize>, String> {
        match ask {
            Ask::Read {
                import,
                paths,
                text,
            } => {
                self.gone(app);
                self.serial += 1;
                let stop = Arc::new(AtomicBool::new(false));
                let job = Job {
                    app,
                    serial: self.serial,
                    import: import.clone(),
                    stop: stop.clone(),
                    events: self.events.clone(),
                    said: None,
                };
                // Only the copy is made here: the thread compares with the library as it is now.
                let library = show.library().clone();
                std::thread::Builder::new()
                    .name("import".into())
                    .spawn(move || job.run(&paths, text.as_deref(), &library))
                    .map_err(|e| {
                        log(format_args!("cannot start an import: {e}"));
                        "The import cannot be started.".to_string()
                    })?;
                let current = Current {
                    import,
                    serial: self.serial,
                    stop,
                    listed: None,
                };
                self.current.insert(app, current);
            }
            Ask::Row { import, row } => {
                let texts = self
                    .listed(app, &import)?
                    .rows
                    .get(row)
                    .and_then(|r| r.texts.clone())
                    .ok_or_else(|| format!("The import has no song in row {row}."))?;
                self.due.push((app, texts));
            }
            Ask::Save {
                import,
                leave,
                both,
            } => {
                self.listed(app, &import)?;
                let Some(listed) = self.current.remove(&app).and_then(|c| c.listed) else {
                    return Ok(None);
                };
                let leave: HashSet<usize> = leave.into_iter().collect();
                let both: HashSet<usize> = both.into_iter().collect();
                let songs: Vec<Prepared> = listed
                    .rows
                    .into_iter()
                    .enumerate()
                    .filter_map(|(n, row)| {
                        let (changed, song) = row.song?;
                        let wanted = if changed {
                            both.contains(&n)
                        } else {
                            !leave.contains(&n)
                        };
                        wanted.then_some(song)
                    })
                    .collect();
                let added = show.add_songs(songs);
                if added == 0 {
                    self.due.push((app, imported(&import, 0, None)));
                    return Ok(None);
                }
                let saving = progress(&import, "saving", 0, Some(added));
                self.due.push((app, saving));
                self.taken = Some(import);
                return Ok(Some(added));
            }
            Ask::Cancel { import } => {
                if self.current.get(&app).is_some_and(|c| c.import == import) {
                    self.forget(app);
                }
            }
        }
        Ok(None)
    }

    fn listed(&self, app: u64, import: &str) -> Result<&Listed, String> {
        self.current
            .get(&app)
            .filter(|c| c.import == import)
            .and_then(|c| c.listed.as_deref())
            .ok_or_else(|| format!("There is no list of an import “{import}”."))
    }

    fn forget(&mut self, app: u64) {
        if let Some(current) = self.current.remove(&app) {
            current.stop.store(true, Ordering::Relaxed);
        }
    }

    /// The app is gone, or begins another import: a list is forgotten, a saving goes on without a word to it.
    pub fn gone(&mut self, app: u64) {
        self.forget(app);
        for waiting in &mut self.waiting {
            if waiting.app == Some(app) {
                waiting.app = None;
            }
        }
    }

    /// The songs `app` saved went to the writer as snapshot `at`; `why` when the library cannot be saved now.
    pub fn handed(&mut self, app: u64, added: usize, at: Option<u64>, why: Option<&str>) {
        let Some(import) = self.taken.take() else {
            return;
        };
        let why = why.or(at.is_none().then_some(lines::NO_LIBRARY));
        if let Some(why) = why {
            self.due.push((app, imported(&import, added, Some(why))));
        }
        self.waiting.push(Waiting {
            app: Some(app),
            import,
            added,
            at,
            told_failed: why.is_some(),
        });
    }

    /// The writer committed the snapshots up to `written`.
    pub fn written(&mut self, written: u64) {
        let due = &mut self.due;
        self.waiting.retain(|w| {
            let there = w.at.is_some_and(|at| at <= written);
            if let (true, Some(app)) = (there, w.app) {
                due.push((app, imported(&w.import, w.added, None)));
            }
            !there
        });
    }

    /// The library cannot be saved.
    pub fn failing(&mut self, why: &str) {
        for w in self.waiting.iter_mut().filter(|w| !w.told_failed) {
            w.told_failed = true;
            if let Some(app) = w.app {
                self.due
                    .push((app, imported(&w.import, w.added, Some(why))));
            }
        }
    }

    /// Whether songs are on their way to the disk.
    pub fn saving(&self) -> bool {
        self.waiting.iter().any(|w| w.at.is_some())
    }

    /// What a thread said; nothing is heard of one that was forgotten.
    pub fn heard(&mut self, app: u64, serial: u64, said: Said) {
        let Some(current) = self.current.get_mut(&app).filter(|c| c.serial == serial) else {
            return;
        };
        match said {
            Said::Progress(message) => self.due.push((app, message)),
            Said::Listed(mut listed) => {
                self.due.push((app, std::mem::take(&mut listed.list)));
                current.listed = Some(listed);
            }
            Said::Broke => {
                // Its sheet hears it as a list with that one line.
                let row = json!({"row": 0, "is": "unread", "title": "Import", "file": "", "format": null,
                    "against": null, "differs": [], "says": [], "why": lines::STOPPED});
                let list = json!({"v": VERSION, "type": "import_list", "import": current.import,
                    "rows": [row], "passed": 0, "more": 0, "deeper": 0});
                self.due.push((app, list.to_string()));
            }
        }
    }

    /// The messages that are to go out, each with the app it is for.
    pub fn due(&mut self) -> Vec<(u64, String)> {
        std::mem::take(&mut self.due)
    }
}

/// One import, on its thread.
struct Job {
    app: u64,
    serial: u64,
    import: String,
    stop: Arc<AtomicBool>,
    events: SyncSender<Event>,
    /// When progress was said last.
    said: Option<Instant>,
}

/// The files to read, those passed by and what could not be looked into.
#[derive(Default)]
struct Files {
    /// The file and its path from the chosen folder.
    read: Vec<(PathBuf, String)>,
    passed: usize,
    unread: Vec<String>,
    /// Folders below the deepest level.
    deeper: usize,
}

/// A song or a file that could not be read, before the rows are sorted and numbered.
struct Judged {
    /// The order of the groups: changed, unread, new, same.
    group: Group,
    title: String,
    file: String,
    format: Option<Format>,
    against: Option<String>,
    differs: Vec<&'static str>,
    says: Vec<String>,
    look: Vec<String>,
    why: Option<String>,
    /// Theirs and yours, and the song to save.
    song: Option<(Value, Value, Option<Prepared>)>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Group {
    Changed,
    Unread,
    New,
    Same,
}

impl Judged {
    fn unread(file: String, why: impl Into<String>) -> Judged {
        let name = file.rsplit('/').next().unwrap_or_default();
        let title = if name.is_empty() {
            "Pasted text".into()
        } else {
            name.to_string()
        };
        Judged {
            group: Group::Unread,
            title,
            file,
            format: None,
            against: None,
            differs: Vec::new(),
            says: Vec::new(),
            look: Vec::new(),
            why: Some(why.into()),
            song: None,
        }
    }
}

fn hidden(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|n| n.to_string_lossy().starts_with('.'))
}

/// The path from `root`, with `/`; of `root` itself its name.
fn from_root(root: &Path, path: &Path) -> String {
    let parts: Vec<_> = path
        .strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect();
    if parts.is_empty() {
        let name = root.file_name().unwrap_or(root.as_os_str());
        return name.to_string_lossy().into_owned();
    }
    parts.join("/")
}

/// The bytes of a file, or why it is not read.
fn bytes(path: &Path) -> Result<Vec<u8>, &'static str> {
    let cannot = |e: std::io::Error| {
        log(format_args!("{}: {e}", path.display()));
        lines::CANNOT_OPEN
    };
    // Asked before it is opened: a pipe would wait for ever, and a large file is not read at all.
    let meta = std::fs::metadata(path).map_err(cannot)?;
    if !meta.is_file() {
        return Err(lines::NOT_A_FILE);
    }
    if meta.len() > FILE_LIMIT {
        return Err(lines::TOO_LARGE);
    }
    let mut bytes = Vec::new();
    let file = std::fs::File::open(path).map_err(cannot)?;
    file.take(FILE_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(cannot)?;
    Ok(bytes)
}

fn format_name(format: Format) -> &'static str {
    match format {
        Format::Text => "Text",
        Format::ChordPro => "ChordPro",
        Format::OpenLyrics => "OpenLyrics",
        Format::OpenSong => "OpenSong",
    }
}

fn difference(differs: Differs) -> &'static str {
    match differs {
        Differs::Title => "title",
        Differs::Authors => "authors",
        Differs::Copyright => "copyright",
        Differs::Number => "number",
        Differs::Key => "key",
        Differs::Tempo => "tempo",
        Differs::Words => "words",
        Differs::Chords => "chords",
        Differs::Order => "order",
        Differs::Translations => "translations",
    }
}

/// The songs judged so far: the library's, and those of this import that are new or changed.
struct Judge<'a> {
    library: &'a Library,
    there: Known,
    here: Known,
    /// Title and file of each song in `here`, by its id there.
    new: Vec<(String, String)>,
    ids: HashSet<String>,
}

impl Judge<'_> {
    /// An id no song has or had.
    fn id(&mut self) -> String {
        loop {
            let random = RandomState::new().build_hasher().finish();
            let id = format!("i{:013x}-{random:016x}", now_ms());
            let used = self.library.songs.contains_key(&id) || self.library.gone.contains(&id);
            if !used && self.ids.insert(id.clone()) {
                return id;
            }
        }
    }

    fn title(&self, id: &str) -> &str {
        self.library.songs.get(id).map_or("", |s| s.title.as_str())
    }

    /// A song the library has not got as it is, against those of this import; `New` when none of them is it.
    fn among_new(
        &mut self,
        song: &Song,
        file: &str,
        says: &mut Vec<String>,
        look: &mut Vec<String>,
    ) -> Group {
        let here = self.here.judge(song);
        let alike = here.against.and_then(|id| id.parse::<usize>().ok());
        match here.is {
            Is::Same { .. } => {
                if let Some((title, other)) = alike.and_then(|n| self.new.get(n)) {
                    says.push(lines::copy(title, other));
                }
                return Group::Same;
            }
            Is::Changed(_) => {
                if let Some((title, other)) = alike.and_then(|n| self.new.get(n)) {
                    look.push(lines::alike(title, other));
                }
            }
            Is::New => {}
        }
        let mut known = song.clone();
        known.id = self.new.len().to_string();
        self.here.add(&known);
        self.new.push((known.title, file.to_string()));
        Group::New
    }

    fn judge(&mut self, found: Found, file: &str) -> Judged {
        let Found {
            mut song,
            format,
            mut says,
            mut look,
        } = found;
        let Verdict {
            is,
            mut against,
            others,
            other_words,
            same_title,
        } = self.there.judge(&song);
        let mut differs = Vec::new();
        let mut group = match is {
            Is::New => {
                if same_title.is_some() {
                    look.push(lines::SAME_TITLE.into());
                }
                self.among_new(&song, file, &mut says, &mut look)
            }
            Is::Same { nearly } => {
                if nearly {
                    says.push(lines::NEARLY.into());
                }
                Group::Same
            }
            Is::Changed(found) => {
                differs = found.into_iter().map(difference).collect();
                Group::Changed
            }
        };
        // A second file of one changed song is not a second choice.
        if group == Group::Changed
            && self.among_new(&song, file, &mut says, &mut look) == Group::Same
        {
            group = Group::Same;
            differs.clear();
            against = None;
        }
        if other_words {
            look.push(lines::OTHER_WORDS.into());
        }
        if !others.is_empty() {
            let titles: Vec<String> = others
                .iter()
                .map(|id| format!("“{}”", self.title(id)))
                .collect();
            look.push(lines::others(&titles.join(", ")));
        }
        let theirs = json!(song.typed());
        let yours = against.as_ref().and_then(|id| self.library.songs.get(id));
        let yours = json!(yours.map(Song::typed));
        let title = song.title.clone();
        let save = (group != Group::Same).then(|| {
            song.id = self.id();
            Prepared::new(song)
        });
        Judged {
            group,
            title,
            file: file.to_string(),
            format: Some(format),
            against,
            differs,
            says,
            look,
            why: None,
            song: Some((theirs, yours, save)),
        }
    }

    /// The songs in one file, each judged. A fault in it stops this file only.
    fn file(&mut self, name: &str, file: &str, bytes: &[u8], rows: &mut Vec<Judged>) {
        let read = catch_unwind(AssertUnwindSafe(|| {
            let found = cmverse_import::read(name, bytes)?;
            Ok::<_, String>(
                found
                    .into_iter()
                    .map(|f| self.judge(f, file))
                    .collect::<Vec<_>>(),
            )
        }));
        match read {
            Ok(Ok(judged)) => rows.extend(judged),
            Ok(Err(why)) => rows.push(Judged::unread(file.to_string(), why)),
            Err(_) => rows.push(Judged::unread(file.to_string(), lines::BROKE)),
        }
    }
}

impl Job {
    fn run(mut self, paths: &[PathBuf], text: Option<&str>, library: &Library) {
        match catch_unwind(AssertUnwindSafe(|| self.list(paths, text, library))) {
            Ok(Some(listed)) => self.tell(Said::Listed(Box::new(listed))),
            Ok(None) => {}
            Err(_) => {
                log("an import stopped by a fault");
                self.tell(Said::Broke);
            }
        }
    }

    fn tell(&self, said: Said) {
        let _ = self.events.send(Event::Import(self.app, self.serial, said));
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn progress(&mut self, done: usize, of: Option<usize>) {
        if self.said.is_none_or(|s| s.elapsed() >= PROGRESS_EVERY) {
            self.said = Some(Instant::now());
            self.tell(Said::Progress(progress(&self.import, "reading", done, of)));
        }
    }

    /// Looks through a folder `deep` below the chosen one, `root`.
    fn walk(&mut self, root: &Path, dir: &Path, deep: usize, files: &mut Files) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            files.unread.push(from_root(root, dir));
            return;
        };
        for entry in entries {
            if self.stopped() {
                return;
            }
            self.progress(0, None);
            let Ok((path, kind)) = entry.and_then(|e| Ok((e.path(), e.file_type()?))) else {
                files.unread.push(from_root(root, dir));
                continue;
            };
            if hidden(&path) || kind.is_symlink() {
                continue;
            }
            let song_file = || {
                // OpenSong's files are called as the song is, so a title's dot (`Mt. Zion`, `Psalm 119.1`) starts no
                // ending: what has a space in it, or is only digits (also: nothing), is none.
                let ending = path.extension().filter(|e| {
                    let e = e.to_string_lossy();
                    !e.contains(' ') && !e.chars().all(|c| c.is_ascii_digit())
                });
                ending.is_none_or(|e| ENDINGS.iter().any(|x| e.eq_ignore_ascii_case(x)))
            };
            if kind.is_dir() {
                if deep < DEEPEST {
                    self.walk(root, &path, deep + 1, files);
                } else {
                    files.deeper += 1;
                }
            } else if song_file() {
                let file = from_root(root, &path);
                files.read.push((path, file));
            } else {
                files.passed += 1;
            }
        }
    }

    /// Everything that was found; none when the import is forgotten.
    fn list(&mut self, paths: &[PathBuf], text: Option<&str>, library: &Library) -> Option<Listed> {
        let mut files = Files::default();
        if text.is_none() {
            for path in paths {
                if path.is_dir() {
                    self.walk(path, path, 0, &mut files);
                } else {
                    // A file that was chosen is read whatever its name.
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    files.read.push((path.clone(), name.into_owned()));
                }
            }
        }
        files.read.sort();
        let more = files.read.len().saturating_sub(MOST_FILES);
        files.read.truncate(MOST_FILES);
        let mut judge = Judge {
            library,
            there: Known::new(&library.songs),
            here: Known::default(),
            new: Vec::new(),
            ids: HashSet::new(),
        };
        let mut rows: Vec<Judged> = files
            .unread
            .into_iter()
            .map(|folder| Judged::unread(folder, lines::CANNOT_LOOK))
            .collect();
        if let Some(text) = text {
            judge.file("", "", text.as_bytes(), &mut rows);
        }
        let of = files.read.len();
        for (done, (path, file)) in files.read.into_iter().enumerate() {
            if self.stopped() {
                return None;
            }
            self.progress(done, Some(of));
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            match bytes(&path) {
                Ok(bytes) => judge.file(&name, &file, &bytes, &mut rows),
                Err(why) => rows.push(Judged::unread(file, why)),
            }
        }
        (!self.stopped()).then(|| self.listed(rows, files.passed, more, files.deeper))
    }

    /// Sorted, numbered and written out.
    fn listed(&self, mut rows: Vec<Judged>, passed: usize, more: usize, deeper: usize) -> Listed {
        rows.sort_by_cached_key(|r| (r.group, phrase(&r.title), r.title.clone(), r.file.clone()));
        let mut said = Vec::with_capacity(rows.len());
        let mut kept = Vec::with_capacity(rows.len());
        for (row, r) in rows.into_iter().enumerate() {
            let is = match r.group {
                Group::Changed => "changed",
                Group::Unread => "unread",
                Group::New => "new",
                Group::Same => "same",
            };
            said.push(
                json!({"row": row, "is": is, "title": r.title, "file": r.file,
                "format": r.format.map(format_name), "against": r.against, "differs": r.differs,
                "says": r.says, "look": r.look, "why": r.why}),
            );
            let (texts, song) = match r.song {
                Some((theirs, yours, song)) => {
                    let texts = json!({"v": VERSION, "type": "import_row", "import": self.import,
                        "row": row, "theirs": theirs, "yours": yours});
                    (Some(texts.to_string()), song)
                }
                None => (None, None),
            };
            let song = song.map(|s| (r.group == Group::Changed, s));
            kept.push(Row { texts, song });
        }
        let list = json!({"v": VERSION, "type": "import_list", "import": self.import,
            "rows": said, "passed": passed, "more": more, "deeper": deeper});
        Listed {
            list: list.to_string(),
            rows: kept,
        }
    }
}
