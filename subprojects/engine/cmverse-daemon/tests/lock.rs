//! *Lock screens* (OUT-09): the engine's, so every app shows the same; on by itself when a service goes live.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::time::Duration;

use common::{fixture, folder, lines, saved_at, Daemon};
use serde_json::{json, Value};

fn wall() -> Value {
    json!([{"name": "Wall", "display": "0610-a050-00000001-1", "width": 1920, "height": 1080,
            "routes": [{"screen": "room", "part": null, "place": null}]}])
}

const LOCKED: &str = "Lock screens is on";

#[test]
fn out_09_the_lock_comes_on_by_itself_when_a_service_goes_live_in_every_app() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut other) = (daemon.app(), daemon.app());
    assert_eq!(app.state()["locked"], false);
    other.state();
    assert_eq!(app.after(json!({"cmd": "go"}))["locked"], true);
    assert_eq!(other.state()["locked"], true);
}

#[test]
fn out_09_routes_are_refused_while_locked_and_said_why() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    app.after(json!({"cmd": "go"}));
    let state = app.after(json!({"cmd": "routes", "outputs": wall()}));
    assert_eq!(state["routes"], json!([]));
    assert!(lines(&state).iter().any(|l| l.contains(LOCKED)), "{state}");
    std::thread::sleep(Duration::from_millis(300));
    assert!(!data.join("routes.json").exists());
}

#[test]
fn out_09_an_opened_lock_stays_open_until_it_is_closed() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    app.after(json!({"cmd": "go"}));
    assert_eq!(
        app.after(json!({"cmd": "lock", "on": false}))["locked"],
        false
    );
    // Go goes on while a slide is on: the lock stays open.
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(app.after(json!({"cmd": "go"}))["locked"], false);
    let state = app.after(json!({"cmd": "routes", "outputs": wall()}));
    assert_eq!(state["routes"], wall());
    assert!(!lines(&state).iter().any(|l| l.contains(LOCKED)), "{state}");
    assert_eq!(
        app.after(json!({"cmd": "lock", "on": true}))["locked"],
        true
    );
    let state = app.after(json!({"cmd": "routes", "outputs": []}));
    assert_eq!(state["routes"], wall(), "locked again by the operator");
    // Opened: a command that works takes the refusal's line away.
    app.after(json!({"cmd": "lock", "on": false}));
    let state = app.after(json!({"cmd": "routes", "outputs": []}));
    assert_eq!(state["routes"], json!([]));
    assert!(!lines(&state).iter().any(|l| l.contains(LOCKED)), "{state}");
}

#[test]
fn out_09_after_a_start_the_lock_comes_again_when_the_service_goes_live() {
    let data = folder();
    {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        let mut app = daemon.app();
        app.state();
        let state = app.after(json!({"cmd": "go"}));
        app.after(json!({"cmd": "lock", "on": false}));
        saved_at(&data, &state["live"]);
    }
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    let state = app.state();
    assert_eq!(state["black"], true);
    assert_eq!(state["locked"], false, "nothing is on: black after a start");
    assert_eq!(app.after(json!({"cmd": "go"}))["locked"], true);
}

/// ENG-06: the daemon came back and the output still shows the saved slide, so the service is live again.
#[test]
fn out_09_the_lock_comes_on_when_an_output_still_shows_the_service_after_a_start() {
    let data = folder();
    let shown;
    {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        let (mut app, mut output) = (daemon.app(), daemon.output());
        app.state();
        output.say();
        output.follow();
        app.send(json!({"cmd": "go"}));
        let state = app.until(Duration::from_secs(2), |s| !s["live"].is_null());
        output.follow();
        shown = output.on.clone();
        saved_at(&data, &state["live"]);
    }
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    assert_eq!(app.state()["locked"], false);
    output.on = shown;
    output.say();
    let state = app.until(Duration::from_secs(2), |s| s["black"] == false);
    assert_eq!(state["locked"], true);
}
