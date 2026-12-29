//! The own copy (ENG-09): SQLite in the data folder holds songs, services, layouts and looks, every edit one
//! transaction, and the daemon works from it; `--file` only fills an empty library and `layouts.json` is taken in
//! once. On the real program.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{changed, fixture, folder, library, lines, on_disk, Daemon};
use serde_json::{json, Value};

/// The library in `data` once `wanted` is true of it.
fn kept(data: &Path, wanted: impl Fn(&Value) -> bool) -> Value {
    let end = Instant::now() + common::DISK;
    loop {
        if let Some(found) = library(data).filter(|l| wanted(l)) {
            return found;
        }
        assert!(
            Instant::now() < end,
            "the library is not as wanted: {:?}",
            library(data)
        );
        std::thread::sleep(Duration::from_millis(20));
    }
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

#[test]
fn eng_09_the_file_fills_the_library_in_the_data_folder() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    daemon.app().state();
    assert!(data.join("library.sqlite").exists());
    let found = kept(&data, |l| !l["songs"].as_object().unwrap().is_empty());
    assert_eq!(found["songs"]["morning"]["title"], "Morning Over Water");
    assert_eq!(found["services"]["sunday"]["name"], "Sunday");
    assert_eq!(found["looks"]["service"]["name"], "Service");
    // The file's layouts, and those CMVERSE begins with (LAY-09).
    for id in ["full", "lower", "full-text", "stage"] {
        assert!(found["layouts"][id].is_object(), "{id}: {found}");
    }
}

#[test]
fn eng_09_songs_the_service_and_layouts_are_there_after_a_restart_without_the_file() {
    let data = folder();
    {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        let mut app = daemon.app();
        app.state();
        let blank = json!({"id": "pause", "kind": "blank", "title": "Pause"});
        app.after(json!({"cmd": "add", "item": blank, "after": "song1"}));
        app.after(json!({"cmd": "layout", "layout": full(100.0)}));
        kept(&data, |l| {
            l["layouts"]["full"]["boxes"][0]["x"] == 100.0
                && l["services"]["sunday"]["items"]
                    .as_array()
                    .is_some_and(|items| items.iter().any(|i| i["id"] == "pause"))
        });
    }
    // Without the place of ENG-08 too: the service comes from the library alone.
    on_disk("remove live.json", || {
        std::fs::remove_file(data.join("live.json"))
    });
    let daemon = Daemon::start_in(&data, None);
    let state = daemon.app().state();
    assert!(lines(&state).is_empty(), "{state}");
    assert_eq!(titles(&state), ["Morning Over Water"]);
    assert_eq!(state["service"]["id"], "sunday");
    let items: Vec<&Value> = state["service"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .collect();
    assert!(items.iter().any(|i| i["id"] == "pause"), "{state}");
    let room = state["layouts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == "full")
        .unwrap();
    assert_eq!(room["boxes"][0]["x"], 100.0);
}

#[test]
fn eng_09_a_file_fills_only_an_empty_library() {
    let data = folder();
    {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        daemon.app().state();
        kept(&data, |l| l["services"]["sunday"].is_object());
    }
    let other = changed("other.json", |f| {
        f["service"]["id"] = json!("evening");
        f["library"]["songs"]["morning"]["title"] = json!("Changed in the file");
    });
    let daemon = Daemon::start_in(&data, Some(&other));
    let state = daemon.app().state();
    assert_eq!(state["service"]["id"], "sunday");
    assert_eq!(titles(&state), ["Morning Over Water"]);
    assert!(library(&data).unwrap()["services"]["evening"].is_null());
}

#[test]
fn eng_09_layouts_json_is_taken_in_once() {
    let data = folder();
    let edited = json!({"layouts": {"full": full(100.0)}, "removed": ["full-text"]});
    std::fs::write(data.join("layouts.json"), edited.to_string()).unwrap();
    for _ in 0..2 {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        let state = daemon.app().state();
        assert!(lines(&state).is_empty(), "{state}");
        let layouts = state["layouts"].as_array().unwrap();
        let x = layouts.iter().find(|l| l["id"] == "full").unwrap()["boxes"][0]["x"].clone();
        assert_eq!(x, 100.0, "the editor's, not the file's");
        assert!(layouts.iter().all(|l| l["id"] != "full-text"), "{state}");
        assert!(
            !data.join("layouts.json").exists(),
            "taken in, so never again"
        );
        kept(&data, |l| l["gone"] == json!(["full-text"]));
    }
}

#[test]
fn eng_09_a_damaged_layouts_json_is_named_and_set_aside() {
    let data = folder();
    std::fs::write(data.join("layouts.json"), "{\"layouts\": 7").unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let state = daemon.app().state();
    assert!(
        lines(&state).iter().any(|l| l.contains("layouts.json")),
        "{state}"
    );
    assert_eq!(
        std::fs::read_to_string(data.join("layouts.json.damaged")).unwrap(),
        "{\"layouts\": 7"
    );
}

#[test]
fn eng_09_a_locked_library_holds_up_no_command_and_is_saved_once_it_lets_go() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    kept(&data, |l| l["services"]["sunday"].is_object());
    // Another program holds the library for writing.
    let other = rusqlite::Connection::open(data.join("library.sqlite")).unwrap();
    other.execute_batch("BEGIN EXCLUSIVE").unwrap();
    let start = Instant::now();
    app.after(json!({"cmd": "layout", "layout": full(100.0)}));
    let state = app.after(json!({"cmd": "slide", "item": "song1", "index": 1}));
    assert!(
        start.elapsed() < Duration::from_millis(500),
        "a command waited"
    );
    assert_eq!(state["live"]["index"], 1);
    let said = app.until(common::DISK, |s| {
        lines(s).iter().any(|l| l.contains("library"))
    });
    assert_eq!(lines(&said).len(), 1, "{said}");
    other.execute_batch("ROLLBACK").unwrap();
    drop(other);
    kept(&data, |l| l["layouts"]["full"]["boxes"][0]["x"] == 100.0);
    app.until(common::DISK, |s| lines(s).is_empty());
}

/// UI-14: *Save* in the question of *Quit* is answered and then `quit` comes at once. What was answered is in the library when the
/// daemon ends, also when the file is held by another program for longer than one try waits.
#[test]
fn ui_14_what_was_saved_just_before_quit_is_in_the_library() {
    for held in [0, 600, 1300] {
        let data = folder();
        let mut daemon = Daemon::start_in(&data, Some(&fixture()));
        let mut app = daemon.app();
        app.state();
        kept(&data, |l| l["songs"]["morning"].is_object());
        let other = rusqlite::Connection::open(data.join("library.sqlite")).unwrap();
        if held > 0 {
            other.execute_batch("BEGIN IMMEDIATE").unwrap();
        }
        app.send(
            json!({"cmd": "song", "song": {"id": "new", "title": "Quiet Harbour", "text": ""}}),
        );
        assert_eq!(app.next()["type"], "song");
        app.send(json!({"cmd": "quit"}));
        std::thread::sleep(Duration::from_millis(held));
        if held > 0 {
            other.execute_batch("COMMIT").unwrap();
        }
        assert_eq!(daemon.ended(Duration::from_secs(4)), Some(0), "{held}");
        let found = library(&data).unwrap();
        assert_eq!(found["songs"]["new"]["title"], "Quiet Harbour", "{held}");
    }
}

/// A library that cannot be written keeps no Quit waiting for ever.
#[test]
fn ui_14_quit_does_not_wait_for_ever_for_the_library() {
    let data = folder();
    let mut daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    kept(&data, |l| l["songs"]["morning"].is_object());
    let other = rusqlite::Connection::open(data.join("library.sqlite")).unwrap();
    other.execute_batch("BEGIN IMMEDIATE").unwrap();
    app.send(json!({"cmd": "song", "song": {"id": "new", "title": "Quiet Harbour", "text": ""}}));
    assert_eq!(app.next()["type"], "song");
    app.send(json!({"cmd": "quit"}));
    assert_eq!(daemon.ended(Duration::from_secs(5)), Some(0));
}
