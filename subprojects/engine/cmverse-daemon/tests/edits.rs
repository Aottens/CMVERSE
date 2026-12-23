//! Edits as files (LIB-03, LIB-04): each saved edit of a song, service, layout or look is a new file that never changes,
//! with the whole thing, the edit it builds on, the time, who and which computer; an edit the own copy lacks is taken in
//! at the start; the folder is read and written on a thread of its own, and nothing waits for it. On the real program.
//! Until a folder is chosen (LIB-01) the folder is `<data>/Library`, its edits in `Edits`; an edit not yet in the folder
//! waits in `<data>/Outbox`.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{fixture, folder, library, lines, on_disk, Daemon};
use serde_json::{json, Value};

fn shared(data: &Path) -> PathBuf {
    data.join("Library").join("Edits")
}

fn outbox(data: &Path) -> PathBuf {
    data.join("Outbox")
}

/// The edits in `dir` that can be read, by file name; a missing folder has none.
fn edits_in(dir: &Path) -> BTreeMap<String, Value> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return BTreeMap::new();
    };
    entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let text = std::fs::read_to_string(e.path()).ok()?;
            Some((
                name.strip_suffix(".json")?.to_string(),
                serde_json::from_str(&text).ok()?,
            ))
        })
        .collect()
}

/// The edits in the folder and those still waiting to go there.
fn all_edits(data: &Path) -> BTreeMap<String, Value> {
    let mut all = edits_in(&shared(data));
    all.extend(edits_in(&outbox(data)));
    all
}

/// The edits of one thing, by name.
fn of<'a>(
    edits: &'a BTreeMap<String, Value>,
    kind: &str,
    id: &str,
) -> Vec<(&'a String, &'a Value)> {
    edits
        .iter()
        .filter(|(_, e)| e["kind"] == kind && e["id"] == id)
        .collect()
}

/// `found()` once it is true of something, within `time`.
fn within<T>(time: Duration, what: &str, found: impl Fn() -> Option<T>) -> T {
    let end = Instant::now() + time;
    loop {
        if let Some(it) = found() {
            return it;
        }
        assert!(Instant::now() < end, "not within {time:?}: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The folder's edits once it holds one of `kind` `id` that `wanted` is true of.
fn in_folder(
    data: &Path,
    kind: &str,
    id: &str,
    wanted: impl Fn(&Value) -> bool,
) -> BTreeMap<String, Value> {
    within(common::DISK, &format!("{kind} {id} in the folder"), || {
        let edits = edits_in(&shared(data));
        of(&edits, kind, id)
            .iter()
            .any(|(_, e)| wanted(e))
            .then_some(edits.clone())
    })
}

fn full(x: f64) -> Value {
    json!({"id": "full", "name": "Full text", "width": 1920, "height": 1080,
        "boxes": [{"x": x, "y": 140, "w": 1600, "h": 800, "content": "slide"}]})
}

fn titles(state: &Value) -> Vec<&str> {
    state["songs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["title"].as_str().unwrap())
        .collect()
}

/// The library at its first start, its edits all in the folder: the daemon has nothing left to bring there.
fn started(data: &Path) -> (Daemon, BTreeMap<String, Value>) {
    let daemon = Daemon::start_in(data, Some(&fixture()));
    daemon.app().state();
    in_folder(data, "look", "service", |_| true);
    // They are all in the outbox before the first of them goes to the folder.
    let edits = within(common::DISK, "every edit in the folder", || {
        let waiting = edits_in(&outbox(data));
        let there = edits_in(&shared(data));
        waiting
            .keys()
            .all(|n| there.contains_key(n))
            .then_some(there)
    });
    (daemon, edits)
}

#[test]
fn lib_03_every_thing_of_the_library_is_an_edit_in_the_folder_after_the_first_start() {
    let data = folder();
    let (_daemon, _) = started(&data);
    let edits = in_folder(&data, "service", "sunday", |_| true);
    for (kind, id) in [
        ("song", "morning"),
        ("service", "sunday"),
        ("layout", "full"),
        ("layout", "lower"),
        ("layout", "full-text"),
        ("look", "service"),
    ] {
        let [(_, edit)] = of(&edits, kind, id)[..] else {
            panic!("one edit of {kind} {id}: {edits:?}")
        };
        assert_eq!(edit["after"], Value::Null, "the first edit builds on none");
        assert_eq!(edit["body"]["id"], id, "the whole thing: {edit}");
        assert!(edit["time"].as_u64().is_some_and(|t| t > 0), "{edit}");
        assert!(
            edit["by"].as_str().is_some_and(|s| !s.is_empty()),
            "who: {edit}"
        );
        assert!(
            edit["computer"].as_str().is_some_and(|s| !s.is_empty()),
            "which computer: {edit}"
        );
    }
    let song = &of(&edits, "song", "morning")[0].1["body"];
    assert_eq!(song["title"], "Morning Over Water");
    assert!(
        song["parts"].is_array() || song["parts"].is_object(),
        "{song}"
    );
}

#[test]
fn lib_03_a_saved_edit_is_a_new_file_and_no_file_is_written_twice() {
    let data = folder();
    let (daemon, before) = started(&data);
    let bytes = |name: &str| std::fs::read(shared(&data).join(format!("{name}.json"))).unwrap();
    let kept: BTreeMap<String, Vec<u8>> = before.keys().map(|n| (n.clone(), bytes(n))).collect();
    let first = of(&before, "layout", "full")[0].0.clone();
    let mut app = daemon.app();
    app.state();

    app.after(json!({"cmd": "layout", "layout": full(100.0)}));
    let edits = in_folder(&data, "layout", "full", |e| {
        e["body"]["boxes"][0]["x"] == 100.0
    });
    let (second, edit) = of(&edits, "layout", "full")
        .into_iter()
        .find(|(_, e)| e["body"]["boxes"][0]["x"] == 100.0)
        .unwrap();
    assert_eq!(edit["after"], json!(first), "it builds on the edit before");
    assert_eq!(edit["body"]["name"], "Full text", "the whole layout");
    let second = second.clone();

    app.after(json!({"cmd": "layout", "layout": full(200.0)}));
    let edits = in_folder(&data, "layout", "full", |e| {
        e["body"]["boxes"][0]["x"] == 200.0
    });
    let (_, third) = of(&edits, "layout", "full")
        .into_iter()
        .find(|(_, e)| e["body"]["boxes"][0]["x"] == 200.0)
        .unwrap();
    assert_eq!(third["after"], json!(second));

    let blank = json!({"id": "pause", "kind": "blank", "title": "Pause"});
    app.after(json!({"cmd": "add", "item": blank, "after": "song1"}));
    let edits = in_folder(&data, "service", "sunday", |e| {
        e["body"]["items"]
            .as_array()
            .is_some_and(|i| i.iter().any(|i| i["id"] == "pause"))
    });
    assert_eq!(of(&edits, "service", "sunday").len(), 2, "{edits:?}");
    assert_eq!(of(&edits, "layout", "full").len(), 3, "{edits:?}");
    for (name, was) in &kept {
        assert_eq!(&bytes(name), was, "{name} was changed");
    }
}

#[test]
fn lib_03_a_removed_layout_is_an_edit_too() {
    let data = folder();
    let (daemon, _) = started(&data);
    let mut app = daemon.app();
    app.state();
    let extra = json!({"id": "extra", "name": "Extra", "width": 1920, "height": 1080, "boxes": []});
    app.after(json!({"cmd": "layout", "layout": extra}));
    let edits = in_folder(&data, "layout", "extra", |_| true);
    let made = of(&edits, "layout", "extra")[0].0.clone();
    app.after(json!({"cmd": "remove_layout", "layout": "extra"}));
    let edits = in_folder(&data, "layout", "extra", |e| e["gone"] == true);
    let (_, gone) = of(&edits, "layout", "extra")
        .into_iter()
        .find(|(_, e)| e["gone"] == true)
        .unwrap();
    assert_eq!(gone["after"], json!(made));
    assert!(gone.get("body").is_none_or(Value::is_null), "{gone}");
}

#[test]
fn lib_03_an_edit_the_own_copy_lacks_is_taken_in_at_the_start() {
    let data = folder();
    let head = {
        let (_daemon, edits) = started(&data);
        of(&edits, "song", "morning")[0].0.clone()
    };
    // Made on another computer and brought by the sync program; and what is no edit at all.
    let mut song = library(&data).unwrap()["songs"]["morning"].clone();
    song["title"] = json!("Morning Over Water, by hand");
    let edit = json!({"v": 1, "kind": "song", "id": "morning", "after": head, "time": 4_102_444_800_000u64,
        "by": "someone", "computer": "another computer", "body": song});
    let name = "4102444800000-elsewhere";
    std::fs::write(shared(&data).join(format!("{name}.json")), edit.to_string()).unwrap();
    std::fs::write(shared(&data).join("notes.txt"), "mine").unwrap();
    std::fs::write(shared(&data).join("half.json"), "{\"v\": 1, \"kind\"").unwrap();

    for _ in 0..2 {
        let daemon = Daemon::start_in(&data, None);
        let state = daemon.app().state();
        assert_eq!(titles(&state), ["Morning Over Water, by hand"], "{state}");
        let found = within(Duration::from_secs(2), "taken into the own copy", || {
            library(&data)
                .filter(|l| l["songs"]["morning"]["title"] == "Morning Over Water, by hand")
        });
        assert_eq!(
            found["songs"]["morning"]["title"],
            "Morning Over Water, by hand"
        );
        std::thread::sleep(Duration::from_millis(300));
        let edits = all_edits(&data);
        assert_eq!(
            of(&edits, "song", "morning").len(),
            2,
            "taking an edit in makes no new one: {edits:?}"
        );
    }
    assert_eq!(
        std::fs::read_to_string(shared(&data).join(format!("{name}.json"))).unwrap(),
        edit.to_string(),
        "an edit is never written again"
    );
}

#[test]
fn lib_03_an_edit_is_written_before_its_transaction_and_survives_a_power_cut() {
    let data = folder();
    {
        let (daemon, _) = started(&data);
        let mut app = daemon.app();
        app.state();
        // Another program holds the library: the transaction cannot be made.
        let other = rusqlite::Connection::open(data.join("library.sqlite")).unwrap();
        other.execute_batch("BEGIN EXCLUSIVE").unwrap();
        app.after(json!({"cmd": "layout", "layout": full(100.0)}));
        within(common::DISK, "the edit's file", || {
            let edits = all_edits(&data);
            of(&edits, "layout", "full")
                .iter()
                .any(|(_, e)| e["body"]["boxes"][0]["x"] == 100.0)
                .then_some(())
        });
        // Tried again for a while: still one file for the one edit.
        std::thread::sleep(Duration::from_millis(1500));
        let edits = all_edits(&data);
        let made = of(&edits, "layout", "full")
            .iter()
            .filter(|(_, e)| e["body"]["boxes"][0]["x"] == 100.0)
            .count();
        assert_eq!(made, 1, "{edits:?}");
        drop(daemon); // the power cut, while the library is held
        other.execute_batch("ROLLBACK").unwrap();
    }
    assert_ne!(
        library(&data).unwrap()["layouts"]["full"]["boxes"][0]["x"],
        100.0,
        "the transaction was never made"
    );
    let daemon = Daemon::start_in(&data, None);
    let state = daemon.app().state();
    let layouts = state["layouts"].as_array().unwrap();
    let room = layouts.iter().find(|l| l["id"] == "full").unwrap();
    assert_eq!(
        room["boxes"][0]["x"], 100.0,
        "taken in at the start: {state}"
    );
    let edits = in_folder(&data, "layout", "full", |e| {
        e["body"]["boxes"][0]["x"] == 100.0
    });
    let made = of(&edits, "layout", "full")
        .iter()
        .filter(|(_, e)| e["body"]["boxes"][0]["x"] == 100.0)
        .count();
    assert_eq!(made, 1, "{edits:?}");
}

#[test]
fn lib_04_editing_and_a_service_work_with_the_folder_gone() {
    let data = folder();
    let (daemon, _) = started(&data);
    let mut app = daemon.app();
    app.state();
    let away = data.join("Library away");
    on_disk("take the folder away", || {
        std::fs::rename(data.join("Library"), &away)
    });

    // The line may come between two answers: each is waited for by what it shows, not counted.
    let start = Instant::now();
    app.send(json!({"cmd": "layout", "layout": full(100.0)}));
    let blank = json!({"id": "pause", "kind": "blank", "title": "Pause"});
    app.send(json!({"cmd": "add", "item": blank, "after": "song1"}));
    app.send(json!({"cmd": "go"}));
    let state = app.until(Duration::from_secs(1), |s| {
        s["live"]["item"].is_string()
            && s["service"]["items"]
                .as_array()
                .is_some_and(|i| i.iter().any(|i| i["id"] == "pause"))
    });
    assert!(
        start.elapsed() < Duration::from_millis(500),
        "a command waited"
    );
    assert!(state["live"]["item"].is_string(), "{state}");
    // The own copy has the edits; the operator hears once that the folder is gone.
    within(common::DISK, "the edits in the own copy", || {
        library(&data).filter(|l| {
            l["layouts"]["full"]["boxes"][0]["x"] == 100.0
                && l["services"]["sunday"]["items"]
                    .as_array()
                    .is_some_and(|i| i.iter().any(|i| i["id"] == "pause"))
        })
    });
    let said = app.until(common::DISK, |s| !lines(s).is_empty());
    let [line] = lines(&said)[..] else {
        panic!("one line: {said}")
    };
    assert!(line.contains("folder"), "{line}");
    assert!(
        !data.join("Library").exists(),
        "the folder is not made again"
    );

    // The folder is back: the edits go there and the line goes.
    on_disk("bring the folder back", || {
        std::fs::rename(&away, data.join("Library"))
    });
    in_folder(&data, "layout", "full", |e| {
        e["body"]["boxes"][0]["x"] == 100.0
    });
    in_folder(&data, "service", "sunday", |e| {
        e["body"]["items"]
            .as_array()
            .is_some_and(|i| i.iter().any(|i| i["id"] == "pause"))
    });
    app.until(common::DISK, |s| lines(s).is_empty());
}

#[test]
fn lib_04_a_start_without_the_folder_works_from_the_own_copy() {
    let data = folder();
    drop(started(&data));
    on_disk("take the folder away", || {
        std::fs::rename(data.join("Library"), data.join("Library away"))
    });
    let start = Instant::now();
    let daemon = Daemon::start_in(&data, None);
    let mut app = daemon.app();
    let state = app.state();
    assert!(start.elapsed() < Duration::from_secs(2), "the start waited");
    assert_eq!(titles(&state), ["Morning Over Water"]);
    assert_eq!(state["service"]["id"], "sunday");
    let state = app.after(json!({"cmd": "go"}));
    assert!(state["live"]["item"].is_string(), "{state}");
}
