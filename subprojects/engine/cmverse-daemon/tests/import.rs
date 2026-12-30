//! An import on the real program (SNG-10, SNG-16, SNG-18): the list before anything is saved, what is saved then, and Go
//! meanwhile. The songs are made up.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{fixture, folder, App, Daemon};
use serde_json::{json, Value};

fn songs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../cmverse-import/tests/songs")
}

/// The next message of this kind, others passed by.
fn wait(app: &mut App, kind: &str) -> Value {
    wait_for(app, kind, Duration::from_secs(30))
}

fn wait_for(app: &mut App, kind: &str, time: Duration) -> Value {
    app.0.get_ref().set_read_timeout(Some(time)).unwrap();
    let end = Instant::now() + time;
    loop {
        let message = app.next();
        if message["type"] == kind {
            let time = Duration::from_secs(1);
            app.0.get_ref().set_read_timeout(Some(time)).unwrap();
            return message;
        }
        assert!(message["type"] != "error", "{message}");
        assert!(Instant::now() < end, "no {kind}: {message}");
    }
}

fn list(app: &mut App, paths: &[&Path]) -> Value {
    app.send(json!({"cmd": "import", "import": "i1", "paths": paths}));
    let list = wait(app, "import_list");
    assert_eq!(list["import"], "i1");
    list
}

fn pasted(app: &mut App, text: &str) -> Value {
    app.send(json!({"cmd": "import", "import": "p", "text": text}));
    wait(app, "import_list")
}

fn rows<'a>(list: &'a Value, is: &str) -> Vec<&'a Value> {
    let rows = list["rows"].as_array().unwrap();
    rows.iter().filter(|r| r["is"] == is).collect()
}

fn titles(state: &Value) -> Vec<&str> {
    let songs = state["songs"].as_array().unwrap();
    songs.iter().map(|s| s["title"].as_str().unwrap()).collect()
}

/// The fixture's song with another second verse.
const CHANGED: &str = "Morning Over Water\n\n[Verse 1]\nThe morning comes over the water\nand every window is gold\n\n\
    [Chorus]\nSing, for the night is behind us\n\n[Verse 2]\nThe harbour is singing already\n\n[Bridge]\nHold on, hold on\n";

#[test]
fn sng_10_a_folder_is_listed_first_and_saved_when_asked() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let (mut app, mut other) = (daemon.app(), daemon.app());
    let before = app.state();
    other.state();
    let found = list(&mut app, &[&songs()]);
    let new: Vec<&str> = rows(&found, "new")
        .iter()
        .map(|r| r["title"].as_str().unwrap())
        .collect();
    assert_eq!(
        new,
        [
            "Bread for the Road",
            "Café at the Corner",
            "Lamps Along the Harbour",
            "Stone Bridge",
            "Winter Orchard"
        ]
    );
    let unread = rows(&found, "unread");
    assert_eq!(unread.len(), 2, "{found}");
    assert!(
        unread.iter().all(|r| r["why"].as_str().unwrap().len() > 10),
        "{found}"
    );
    assert!(
        unread
            .iter()
            .any(|r| r["file"].as_str().unwrap().ends_with("deeper/broken.xml")),
        "{found}"
    );
    assert_eq!(found["passed"], 1, "the picture: {found}");
    // Nothing is saved and nobody else hears of it.
    other.nothing_said();
    let leave = rows(&found, "new")[0]["row"].clone();
    app.send(json!({"cmd": "import_save", "import": "i1", "leave": [leave], "both": []}));
    let done = wait(&mut app, "imported");
    assert_eq!(
        (&done["added"], &done["saved"]),
        (&json!(4), &json!(true)),
        "{done}"
    );
    let state = other.until(Duration::from_secs(5), |s| {
        titles(s).len() == titles(&before).len() + 4
    });
    assert!(
        titles(&state).contains(&"Stone Bridge") && !titles(&state).contains(&"Bread for the Road")
    );
    assert_eq!(
        (&state["service"], &state["live"]),
        (&before["service"], &before["live"])
    );
    // They are on the disk: a power cut now loses nothing. The same folder again is the same.
    drop(daemon);
    let daemon = Daemon::start_in(&data, None);
    let mut app = daemon.app();
    assert_eq!(titles(&app.state()), titles(&state));
    let again = list(&mut app, &[&songs()]);
    assert_eq!(
        (
            rows(&again, "same").len(),
            rows(&again, "new").len(),
            rows(&again, "changed").len()
        ),
        (4, 1, 0),
        "{again}"
    );
}

#[test]
fn sng_10_a_changed_song_stays_yours_or_comes_beside_it() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    let before = titles(&app.state()).len();
    let found = pasted(&mut app, CHANGED);
    let row = &found["rows"][0];
    assert_eq!(
        (&row["is"], &row["against"], &row["differs"]),
        (&json!("changed"), &json!("morning"), &json!(["words"])),
        "{found}"
    );
    app.send(json!({"cmd": "import_row", "import": "p", "row": row["row"]}));
    let both = wait(&mut app, "import_row");
    assert!(
        both["theirs"]["text"]
            .as_str()
            .unwrap()
            .contains("singing already"),
        "{both}"
    );
    assert!(
        both["yours"]["text"]
            .as_str()
            .unwrap()
            .contains("waking in silence"),
        "{both}"
    );
    // Nothing chosen: nothing changes.
    app.send(json!({"cmd": "import_save", "import": "p", "leave": [], "both": []}));
    assert_eq!(wait(&mut app, "imported")["added"], 0);
    let found = pasted(&mut app, CHANGED);
    app.send(json!({"cmd": "import_save", "import": "p", "leave": [], "both": [found["rows"][0]["row"]]}));
    let state = wait(&mut app, "state");
    assert_eq!(titles(&state).len(), before + 1);
    assert_eq!(wait(&mut app, "imported")["added"], 1);
    app.send(json!({"cmd": "open_song", "song": "morning"}));
    let yours = wait(&mut app, "song");
    assert!(
        yours["song"]["text"]
            .as_str()
            .unwrap()
            .contains("waking in silence"),
        "{yours}"
    );
}

#[test]
fn sng_16_alike_songs_in_one_import() {
    let dir = folder();
    let text = "Two Roads\n\n[Verse 1]\nOne of the two roads goes to the sea\n";
    std::fs::write(dir.join("a.txt"), text).unwrap();
    std::fs::write(dir.join("b.txt"), text).unwrap();
    std::fs::write(
        dir.join("c.txt"),
        text.replace("sea", "sea\n\n[Verse 2]\nThe other goes home"),
    )
    .unwrap();
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let found = list(&mut app, &[&dir]);
    // The one that is the same is taken once; the longer one is new, and its row says that they are alike.
    let (new, same) = (rows(&found, "new"), rows(&found, "same"));
    assert_eq!((new.len(), same.len()), (2, 1), "{found}");
    assert_eq!(same[0]["file"], "b.txt");
    let longer = new.iter().find(|r| r["file"] == "c.txt").unwrap();
    assert!(!longer["look"].as_array().unwrap().is_empty(), "{found}");
}

#[test]
fn sng_18_cancel_and_what_is_not_there() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    app.send(json!({"cmd": "import", "import": "gone", "paths": ["/nowhere/at/all.txt"]}));
    let found = wait(&mut app, "import_list");
    assert_eq!(rows(&found, "unread").len(), 1, "{found}");
    list(&mut app, &[&songs()]);
    app.send(json!({"cmd": "import_cancel", "import": "i1"}));
    // Forgotten: there is nothing to save any more.
    app.send(json!({"cmd": "import_save", "import": "i1", "leave": [], "both": []}));
    assert!(!app.error().is_empty());
}

#[test]
fn sng_16_two_files_of_one_changed_song() {
    let dir = folder();
    let daemon = Daemon::start(&common::changed("yours.json", |file| {
        file["library"]["songs"]["roads"] = json!({"id": "roads", "title": "Two Roads",
            "parts": [{"label": "V1", "text": "One of the two roads goes to the sea"}]});
    }));
    let text = "Two Roads\n\n[Verse 1]\nOne of the two roads goes to the hills\n";
    std::fs::write(dir.join("a.txt"), text).unwrap();
    std::fs::write(dir.join("b.txt"), text).unwrap();
    std::fs::write(dir.join("c.txt"), text.replace("hills", "hills\nand back")).unwrap();
    let mut app = daemon.app();
    app.state();
    let found = list(&mut app, &[&dir]);
    // The copy in another folder is taken once; one with more words is a choice of its own, and says that they are alike.
    let (changed, same) = (rows(&found, "changed"), rows(&found, "same"));
    assert_eq!((changed.len(), same.len()), (2, 1), "{found}");
    assert_eq!(same[0]["file"], "b.txt");
    assert_eq!(
        same[0]["says"][1], "The same as “Two Roads” (a.txt), which is in this import too.",
        "{found}"
    );
    let other = changed.iter().find(|r| r["file"] == "c.txt").unwrap();
    assert!(!other["look"].as_array().unwrap().is_empty(), "{found}");
}

/// Hidden files and links are passed by, and folders are read eight deep.
#[cfg(unix)]
#[test]
fn sng_18_hidden_files_links_and_deep_folders() {
    let dir = folder();
    let text = |n: &str| format!("{n}\n\n[Verse 1]\nThe words of {n} go on and on\n");
    std::fs::write(dir.join(".hidden.txt"), text("Hidden")).unwrap();
    std::os::unix::fs::symlink(&dir, dir.join("around")).unwrap();
    let mut deep = dir.clone();
    for level in 1..=10 {
        deep = deep.join(format!("d{level}"));
        std::fs::create_dir(&deep).unwrap();
        std::fs::write(deep.join("s.txt"), text(&format!("Level {level}"))).unwrap();
    }
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let found = list(&mut app, &[&dir]);
    let mut names: Vec<&str> = rows(&found, "new")
        .iter()
        .map(|r| r["title"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        (1..=8).map(|l| format!("Level {l}")).collect::<Vec<_>>()
    );
    // The ninth is not looked into, and that is said.
    assert_eq!(found["deeper"], 1, "{found}");
}

/// FIX-130: OpenSong's files are called as the song is and have no ending, also when the title has a dot.
#[test]
fn sng_18_a_title_with_a_dot_in_it_is_no_ending() {
    let dir = folder();
    let named = [
        "1. Amazing Lamp",
        "St. Patrick",
        "Mt. Zion No. 2",
        // FIX-140: a number is no ending either.
        "Mt. Zion No.3",
        "Psalm 119.1",
    ];
    // Windows takes no name that ends in a dot.
    let named = named.into_iter().chain((!cfg!(windows)).then_some("Amen."));
    let mut titles: Vec<&str> = named.collect();
    let write = |name: &str| {
        let song = format!(
            "<song><title>{name}</title><lyrics>[V1]\n The words of {name} go on</lyrics></song>"
        );
        std::fs::write(dir.join(name), song).unwrap();
    };
    titles.iter().for_each(|t| write(t));
    // Without a space what follows the dot is an ending, as `.jpg` is.
    write("St.Patrick");
    std::fs::write(dir.join("1. Cover.jpg"), "a picture").unwrap();
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let found = list(&mut app, &[&dir]);
    let mut names: Vec<&str> = rows(&found, "new")
        .iter()
        .map(|r| r["title"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    titles.sort_unstable();
    assert_eq!(names, titles, "{found}");
    assert_eq!(found["passed"], 2, "{found}");
    // Chosen by itself it is read whatever its name.
    let found = list(&mut app, &[&dir.join("St.Patrick")]);
    assert_eq!(rows(&found, "new").len(), 1, "{found}");
}

/// FIX-145: two files without a title, called alike but for the number after the dot, are two songs by name.
#[test]
fn sng_18_a_title_from_a_name_keeps_the_number_after_its_dot() {
    let dir = folder();
    for name in ["Psalm 119.1", "Psalm 119.2"] {
        let song = format!("<song><lyrics>[V1]\n The words of {name} go on</lyrics></song>");
        std::fs::write(dir.join(name), song).unwrap();
    }
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let found = list(&mut app, &[&dir]);
    let mut names: Vec<&str> = rows(&found, "new")
        .iter()
        .map(|r| r["title"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["Psalm 119.1", "Psalm 119.2"], "{found}");
}

/// A thousand files against ten thousand songs: listed and saved within 10 s each, and Go as fast as ever meanwhile.
/// The seconds are judged on the Mac that runs the gates before a PR, not on GitHub's machines: there the disk alone may
/// take longer, and stalls (FIX-141). Everywhere every song comes in and Go is answered while they are being saved.
#[test]
fn sng_18_go_is_never_held_up_by_a_thousand_songs() {
    let dir = folder();
    let text = |i: usize| {
        let line = |l: usize| {
            format!(
                "line {l} of song {i} runs by the w{} and the w{}",
                (i * 7 + l) % 997,
                (i + l * 13) % 991
            )
        };
        format!(
            "Made {i}\n\n[Verse 1]\n{}\n\n[Chorus]\n{}\n",
            (0..8).map(line).collect::<Vec<_>>().join("\n"),
            line(9)
        )
    };
    for i in 0..1000 {
        std::fs::write(dir.join(format!("{i}.txt")), text(i)).unwrap();
    }
    let file = common::changed("many.json", |file| {
        for i in 1000..11_000 {
            file["library"]["songs"][format!("s{i}")] = json!({"id": format!("s{i}"), "title": format!("Made {i}"),
                "parts": [{"label": "V1", "text": text(i)}]});
        }
    });
    // Ten thousand edits at a first start take their time (FIX-67): only the import is measured.
    let daemon = Daemon::start(&file);
    let mut desk = daemon.app();
    desk.state();
    // Past the first slide, so that Back has where to go.
    for _ in 0..2 {
        desk.after(json!({"cmd": "go"}));
        std::thread::sleep(Duration::from_millis(160));
    }
    let (mut idle, mut slowest) = (Duration::ZERO, Duration::ZERO);
    let go = |desk: &mut App, slowest: &mut Duration| {
        for cmd in ["go", "back"] {
            let began = Instant::now();
            let was = desk_live(desk);
            desk.send(json!({"cmd": cmd}));
            desk.until(Duration::from_secs(5), |s| s["live"] != was);
            *slowest = began.elapsed().max(*slowest);
            std::thread::sleep(Duration::from_millis(160));
        }
    };
    // What Go takes here with nothing beside it: a shared machine is slower than a desk, and the import is what is measured.
    for _ in 0..3 {
        go(&mut desk, &mut idle);
    }
    let mut app = daemon.app();
    app.state();
    let began = Instant::now();
    app.send(json!({"cmd": "import", "import": "i1", "paths": [dir]}));
    // Both apps read all the time, as the real one does: the engine lets one go that does not keep up.
    let found = std::thread::scope(|s| {
        let list = s.spawn(|| wait(&mut app, "import_list"));
        go(&mut desk, &mut slowest);
        list.join().unwrap()
    });
    let listed = began.elapsed();
    assert_eq!(rows(&found, "new").len(), 1000);
    let was = desk_live(&mut desk);
    let began = Instant::now();
    app.send(json!({"cmd": "import_save", "import": "i1", "leave": [], "both": []}));
    let (done, saved, gone) = std::thread::scope(|s| {
        // No limit of a criterion: a disk of GitHub's took 43 s once.
        let done = s.spawn(|| {
            let done = wait_for(&mut app, "imported", Duration::from_secs(300));
            (done, began.elapsed())
        });
        desk.send(json!({"cmd": "go"}));
        desk.until(Duration::from_secs(5), |s| s["live"] != was);
        let gone = began.elapsed();
        slowest = slowest.max(gone);
        std::thread::sleep(Duration::from_millis(160));
        desk.send(json!({"cmd": "back"}));
        desk.until(Duration::from_secs(5), |s| s["live"] == was);
        std::thread::sleep(Duration::from_millis(160));
        go(&mut desk, &mut slowest);
        let (done, saved) = done.join().unwrap();
        (done, saved, gone)
    });
    // In CI's log also when the test passes: nobody judges these times there.
    let _ = writeln!(
        std::io::stderr(),
        "SNG-18: listed in {listed:?}, saved in {saved:?}, the first Go meanwhile {gone:?}, the slowest {slowest:?}, without an import {idle:?}"
    );
    assert_eq!(
        (&done["added"], &done["saved"]),
        (&json!(1000), &json!(true))
    );
    // A Go that waits for the saving comes just before *imported*, as it was asked first. A quick disk (GitHub's Linux takes
    // 0.2 s) leaves nothing to tell them apart by.
    assert!(
        saved < Duration::from_secs(1) || gone * 2 < saved,
        "Go waited for the saving: {gone:?}, saved in {saved:?}"
    );
    if std::env::var_os("GITHUB_ACTIONS").is_some() {
        return;
    }
    assert!(listed < Duration::from_secs(10), "listed in {listed:?}");
    assert!(saved < Duration::from_secs(10), "saved in {saved:?}");
    assert!(
        slowest < Duration::from_millis(250).max(idle * 3),
        "the slowest Go took {slowest:?}, without an import {idle:?}"
    );
}

/// What is live now, asked by a search that changes nothing else.
fn desk_live(desk: &mut App) -> Value {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let text = format!("zz{}", N.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    desk.send(json!({"cmd": "search", "text": text}));
    desk.until(Duration::from_secs(5), |s| s["search"] == text.as_str())["live"].clone()
}

/// The disk does not take the songs: the sheet hears it, and hears it again when they are there after all.
#[cfg(unix)]
#[test]
fn sng_18_imported_is_only_said_of_what_is_on_the_disk() {
    use std::os::unix::fs::PermissionsExt;
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    let found = list(&mut app, &[&songs()]);
    assert_eq!(rows(&found, "new").len(), 5);
    let outbox = data.join("Outbox");
    std::fs::create_dir_all(&outbox).unwrap();
    let may = |mode| std::fs::set_permissions(&outbox, std::fs::Permissions::from_mode(mode));
    may(0o555).unwrap();
    app.send(json!({"cmd": "import_save", "import": "i1", "leave": [], "both": []}));
    let failed = wait(&mut app, "imported");
    may(0o755).unwrap();
    assert_eq!(failed["saved"], false, "{failed}");
    assert!(
        failed["why"].as_str().unwrap().contains("cannot be saved"),
        "{failed}"
    );
    let done = wait(&mut app, "imported");
    assert_eq!(
        (&done["added"], &done["saved"]),
        (&json!(5), &json!(true)),
        "{done}"
    );
}

/// The app goes right after *Import*: the songs are saved all the same. *Lock screens* does not refuse them.
#[test]
fn sng_18_the_engine_finishes_what_was_asked() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut other) = (daemon.app(), daemon.app());
    let before = titles(&app.state()).len();
    other.state();
    app.after(json!({"cmd": "lock", "on": true}));
    list(&mut app, &[&songs()]);
    app.send(json!({"cmd": "import_save", "import": "i1", "leave": [], "both": []}));
    drop(app);
    other.until(Duration::from_secs(5), |s| titles(s).len() == before + 5);
}

/// A folder that cannot be looked into, a file that is too large, and one chosen itself whatever its name.
#[cfg(unix)]
#[test]
fn sng_18_what_cannot_be_read_has_a_row_with_the_reason() {
    use std::os::unix::fs::PermissionsExt;
    let dir = folder();
    let shut = dir.join("shut");
    std::fs::create_dir(&shut).unwrap();
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000)).unwrap();
    std::fs::write(dir.join("large.txt"), vec![b'a'; 5 * 1024 * 1024 + 1]).unwrap();
    let odd = dir.join("Song.words");
    std::fs::write(&odd, "Odd Name\n\n[Verse 1]\nThe words are here\n").unwrap();
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let found = list(&mut app, &[&shut, &dir.join("large.txt"), &odd]);
    let again = list(&mut app, &[&dir]);
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o755)).unwrap();
    let unread: Vec<&str> = rows(&found, "unread")
        .iter()
        .map(|r| r["title"].as_str().unwrap())
        .collect();
    assert_eq!(unread, ["large.txt", "shut"], "{found}");
    assert_eq!(rows(&found, "new")[0]["title"], "Odd Name");
    assert_eq!(
        (rows(&again, "unread").len(), &again["passed"]),
        (2, &json!(1)),
        "{again}"
    );
}
