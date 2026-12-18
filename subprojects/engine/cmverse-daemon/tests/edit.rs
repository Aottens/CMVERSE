//! Editing the service over the contract (SVC-01, SVC-03, SVC-13, SVC-14), on the real program: what is on screen
//! stays, what comes next follows at once, and the edit is saved.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::time::{Duration, Instant};

use common::{changed, fixture, folder, lines, Daemon};
use serde_json::{json, Value};

fn ids(state: &Value) -> Vec<&str> {
    state["service"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_str().unwrap())
        .collect()
}

#[test]
fn svc_01_every_kind_is_in_the_state() {
    let file = changed("kinds.json", |f| {
        let items = f["service"]["items"].as_array_mut().unwrap();
        items.push(
            json!({"id": "video", "kind": "media", "title": "Testimony", "file": "testimony.mp4"}),
        );
        items
            .push(json!({"id": "clock", "kind": "countdown", "title": "Countdown", "to": "10:00"}));
        items.push(json!({"id": "blank", "kind": "blank", "title": "Blessing"}));
        items.push(json!({"id": "again", "kind": "song", "song": "morning", "key": "A"}));
    });
    let daemon = Daemon::start(&file);
    let state = daemon.app().state();
    let items = &state["service"]["items"];
    let kinds: Vec<&str> = items
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "heading",
            "slides",
            "song",
            "media",
            "countdown",
            "blank",
            "song"
        ]
    );
    assert_eq!(items[3]["title"], "Testimony");
    assert_eq!(items[3]["slides"], json!([]));
    assert_eq!(items[4]["slides"], json!([]));
    assert_eq!(items[5]["title"], "Blessing");
    assert_eq!(items[5]["slides"], json!([{"label": null, "text": ""}]));
    assert_eq!(items[6]["key"], "A");
}

#[test]
fn svc_03_items_are_added_moved_and_removed_while_live() {
    let daemon = Daemon::start(&fixture());
    let (mut a, mut b) = (daemon.app(), daemon.app());
    a.state();
    b.state();
    let live = a.after(json!({"cmd": "slide", "item": "song1", "index": 3}));
    assert_eq!(b.state(), live);
    assert_eq!(live["next"], Value::Null);

    let blank = json!({"id": "x", "kind": "blank", "title": "Blessing"});
    let state = a.after(json!({"cmd": "add", "item": blank, "after": "song1"}));
    assert_eq!(ids(&state), ["h1", "welcome", "song1", "x"]);
    assert_eq!(
        state["next"],
        json!({"item": "x", "index": 0, "aside": null})
    );
    assert_eq!(state["why"], Value::Null);
    for same in ["live", "screens", "black"] {
        assert_eq!(state[same], live[same], "{same}");
    }
    assert_eq!(b.state(), state, "every app follows an edit");

    let state = a.after(json!({"cmd": "move", "item": "song1", "after": null}));
    assert_eq!(ids(&state), ["song1", "h1", "welcome", "x"]);
    assert_eq!(state["next"]["item"], "welcome");
    assert_eq!(state["live"], live["live"]);
    assert_eq!(state["screens"], live["screens"]);

    let state = a.after(json!({"cmd": "remove", "item": "welcome"}));
    assert_eq!(ids(&state), ["song1", "h1", "x"]);
    assert_eq!(state["next"]["item"], "x");

    // The live item stays, and says why.
    let state = a.after(json!({"cmd": "remove", "item": "song1"}));
    assert_eq!(ids(&state), ["song1", "h1", "x"]);
    assert_eq!(
        lines(&state),
        ["This item is live, so it cannot be removed."]
    );
    assert_eq!(state["screens"], live["screens"]);
}

#[test]
fn svc_13_an_add_that_cannot_be_is_said() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let twice = json!({"id": "song1", "kind": "blank"});
    let state = app.after(json!({"cmd": "add", "item": twice, "after": null}));
    assert_eq!(
        lines(&state),
        ["Two items in the service have the same id: song1."]
    );
    assert_eq!(ids(&state), ["h1", "welcome", "song1"]);
    // An item the contract does not know is a fault of the app.
    app.send(json!({"cmd": "add", "item": {"id": "y", "kind": "juggler"}, "after": null}));
    assert!(app.error().starts_with("That is no command of this daemon"));
}

#[test]
fn svc_03_an_edit_is_saved_and_there_after_a_start() {
    let data = folder();
    {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        let mut app = daemon.app();
        app.state();
        let heading = json!({"id": "x", "kind": "heading", "title": "Prayer"});
        app.after(json!({"cmd": "add", "item": heading, "after": "welcome"}));
        let start = Instant::now();
        let saved = || {
            let text = std::fs::read(data.join("live.json")).ok()?;
            let file: Value = serde_json::from_slice(&text).ok()?;
            Some(file.to_string().contains("Prayer"))
        };
        while saved() != Some(true) {
            assert!(
                start.elapsed() < Duration::from_secs(1),
                "not saved in time"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let state = daemon.app().state();
    assert_eq!(ids(&state), ["h1", "welcome", "x", "song1"]);
}
