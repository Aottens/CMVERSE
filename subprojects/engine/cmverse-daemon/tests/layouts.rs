//! Saving and removing a layout (LAY-08, *Save*; LAY-06, overlap; OUT-09, the lock), on the real program: refused while
//! locked or when the core refuses the layout, written to `layouts.json`, and on the screens only at the next live command.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{fixture, folder, lines, Daemon};
use serde_json::{json, Value};

const LOCKED: &str = "Lock screens is on";

/// The fixture's room layout with its slide box at `x`.
fn full(x: f64) -> Value {
    json!({"id": "full", "name": "Full text", "width": 1920, "height": 1080, "safe": 0.05,
        "boxes": [{"x": x, "y": 140, "w": 1600, "h": 800, "content": "slide"}]})
}

/// A stage layout of two boxes, side by side or, with `over`, over each other.
fn singers(over: bool) -> Value {
    let second = if over { 500.0 } else { 960.0 };
    json!({"id": "singers", "name": "Singers", "width": 1920, "height": 1080, "stage": true,
        "boxes": [{"x": 0, "y": 0, "w": 960, "h": 1080, "content": "slide"},
                  {"x": second, "y": 0, "w": 960, "h": 1080, "content": "next_slide"}]})
}

/// The layout of the state by its id.
fn layout<'a>(state: &'a Value, id: &str) -> Option<&'a Value> {
    state["layouts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == id)
}

/// `layouts.json` once `wanted` is true of it, within 1.5 s.
fn written(data: &Path, wanted: impl Fn(&Value) -> bool) -> Value {
    let end = Instant::now() + Duration::from_millis(1500);
    loop {
        if let Ok(text) = std::fs::read_to_string(data.join("layouts.json")) {
            if let Ok(file) = serde_json::from_str::<Value>(&text) {
                if wanted(&file) {
                    return file;
                }
            }
        }
        assert!(Instant::now() < end, "layouts.json not written as wanted");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The x of the room's slide box in the state.
fn room_x(state: &Value) -> &Value {
    &state["screens"]["room"]["slide"]["boxes"][0]["x"]
}

#[test]
fn lay_08_the_state_carries_every_layout_whole() {
    let daemon = Daemon::start(&fixture());
    let state = daemon.app().state();
    let ids: Vec<&str> = state["layouts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["id"].as_str().unwrap())
        .collect();
    // The file's and those CMVERSE begins with, by id.
    assert_eq!(
        ids,
        [
            "full",
            "full-text",
            "lower",
            "lower-third",
            "stage",
            "title",
            "two-languages"
        ]
    );
    assert_eq!(layout(&state, "full").unwrap()["boxes"][0]["w"], 1600.0);
    assert_eq!(layout(&state, "stage").unwrap()["stage"], true);
}

#[test]
fn lay_08_a_saved_layout_goes_to_every_app_and_to_layouts_json() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let (mut a, mut b) = (daemon.app(), daemon.app());
    a.state();
    b.state();
    let state = a.after(json!({"cmd": "layout", "layout": singers(false)}));
    assert_eq!(layout(&state, "singers").unwrap()["boxes"][1]["x"], 960.0);
    assert_eq!(b.state(), state, "every app gets it");
    let file = written(&data, |f| f["layouts"]["singers"].is_object());
    assert_eq!(file["layouts"]["singers"]["stage"], true);
    // A layout of that id is replaced whole.
    let mut changed = singers(false);
    changed["name"] = json!("Band");
    let state = a.after(json!({"cmd": "layout", "layout": changed}));
    assert_eq!(layout(&state, "singers").unwrap()["name"], "Band");
    written(&data, |f| f["layouts"]["singers"]["name"] == "Band");
}

#[test]
fn lay_08_a_saved_layout_reaches_the_screens_only_at_the_next_live_command() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    app.after(json!({"cmd": "go"}));
    app.after(json!({"cmd": "lock", "on": false}));
    let live = app.after(json!({"cmd": "slide", "item": "song1", "index": 0}));
    assert_eq!(room_x(&live), 160.0);
    let state = app.after(json!({"cmd": "layout", "layout": full(100.0)}));
    for same in ["live", "screens", "black"] {
        assert_eq!(state[same], live[same], "{same}: ENG-02");
    }
    std::thread::sleep(Duration::from_millis(200));
    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(room_x(&state), 100.0);
}

#[test]
fn lay_08_save_and_remove_are_refused_while_locked_and_said_why() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    assert_eq!(app.after(json!({"cmd": "go"}))["locked"], true);
    let state = app.after(json!({"cmd": "layout", "layout": singers(false)}));
    assert!(layout(&state, "singers").is_none());
    assert!(lines(&state).iter().any(|l| l.contains(LOCKED)), "{state}");
    app.after(json!({"cmd": "lock", "on": false}));
    app.after(json!({"cmd": "layout", "layout": singers(false)}));
    app.after(json!({"cmd": "lock", "on": true}));
    let state = app.after(json!({"cmd": "remove_layout", "layout": "singers"}));
    assert!(layout(&state, "singers").is_some());
    assert!(lines(&state).iter().any(|l| l.contains(LOCKED)), "{state}");
}

#[test]
fn lay_06_a_stage_layout_whose_boxes_overlap_is_refused_and_said_why() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    let state = app.after(json!({"cmd": "layout", "layout": singers(true)}));
    assert!(layout(&state, "singers").is_none());
    let line = "Boxes 1 and 2 of the stage layout “Singers” lie over each other.";
    assert!(lines(&state).contains(&line), "{state}");
    std::thread::sleep(Duration::from_millis(300));
    assert!(!data.join("layouts.json").exists());
    // A save that works takes the line away.
    let state = app.after(json!({"cmd": "layout", "layout": singers(false)}));
    assert!(layout(&state, "singers").is_some());
    assert!(!lines(&state).contains(&line), "{state}");
}

#[test]
fn lay_08_a_layout_of_a_size_the_core_refuses_is_not_saved() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let mut tiny = full(160.0);
    tiny["width"] = json!(8);
    let state = app.after(json!({"cmd": "layout", "layout": tiny}));
    assert_eq!(layout(&state, "full").unwrap()["width"], 1920.0);
    assert!(
        lines(&state).iter().any(|l| l.contains("16 to 16384")),
        "{state}"
    );
}

#[test]
fn lay_08_a_layout_that_a_look_uses_is_not_removed() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let state = app.after(json!({"cmd": "remove_layout", "layout": "lower"}));
    assert!(layout(&state, "lower").is_some());
    let line = "The layout “Lower third” is used by the look “Service”, so it cannot be removed.";
    assert!(lines(&state).contains(&line), "{state}");
}

#[test]
fn lay_08_saved_and_removed_layouts_win_over_the_file_after_a_start() {
    let data = folder();
    {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        let mut app = daemon.app();
        app.state();
        app.after(json!({"cmd": "layout", "layout": full(100.0)}));
        app.after(json!({"cmd": "layout", "layout": singers(false)}));
        let state = app.after(json!({"cmd": "remove_layout", "layout": "singers"}));
        assert!(layout(&state, "singers").is_none());
        written(&data, |f| {
            f["layouts"]["singers"].is_null() && f["layouts"]["full"]["boxes"][0]["x"] == 100.0
        });
    }
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let state = daemon.app().state();
    assert_eq!(
        layout(&state, "full").unwrap()["boxes"][0]["x"],
        100.0,
        "the saved one, not the file's"
    );
    assert!(layout(&state, "singers").is_none());
    assert!(layout(&state, "lower").is_some());
}

#[test]
fn lay_08_a_layout_of_the_file_that_was_removed_stays_removed_after_a_start() {
    let data = folder();
    // A look that no longer uses "lower", so it can go.
    let file = common::changed("no-lower.json", |f| {
        f["library"]["looks"]["service"]["screens"]["stream"] = json!("full");
    });
    {
        let daemon = Daemon::start_in(&data, Some(&file));
        let mut app = daemon.app();
        app.state();
        let state = app.after(json!({"cmd": "remove_layout", "layout": "lower"}));
        assert!(layout(&state, "lower").is_none(), "{state}");
        written(&data, |f| f["removed"] == json!(["lower"]));
    }
    let daemon = Daemon::start_in(&data, Some(&file));
    assert!(layout(&daemon.app().state(), "lower").is_none());
}

#[test]
fn lay_08_a_damaged_layouts_json_is_named_and_the_daemon_runs_on() {
    let data = folder();
    std::fs::write(data.join("layouts.json"), "{\"layouts\": 7").unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let state = daemon.app().state();
    assert!(
        lines(&state).iter().any(|l| l.contains("layouts.json")),
        "{state}"
    );
    assert_eq!(layout(&state, "full").unwrap()["boxes"][0]["x"], 160.0);
}

#[test]
fn lay_08_a_removed_layout_that_cmverse_begins_with_stays_removed_after_a_start() {
    let data = folder();
    // The fixture's own look "service" stands in for the begun one, so no look uses "full-text".
    {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        let mut app = daemon.app();
        app.state();
        let state = app.after(json!({"cmd": "remove_layout", "layout": "full-text"}));
        assert!(layout(&state, "full-text").is_none(), "{state}");
        written(&data, |f| f["removed"] == json!(["full-text"]));
    }
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    assert!(layout(&daemon.app().state(), "full-text").is_none());
}
