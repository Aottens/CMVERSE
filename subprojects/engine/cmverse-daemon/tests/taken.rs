//! The clears, *Restore* and *Black* over the contract (LIV-06, LIV-07, LIV-08), with the lock (OUT-09) and a daemon that
//! starts again (ENG-06, ENG-08).

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::time::Duration;

use common::{changed, folder, lines, on, App, Daemon};
use serde_json::{json, Value};

/// The fixture with a stage.
fn file() -> std::path::PathBuf {
    changed("stage.json", |f| {
        f["library"]["layouts"]["notes"] = json!({"id": "notes", "name": "Notes", "width": 1920, "height": 1080, "stage": true,
            "boxes": [{"x": 0, "y": 0, "w": 1920, "h": 400, "content": "slide"},
                      {"x": 0, "y": 500, "w": 1920, "h": 400, "content": "next_slide"}]});
        f["library"]["looks"]["service"]["screens"]["stage"] = json!("notes");
    })
}

fn empty(state: &Value, screen: &str) -> bool {
    state["screens"][screen] == json!({"slide": null})
}

fn live(app: &mut App) -> Value {
    app.state();
    app.after(json!({"cmd": "slide", "item": "song1", "index": 0}))
}

/// Past LIV-07's time, so that a press is no second one.
fn pause() {
    std::thread::sleep(Duration::from_millis(600));
}

#[test]
fn liv_06_clear_and_restore_over_the_contract() {
    let daemon = Daemon::start(&file());
    let mut app = daemon.app();
    let before = live(&mut app);
    assert_eq!(before["cleared"], false);
    assert_eq!(before["restore"], false);
    let state = app.after(json!({"cmd": "clear", "layer": "slide"}));
    assert!(empty(&state, "room") && empty(&state, "stream"));
    assert_eq!(on(&state, "stage"), "");
    assert_eq!(state["cleared"], true);
    assert_eq!(state["restore"], true);
    for same in ["live", "next", "black", "locked"] {
        assert_eq!(state[same], before[same], "{same}");
    }
    let state = app.after(json!({"cmd": "restore"}));
    assert_eq!(state["screens"], before["screens"]);
    // F1, and F1 again.
    let state = app.after(json!({"cmd": "clear"}));
    assert!(empty(&state, "room"));
    pause();
    assert_eq!(
        app.after(json!({"cmd": "clear"}))["screens"],
        before["screens"]
    );
    // A layer that is not there yet is a fault of the app.
    app.send(json!({"cmd": "clear", "layer": "background"}));
    app.error();
}

#[test]
fn liv_08_black_over_the_contract_names_the_screens_it_covers() {
    let daemon = Daemon::start(&file());
    let mut app = daemon.app();
    // Before the first Go too.
    let state = app.state();
    assert_eq!(
        (&state["black_on"], &state["covered"]),
        (&json!(false), &json!([]))
    );
    let state = app.after(json!({"cmd": "black", "on": true}));
    assert_eq!(state["black_on"], true);
    assert_eq!(state["covered"], json!(["room", "stream"]));
    assert_eq!(state["black"], false, "that is the start's");
    let state = app.after(json!({"cmd": "go"}));
    pause();
    assert!(empty(&state, "room") && empty(&state, "stream"));
    assert_eq!(on(&state, "stage"), "Good morning");
    assert_eq!(state["live"]["index"], 0);
    let state = app.after(json!({"cmd": "black", "on": false}));
    assert_eq!(on(&state, "room"), "Good morning");
    assert_eq!(state["covered"], json!([]));
    // On already, or off already: nothing to say.
    pause();
    app.send(json!({"cmd": "black", "on": false}));
    app.nothing_said();
}

#[test]
fn out_09_black_and_a_clear_leave_an_opened_lock_open_and_restore_after_a_start_closes_it() {
    let data = folder();
    {
        let daemon = Daemon::start_in(&data, Some(&file()));
        let mut app = daemon.app();
        assert_eq!(live(&mut app)["locked"], true);
        app.after(json!({"cmd": "lock", "on": false}));
        for command in [
            json!({"cmd": "clear", "layer": "slide"}),
            json!({"cmd": "restore"}),
            json!({"cmd": "black", "on": true}),
            json!({"cmd": "restore"}),
            // A slide of its own: the save with *Black* still on must not pass for the last one.
            json!({"cmd": "slide", "item": "song1", "index": 1}),
        ] {
            assert_eq!(app.after(command.clone())["locked"], false, "{command}");
        }
        common::saved_at(&data, &json!({"item": "song1", "index": 1, "aside": null}));
    }
    let daemon = Daemon::start_in(&data, Some(&file()));
    let mut app = daemon.app();
    let state = app.state();
    assert_eq!(
        (&state["black"], &state["restore"], &state["locked"]),
        (&json!(true), &json!(true), &json!(false))
    );
    let state = app.after(json!({"cmd": "restore"}));
    assert_eq!(on(&state, "stage"), on(&state, "room"));
    assert_eq!(state["locked"], true);
}

/// Black with the stage on: the daemon is killed and comes back, and neither picture changes (ENG-06).
#[test]
fn eng_06_black_is_still_on_when_the_daemon_comes_back() {
    let data = folder();
    let shown;
    {
        let daemon = Daemon::start_in(&data, Some(&file()));
        let (mut app, mut output) = (daemon.app(), daemon.output());
        live(&mut app);
        output.say();
        output.follow();
        app.send(json!({"cmd": "black", "on": true}));
        output.follow();
        shown = output.on.clone();
        common::on_disk("the save", || {
            let saved = std::fs::read_to_string(data.join("live.json"))?;
            let there = saved.contains("\"taken\":[\"black\"]");
            there
                .then_some(())
                .ok_or_else(|| std::io::Error::other("not yet"))
        });
    }
    let daemon = Daemon::start_in(&data, Some(&file()));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.on = shown.clone();
    output.say();
    output.follow();
    assert_eq!(output.on, shown);
    let state = app.until(Duration::from_secs(2), |s| s["black"] == false);
    assert_eq!(state["black_on"], true);
    assert_eq!(state["covered"], json!(["room", "stream"]));
}

/// A slide that an edit took away is said while a screen keeps it, not while it is cleared.
#[test]
fn liv_09_a_slide_that_is_gone_is_not_said_while_it_is_cleared() {
    let daemon = Daemon::start(&file());
    let mut app = daemon.app();
    live(&mut app);
    let song =
        json!({"id": "morning", "title": "Morning Over Water", "text": "[Chorus]\nOther words"});
    app.send(json!({"cmd": "song", "song": song}));
    assert_eq!(app.next()["type"], "song");
    assert!(lines(&app.state()).iter().any(|l| l.contains("not in")));
    let state = app.after(json!({"cmd": "clear", "layer": "slide"}));
    assert!(
        !lines(&state).iter().any(|l| l.contains("not in")),
        "{state}"
    );
}
