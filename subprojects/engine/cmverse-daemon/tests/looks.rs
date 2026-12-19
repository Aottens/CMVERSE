//! Looks (LAY-05): the command `look` chooses one, live, and the state says which is live and which there are.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::path::PathBuf;

use common::{changed, lines, on, Daemon};
use serde_json::json;

/// The fixture with a second look that has only the stream.
fn with_sermon() -> PathBuf {
    changed("sermon.json", |file| {
        file["library"]["looks"]["sermon"] =
            json!({"id": "sermon", "name": "Sermon", "screens": {"stream": "lower"}});
    })
}

#[test]
fn lay_05_the_state_names_the_live_look_and_every_look() {
    let daemon = Daemon::start(&with_sermon());
    let mut app = daemon.app();
    let state = app.state();
    assert_eq!(state["look"], "service");
    assert_eq!(
        state["looks"],
        json!([{"id": "sermon", "name": "Sermon"}, {"id": "service", "name": "Service"}])
    );
}

#[test]
fn lay_05_the_command_look_changes_every_screen_and_keeps_the_place() {
    let daemon = Daemon::start(&with_sermon());
    let (mut app, mut other) = (daemon.app(), daemon.app());
    app.state();
    other.state();
    let before = app.after(json!({"cmd": "go"}));
    other.state();
    let stream = on(&before, "stream");
    let state = app.after(json!({"cmd": "look", "look": "sermon"}));
    assert_eq!(state["look"], "sermon");
    assert!(state["screens"]["room"].is_null(), "{state}");
    assert_eq!(on(&state, "stream"), stream);
    assert_eq!(state["live"], before["live"]);
    assert_eq!(state["next"], before["next"]);
    assert_eq!(other.state()["look"], "sermon", "every app");
    // Go goes on in the chosen look.
    std::thread::sleep(std::time::Duration::from_millis(200));
    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(state["look"], "sermon");
    assert!(state["screens"]["room"].is_null(), "{state}");
}

#[test]
fn lay_05_a_look_that_does_not_exist_is_refused_in_words() {
    let daemon = Daemon::start(&with_sermon());
    let mut app = daemon.app();
    app.state();
    let before = app.after(json!({"cmd": "go"}));
    let state = app.after(json!({"cmd": "look", "look": "nope"}));
    assert_eq!(state["look"], "service");
    assert_eq!(state["screens"], before["screens"]);
    assert!(lines(&state).iter().any(|l| l.contains("nope")), "{state}");
}
