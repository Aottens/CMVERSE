//! Each failure is one line for the operator, once, until it is solved (ENG-12), on the real program.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::process::Command;

use common::{changed, fixture, on, written, Daemon};
use serde_json::{json, Value};

fn lines(state: &Value) -> Vec<&str> {
    let messages = state["messages"].as_array().expect("a list of messages");
    messages
        .iter()
        .map(|m| m["text"].as_str().unwrap())
        .collect()
}

#[test]
fn eng_12_a_refused_command_is_one_line_until_a_command_works() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut other) = (daemon.app(), daemon.app());
    assert!(lines(&app.state()).is_empty());
    other.state();

    let state = app.after(json!({"cmd": "back"}));
    assert_eq!(lines(&state), ["There is no slide before this one."]);
    assert_eq!(other.state(), state, "every app shows the same messages");
    // Once: the same again says nothing new, and an app that comes back still finds the one line.
    app.send(json!({"cmd": "back"}));
    app.nothing_said();
    assert_eq!(daemon.app().state(), state);

    // Another failure takes its place: it is about what was pressed last.
    let state = app.after(json!({"cmd": "part", "part": "C"}));
    assert_eq!(lines(&state), ["No song is live."]);

    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(on(&state, "room"), "Good morning");
    assert!(lines(&state).is_empty());
}

#[test]
fn eng_12_a_refused_command_changes_no_screen() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let before = app.after(json!({"cmd": "slide", "item": "song1", "index": 3}));
    for (command, line) in [
        (
            json!({"cmd": "go"}),
            "This is the last slide of the service.",
        ),
        (json!({"cmd": "part", "part": "B3"}), "This song has no B3."),
        (
            json!({"cmd": "slide", "item": "gone", "index": 0}),
            "That item is not in the service.",
        ),
    ] {
        let mut state = app.after(command);
        assert_eq!(lines(&state), [line]);
        state["messages"] = json!([]);
        assert_eq!(state, before);
    }
}

#[test]
fn eng_12_a_screen_that_cannot_be_drawn_is_named_once_and_the_others_go_on() {
    let file = changed("no-layout.json", |f| {
        f["library"]["looks"]["service"]["screens"]["stage"] = json!("notes");
    });
    let daemon = Daemon::start(&file);
    let mut app = daemon.app();
    app.state();
    let line = "The screen stage has no layout: “notes” does not exist any more.";
    for text in ["Good morning", "Coffee after the service"] {
        let state = app.after(json!({"cmd": "slide", "item": "welcome",
            "index": i32::from(text != "Good morning")}));
        assert_eq!(lines(&state), [line]);
        assert_eq!(on(&state, "room"), text);
        assert_eq!(state["screens"]["stage"], Value::Null);
    }
    // Beside a refused command both are there; the command's goes, the screen's stays.
    let state = app.after(json!({"cmd": "part", "part": "C"}));
    assert_eq!(lines(&state), [line, "No song is live."]);
    let state = app.after(json!({"cmd": "back"}));
    assert_eq!(lines(&state), [line]);
}

#[test]
fn eng_12_a_file_that_cannot_be_used_is_named_and_the_daemon_runs() {
    let twice = changed("twice.json", |f| {
        f["service"]["items"][2]["id"] = json!("welcome");
    });
    for (file, why) in [
        (fixture().with_file_name("gone.json"), "does not exist"),
        (written("damaged.json", "{\"library\": "), "is damaged"),
        (twice, "Two items in the service have the same id: welcome."),
    ] {
        let daemon = Daemon::start(&file);
        let mut app = daemon.app();
        let state = app.state();
        let [line] = lines(&state)[..] else {
            panic!("one line: {state}")
        };
        assert!(line.contains(file.file_name().unwrap().to_str().unwrap()));
        assert!(line.contains(why), "{line}");
        assert!(
            !line.contains("column"),
            "plain words, not a parser's: {line}"
        );
        assert_eq!(state["service"]["items"], json!([]));
        // Nothing solves it: it stays beside what comes after it.
        let state = app.after(json!({"cmd": "go"}));
        assert_eq!(lines(&state), [line, "The service has no slides."]);
    }
}

#[test]
fn eng_12_a_port_in_use_is_one_line_and_the_first_daemon_goes_on() {
    let daemon = Daemon::start(&fixture());
    let port = daemon.addr.port().to_string();
    let second = Command::new(env!("CARGO_BIN_EXE_cmverse-daemon"))
        .args(["--port", &port])
        .output()
        .unwrap();
    assert!(!second.status.success());
    let said = String::from_utf8(second.stderr).unwrap();
    assert_eq!(said.trim().lines().count(), 1, "{said}");
    assert!(said.contains(&port), "{said}");
    assert!(!said.contains("os error"), "plain words: {said}");
    daemon.app().state();
}
