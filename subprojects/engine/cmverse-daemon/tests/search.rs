//! SNG-04 on the real program: the command `search`, the state's `found` as what matches while `songs` stays the whole
//! library for adding (SVC-13), and nothing on the screens that changes for it. Every song here is made up.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::time::Duration;

use common::{changed, Daemon};
use serde_json::{json, Value};

/// The fixture with two more songs: Morning Over Water, Dawn Chorus and Harbour Light.
fn three() -> std::path::PathBuf {
    changed("search.json", |file| {
        let songs = &mut file["library"]["songs"];
        let more = [
            json!({"id": "harbour", "title": "Harbour Light", "key": "D", "ccli": "7000002",
                "parts": [{"label": "V1", "text": "A light on the harbour"}]}),
            json!({"id": "dawn", "title": "Dawn Chorus",
                "parts": [{"label": "V1", "text": "Morning comes again"}]}),
        ];
        for song in more {
            match songs {
                Value::Array(list) => list.push(song),
                Value::Object(map) => {
                    map.insert(song["id"].as_str().unwrap().to_string(), song);
                }
                _ => panic!("songs: {songs}"),
            }
        }
    })
}

/// The ids of what the search found, in its order.
fn ids(state: &Value) -> Vec<&str> {
    state["found"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect()
}

/// Every song of the library, by title, whole: what the service's `+` adds from (SVC-13).
fn all() -> Value {
    json!([{"id": "dawn", "title": "Dawn Chorus", "key": null},
           {"id": "harbour", "title": "Harbour Light", "key": "D"},
           {"id": "morning", "title": "Morning Over Water", "key": "G"}])
}

#[test]
fn sng_04_the_state_found_is_what_the_search_finds() {
    let daemon = Daemon::start(&three());
    let mut app = daemon.app();
    let first = app.state();
    assert_eq!(first["search"], "", "nothing searched yet");
    assert_eq!(
        ids(&first),
        ["dawn", "harbour", "morning"],
        "every song by title"
    );

    let state = app.after(json!({"cmd": "search", "text": "harb"}));
    assert_eq!(state["search"], "harb");
    // Harbour Light's title starts with it; Morning Over Water has "The harbour is waking" in its text.
    assert_eq!(ids(&state), ["harbour", "morning"]);
    assert_eq!(first["songs"], all());
    assert_eq!(
        state["songs"],
        all(),
        "SVC-13: every song stays there for adding"
    );
    // In SNG-04's order: the title starts with it, then the first line.
    assert_eq!(
        ids(&app.after(json!({"cmd": "search", "text": "Morning"}))),
        ["morning", "dawn"]
    );
    assert_eq!(
        ids(&app.after(json!({"cmd": "search", "text": "7000002"}))),
        ["harbour"]
    );
    let none = app.after(json!({"cmd": "search", "text": "zzz"}));
    assert_eq!((&none["search"], ids(&none).len()), (&json!("zzz"), 0));
    assert_eq!(none["songs"], all(), "SVC-13: also when nothing is found");
    assert_eq!(
        ids(&app.after(json!({"cmd": "search", "text": ""}))),
        ["dawn", "harbour", "morning"]
    );
    // The same search again changes nothing, so it is not answered.
    app.send(json!({"cmd": "search", "text": ""}));
    app.nothing_said();
}

#[test]
fn sng_04_an_app_that_comes_later_finds_the_search() {
    let daemon = Daemon::start(&three());
    let mut app = daemon.app();
    app.state();
    app.after(json!({"cmd": "search", "text": "dawn"}));
    let later = daemon.app().state();
    assert_eq!(
        (&later["search"], ids(&later)),
        (&json!("dawn"), vec!["dawn"])
    );
}

#[test]
fn sng_04_searching_changes_nothing_on_the_screens() {
    let daemon = Daemon::start(&three());
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    app.until(Duration::from_secs(1), |s| s["output"]["on"] == true);
    let live = app.after(json!({"cmd": "go"}));
    output.follow();
    let state = app.until(Duration::from_secs(1), |s| {
        s["output"] == json!({"on": true, "ready": true})
    });
    for text in ["harb", "morning", "zzz", ""] {
        let searched = app.after(json!({"cmd": "search", "text": text}));
        for key in [
            "service", "live", "next", "screens", "look", "black", "locked",
        ] {
            assert_eq!(searched[key], state[key], "{key} after {text:?}");
        }
    }
    assert_eq!(state["live"], live["live"]);
    // The output is told nothing new.
    output.silent(Duration::from_millis(300));
}

#[test]
fn sng_04_searching_leaves_the_line_of_a_refused_command() {
    let daemon = Daemon::start(&three());
    let mut app = daemon.app();
    app.state();
    let refused = app.after(json!({"cmd": "look", "look": "nowhere"}));
    let line = refused["messages"].clone();
    assert_eq!(line.as_array().map(Vec::len), Some(1), "{refused}");
    let searched = app.after(json!({"cmd": "search", "text": "harb"}));
    assert_eq!(searched["messages"], line);
}

#[test]
fn sng_04_a_search_without_text_is_a_fault_of_the_app() {
    let daemon = Daemon::start(&three());
    let mut app = daemon.app();
    app.state();
    app.send(json!({"cmd": "search"}));
    assert!(!app.error().is_empty());
}
