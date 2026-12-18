//! The pictures of the screens on their way from the output to the apps (UI-11, LAY-10), on the real program with the
//! small fake output: passed on as they are, kept for an app that comes later, gone with the output.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::time::Duration;

use common::{fixture, Daemon};
use serde_json::{json, Value};

/// Every state until the output is in step; after it nothing more is said.
fn in_step(app: &mut common::App) {
    app.until(Duration::from_secs(1), |s| {
        s["output"] == json!({"on": true, "ready": true})
    });
}

fn picture(screen: &str, id: &str, png: &str) -> Value {
    json!({"type": "picture", "screen": screen, "id": id, "png": png})
}

/// The output's message as an app gets it: with `v`, and nothing else changed.
fn as_sent(mut message: Value) -> Value {
    message["v"] = json!(1);
    message
}

#[test]
fn ui_11_a_picture_of_the_output_goes_to_every_app_and_to_one_that_comes_later() {
    let daemon = Daemon::start(&fixture());
    let (mut first, mut output) = (daemon.app(), daemon.output());
    first.state();
    output.say();
    output.follow();
    in_step(&mut first);
    let room = picture("room", "a1", "iVBORw0KGgoAAAA");
    output.link.send(room.clone());
    assert_eq!(first.next(), as_sent(room.clone()));
    // A picture is no change of the state: nothing else is said, and the output hears nothing back.
    first.nothing_said();
    output.silent(Duration::from_millis(200));

    let stream = picture("stream", "b1", "iVBORw0KGgoBBBB");
    output.link.send(stream.clone());
    assert_eq!(first.next(), as_sent(stream.clone()));
    // A newer picture of a screen takes the place of the older one.
    let newer = picture("room", "a2", "iVBORw0KGgoCCCC");
    output.link.send(newer.clone());
    assert_eq!(first.next(), as_sent(newer.clone()));

    let mut later = daemon.app();
    later.state();
    let mut got = vec![later.next(), later.next()];
    got.sort_by_key(|m| m["screen"].as_str().unwrap().to_string());
    assert_eq!(got, [as_sent(newer), as_sent(stream)]);
    later.nothing_said();
}

#[test]
fn ui_11_the_pictures_go_with_the_output_that_sent_them() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    output.link.send(picture("room", "a1", "iVBORw0KGgoAAAA"));
    app.until(Duration::from_secs(1), |s| s["output"].is_object());
    drop(output);
    app.until(Duration::from_secs(2), |s| s["output"].is_null());

    let mut later = daemon.app();
    let state = later.state();
    assert!(state["output"].is_null(), "{state}");
    later.nothing_said();
}

#[test]
fn ui_11_a_picture_without_its_screen_or_png_is_a_fault_of_the_output() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    in_step(&mut app);
    for wrong in [
        json!({"type": "picture", "id": "a1", "png": "iVBORw0KGgo"}),
        json!({"type": "picture", "screen": "room", "id": "a1"}),
        json!({"type": "picture", "screen": 3, "png": "iVBORw0KGgo"}),
    ] {
        output.link.send(wrong);
        assert!(!output.link.error().is_empty());
    }
    // The operator hears nothing of it, and no app gets a picture.
    app.nothing_said();
    let mut later = daemon.app();
    later.state();
    later.nothing_said();
}
