//! *Update live* over the contract (LIV-09), with the lock (OUT-09).

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use common::{fixture, lines, on, App, Daemon};
use serde_json::{json, Value};

/// Saves the live song with this text, as the song editor does.
fn save(app: &mut App, text: &str) -> Value {
    app.send(json!({"cmd": "open_song", "song": "morning"}));
    let mut song = app.next()["song"].clone();
    song["text"] = json!(text);
    app.send(json!({"cmd": "song", "song": song}));
    app.next();
    app.state()
}

#[test]
fn liv_09_update_live_over_the_contract() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    assert_eq!(app.state()["changed"], false);
    app.after(json!({"cmd": "slide", "item": "song1", "index": 0}));
    let locked = app.after(json!({"cmd": "lock", "on": false}));
    assert_eq!(locked["changed"], false);
    let state = save(&mut app, "[Verse 1]\nThe morning comes over the hills");
    assert_eq!(state["changed"], true);
    assert!(on(&state, "room").contains("water"));
    // UI-10: the words that are on, not those that wait.
    let words = |state: &Value| state["words"]["text"].as_str().unwrap().to_string();
    assert!(words(&state).contains("water"), "{}", state["words"]);
    assert_eq!(state["words"]["label"], "V1");
    let state = app.after(json!({"cmd": "update_live"}));
    assert_eq!(state["changed"], false);
    assert_eq!(
        state["next"],
        Value::Null,
        "the song has one slide now, and nothing after it"
    );
    assert_eq!(on(&state, "room"), "The morning comes over the hills");
    assert_eq!(words(&state), "The morning comes over the hills");
    assert_eq!(
        state["live"],
        json!({"item": "song1", "index": 0, "aside": null})
    );
    assert_eq!(state["locked"], false, "no service goes live by it");
    // The words that are on taken out: it is refused with a line, and the screens stay.
    let state = save(&mut app, "[Verse 2]\nSomething else altogether");
    assert_eq!(state["live"]["gone"], true);
    assert_eq!(words(&state), "The morning comes over the hills");
    let before = state["screens"].clone();
    let state = app.after(json!({"cmd": "update_live"}));
    assert_eq!(state["screens"], before);
    assert_eq!(lines(&state).len(), 2, "{state}");
}
