//! The picture of a layout being edited (LAY-08, the picture; LAY-10), on the real program with the small fake output:
//! the layout goes to the output with a slide, apart from the scenes, and its picture comes back to the apps. Nothing
//! on the screens and nothing in the state changes.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::time::Duration;

use common::{fixture, lines, Daemon};
use serde_json::{json, Value};

/// The fixture's room layout with its slide box at `x`, being edited.
fn full(x: f64) -> Value {
    json!({"id": "full", "name": "Full text", "width": 1920, "height": 1080, "safe": 0.05,
        "boxes": [{"x": x, "y": 140, "w": 1600, "h": 800, "content": "slide"}]})
}

/// The fixture's fullest slide: the first verse of its song.
const FULLEST: &str = "The morning comes over the water\nand every window is gold";

/// An app and the fake output, in step with each other.
fn linked(daemon: &Daemon) -> (common::App, common::Output) {
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    app.until(Duration::from_secs(1), |s| {
        s["output"] == json!({"on": true, "ready": true})
    });
    (app, output)
}

/// The next message to the output, which must be the layout to draw.
fn to_draw(output: &mut common::Output) -> Value {
    let message = output.link.next();
    assert_eq!(message["type"], "draw_layout", "{message}");
    message
}

#[test]
fn lay_08_a_layout_being_edited_goes_to_the_output_with_the_fullest_slide() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = linked(&daemon);
    app.send(json!({"cmd": "draw_layout", "layout": full(400.0), "slide": null}));
    let message = to_draw(&mut output);
    assert_eq!(message["layout"], "full");
    let layer = &message["scene"]["slide"];
    assert_eq!(
        (&layer["width"], &layer["height"]),
        (&json!(1920.0), &json!(1080.0))
    );
    assert_eq!(layer["boxes"][0]["x"], 400.0);
    assert_eq!(layer["boxes"][0]["text"], FULLEST);
    assert!(
        message["id"].as_str().is_some_and(|id| !id.is_empty()),
        "{message}"
    );
    // No state changes and no scenes go out: what is on the screens stays as it is.
    app.nothing_said();
    output.silent(Duration::from_millis(200));

    // The same layout and slide are the same scene, with the same id; a change is another.
    app.send(json!({"cmd": "draw_layout", "layout": full(400.0)}));
    assert_eq!(to_draw(&mut output)["id"], message["id"]);
    app.send(json!({"cmd": "draw_layout", "layout": full(500.0)}));
    assert_ne!(to_draw(&mut output)["id"], message["id"]);
}

#[test]
fn lay_08_a_layout_being_edited_goes_with_the_slide_the_builder_chooses() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = linked(&daemon);
    let slide = json!({"item": "welcome", "index": 1});
    app.send(json!({"cmd": "draw_layout", "layout": full(160.0), "slide": slide}));
    let message = to_draw(&mut output);
    assert_eq!(
        message["scene"]["slide"]["boxes"][0]["text"],
        "Coffee after the service"
    );
}

#[test]
fn lay_08_a_layout_being_edited_is_drawn_while_the_screens_are_locked_and_saved_layouts_stay() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = linked(&daemon);
    let live = app.after(json!({"cmd": "go"}));
    assert_eq!(live["locked"], true);
    output.follow();
    let live = app.until(Duration::from_secs(1), |s| {
        s["output"] == json!({"on": true, "ready": true})
    });
    let mut new = full(400.0);
    new["id"] = json!("new");
    app.send(json!({"cmd": "draw_layout", "layout": new}));
    assert_eq!(to_draw(&mut output)["layout"], "new");
    // Not refused, not saved, and nothing live changes.
    app.nothing_said();
    output.silent(Duration::from_millis(200));
    let mut later = daemon.app();
    let state = later.state();
    for same in ["live", "screens", "layouts", "locked", "messages"] {
        assert_eq!(state[same], live[same], "{same}");
    }
    assert!(lines(&state).is_empty(), "{state}");
}

#[test]
fn lay_08_the_picture_of_a_layout_being_edited_goes_to_every_app_as_it_came() {
    let daemon = Daemon::start(&fixture());
    let (mut first, mut output) = linked(&daemon);
    let mut second = daemon.app();
    second.state();
    let picture =
        json!({"type": "layout_picture", "layout": "full", "id": "e1", "png": "iVBORw0KGgoAAAA"});
    output.link.send(picture.clone());
    let mut sent = picture;
    sent["v"] = json!(1);
    assert_eq!(first.next(), sent);
    assert_eq!(second.next(), sent);
    // It changes no state and is not kept for an app that comes later.
    first.nothing_said();
    output.silent(Duration::from_millis(200));
    let mut later = daemon.app();
    later.state();
    later.nothing_said();
}

#[test]
fn lay_08_a_layout_picture_without_its_png_is_a_fault_of_the_output() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = linked(&daemon);
    output
        .link
        .send(json!({"type": "layout_picture", "layout": "full", "id": "e1"}));
    assert_eq!(output.link.next()["type"], "error");
    app.nothing_said();
}

#[test]
fn lay_08_a_malformed_layout_to_draw_is_a_fault_of_the_app() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = linked(&daemon);
    app.send(json!({"cmd": "draw_layout", "layout": {"id": "full"}}));
    app.error();
    output.silent(Duration::from_millis(200));
}
