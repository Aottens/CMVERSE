//! The routes of this computer (OUT-01) and which screens count for `output.on` and `output.ready` (OUT-12), on the real
//! program with the small fake output.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::path::Path;
use std::time::Duration;

use common::{fixture, folder, lines, App, Daemon, Output};
use serde_json::{json, Value};

/// The routes of the computer whose data folder this is.
fn routes(data: &Path, outputs: &Value) {
    let text = json!({"outputs": outputs}).to_string();
    std::fs::write(data.join("routes.json"), text).unwrap();
}

/// One output of two pictures side by side, for a splitter; `None` leaves a half without a route.
fn wall(left: Option<&str>, right: Option<&str>) -> Value {
    let half = |screen: Option<&str>, x: f64| {
        screen.map(|s| json!({"screen": s, "part": null, "place": {"x": x, "y": 0.0, "w": 1920.0, "h": 1080.0}}))
    };
    let routes: Vec<Value> = [half(left, 0.0), half(right, 1920.0)]
        .into_iter()
        .flatten()
        .collect();
    json!([{"name": "Wall", "display": "0610-a050-00000001-1", "width": 3840, "height": 1080, "routes": routes}])
}

/// A daemon on the fixture, whose look has the room (which leads) and the stream, with these routes when there are any.
fn started(outputs: Option<&Value>) -> (Daemon, App, Output) {
    let data = folder();
    if let Some(outputs) = outputs {
        routes(&data, outputs);
    }
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    (daemon, app, output)
}

/// The output takes the scenes, has every next ready, but shows only the screens in `on`; then what the app reads.
fn answered(app: &mut App, output: &mut Output, on: &[&str]) -> Value {
    let scenes = output.scenes();
    output.take(&scenes);
    output.on.retain(|screen, _| on.contains(&screen.as_str()));
    output.say();
    app.until(Duration::from_secs(2), |s| s["output"]["ready"] == true)["output"].clone()
}

#[test]
fn out_01_the_routes_of_this_computer_go_to_the_output_with_the_scenes() {
    let outputs = wall(Some("room"), Some("stream"));
    let (_daemon, _app, mut output) = started(Some(&outputs));
    assert_eq!(output.scenes()["outputs"], outputs);
}

#[test]
fn out_01_until_a_route_is_set_the_scenes_name_no_outputs() {
    let (_daemon, _app, mut output) = started(None);
    let scenes = output.scenes();
    assert!(scenes.get("outputs").is_none(), "{scenes}");
    assert_eq!(scenes["leading"], "room");
}

#[test]
fn out_01_routes_that_cannot_be_used_are_named_and_nothing_is_routed() {
    let data = folder();
    std::fs::write(data.join("routes.json"), "{\"outputs\": [{\"name\": 7}").unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    let state = app.state();
    assert!(
        lines(&state).iter().any(|l| l.contains("routes.json")),
        "{state}"
    );
    output.say();
    assert!(output.scenes().get("outputs").is_none());
}

#[test]
fn out_12_until_a_route_is_set_only_the_leading_screen_counts() {
    let (_daemon, mut app, mut output) = started(None);
    let state = answered(&mut app, &mut output, &["room"]);
    assert_eq!(state, json!({"on": true, "ready": true}));
}

#[test]
fn out_12_every_screen_with_a_route_counts() {
    let outputs = wall(Some("room"), Some("stream"));
    let (_daemon, mut app, mut output) = started(Some(&outputs));
    let scenes = output.scenes();
    output.take(&scenes);
    let both = output.on.clone();
    output.on.remove("stream");
    output.say();
    let state = app.until(Duration::from_secs(2), |s| s["output"]["ready"] == true);
    assert_eq!(state["output"], json!({"on": false, "ready": true}));
    // The stream's half is shown as well: now both are on.
    output.on = both;
    output.say();
    let state = app.until(Duration::from_secs(2), |s| s["output"]["on"] == true);
    assert_eq!(state["output"], json!({"on": true, "ready": true}));
}

#[test]
fn out_12_a_screen_without_a_route_is_not_waited_for() {
    let outputs = wall(None, Some("stream"));
    let (_daemon, mut app, mut output) = started(Some(&outputs));
    let state = answered(&mut app, &mut output, &["stream"]);
    assert_eq!(state, json!({"on": true, "ready": true}));
}

#[test]
fn out_12_ready_counts_the_screens_with_a_route_only() {
    let outputs = wall(None, Some("stream"));
    let (_daemon, mut app, mut output) = started(Some(&outputs));
    let scenes = output.scenes();
    output.take(&scenes);
    let stream = scenes["screens"]["stream"]["next"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    output.ready = vec![stream];
    output.say();
    let state = app.until(Duration::from_secs(2), |s| s["output"]["ready"] == true);
    assert_eq!(state["output"], json!({"on": true, "ready": true}));
}

#[test]
fn out_12_an_output_that_shows_nothing_yet_is_not_on() {
    for outputs in [None, Some(wall(Some("room"), None))] {
        let (_daemon, mut app, mut output) = started(outputs.as_ref());
        let state = answered(&mut app, &mut output, &[]);
        assert_eq!(state, json!({"on": false, "ready": true}), "{outputs:?}");
    }
}
