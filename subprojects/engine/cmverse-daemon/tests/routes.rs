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

/// The output's answer with what it shows and these keys of OUT-02 and OUT-09 beside it; then the state the app reads.
fn told(app: &mut App, output: &mut Output, keys: Value) -> Value {
    let scenes = output.scenes();
    output.take(&scenes);
    let mut answer =
        json!({"type": "output", "on": output.on, "ready": output.ready, "failed": []});
    answer
        .as_object_mut()
        .unwrap()
        .extend(keys.as_object().unwrap().clone());
    output.link.send(answer);
    app.until(Duration::from_secs(2), |s| s["output"]["ready"] == true)
}

fn projector() -> Value {
    json!({"display": "0610-a050-00000001-1", "name": "Projector", "width": 3840, "height": 1080, "rate": 60.0,
           "main": false, "mirrors": null})
}

#[test]
fn out_02_the_state_has_the_displays_the_output_tells() {
    let (_daemon, mut app, mut output) = started(None);
    assert_eq!(
        app.state()["displays"],
        json!([]),
        "none while no output tells any"
    );
    let own = json!({"display": "0610-a044-00000000-2", "name": "Built-in", "width": 1512, "height": 982, "rate": 120.0,
                     "main": true, "mirrors": null});
    let displays = json!([own, projector()]);
    let state = told(&mut app, &mut output, json!({"displays": displays}));
    assert_eq!(state["displays"], displays);
}

#[test]
fn out_09_each_output_has_its_screens_display_and_state() {
    let outputs = wall(Some("room"), Some("stream"));
    let (_daemon, mut app, mut output) = started(Some(&outputs));
    let why = "The display “Projector” is gone. The output “Wall” waits until it is back.";
    let state = told(
        &mut app,
        &mut output,
        json!({"outputs": {"Wall": {"state": "gone", "display": "0610-a050-00000001-1", "why": why}}}),
    );
    assert_eq!(
        state["outputs"],
        json!([{"name": "Wall", "display": "0610-a050-00000001-1", "screens": ["room", "stream"], "state": "gone", "why": why, "test": false}])
    );
}

#[test]
fn out_09_an_output_that_the_output_does_not_name_is_waiting() {
    let outputs = wall(Some("stream"), Some("stream"));
    let (_daemon, mut app, mut output) = started(Some(&outputs));
    // Before any answer, and after one of an older output without `outputs`.
    let before = app.state();
    let waiting = json!([{"name": "Wall", "display": "0610-a050-00000001-1", "screens": ["stream"], "state": "waiting", "why": null, "test": false}]);
    assert_eq!(before["outputs"], waiting);
    let state = told(&mut app, &mut output, json!({}));
    assert_eq!(state["outputs"], waiting);
}

#[test]
fn out_09_until_a_route_is_set_the_one_output_carries_the_leading_screen() {
    let (_daemon, mut app, mut output) = started(None);
    let state = told(
        &mut app,
        &mut output,
        json!({"displays": [projector()], "outputs": {"": {"state": "on", "display": "0610-a050-00000001-1", "why": null}}}),
    );
    assert_eq!(
        state["outputs"],
        json!([{"name": "", "display": "0610-a050-00000001-1", "screens": ["room"], "state": "on", "why": null, "test": false}])
    );
}

/// What `routes.json` holds now, when it is there and whole.
fn written_routes(data: &Path) -> Option<Value> {
    let file: Value =
        serde_json::from_slice(&std::fs::read(data.join("routes.json")).ok()?).ok()?;
    Some(file["outputs"].clone())
}

/// Waits until `routes.json` holds `outputs`: OUT-13 gives it a second. Too late, it says what the daemon says.
fn written_within_a_second(daemon: &Daemon, data: &Path, outputs: &Value) {
    let start = std::time::Instant::now();
    while written_routes(data).as_ref() != Some(outputs) {
        if start.elapsed() >= Duration::from_secs(1) {
            let state = daemon.app().state();
            panic!(
                "not written in time: {:?}; the daemon says {:?}",
                written_routes(data),
                lines(&state)
            );
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn out_13_a_change_of_routes_goes_to_the_output_at_once_and_is_in_the_state() {
    let (_daemon, mut app, mut output) = started(None);
    output.follow();
    let outputs = wall(Some("room"), Some("stream"));
    app.send(json!({"cmd": "routes", "outputs": outputs}));
    app.until(Duration::from_secs(2), |s| s["routes"] == outputs);
    assert_eq!(output.scenes()["outputs"], outputs);
}

#[test]
fn out_13_until_a_route_is_set_the_state_has_no_routes() {
    let (_daemon, mut app, _output) = started(None);
    assert_eq!(app.state()["routes"], json!([]));
}

#[test]
fn out_13_routes_are_written_within_a_second_whole() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    for n in 0..20 {
        let left = if n % 2 == 0 { "room" } else { "stream" };
        let outputs = wall(Some(left), Some("stream"));
        app.after(json!({"cmd": "routes", "outputs": outputs}));
        // What is there is a whole file at any moment, the one before or a newer one.
        if data.join("routes.json").exists() {
            assert!(written_routes(&data).is_some(), "half a file");
        }
    }
    let outputs = wall(None, Some("room"));
    app.after(json!({"cmd": "routes", "outputs": outputs}));
    written_within_a_second(&daemon, &data, &outputs);
    assert!(!data.join("routes.json.tmp").exists());
}

#[test]
fn out_13_a_failed_write_keeps_the_routes_before_and_says_so() {
    let data = folder();
    let before = wall(Some("room"), None);
    routes(&data, &before);
    // A folder where the new file is first written: the write fails.
    std::fs::create_dir_all(data.join("routes.json.tmp")).unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    let outputs = wall(Some("room"), Some("stream"));
    app.send(json!({"cmd": "routes", "outputs": outputs}));
    let state = app.until(Duration::from_secs(2), |s| {
        lines(s).iter().any(|l| l.contains("routes"))
    });
    assert_eq!(state["routes"], outputs, "the output has them all the same");
    assert_eq!(
        written_routes(&data),
        Some(before),
        "the routes before are not lost"
    );
    // The disk lets it be written again: the line goes and the file is whole.
    std::fs::remove_dir_all(data.join("routes.json.tmp")).unwrap();
    app.until(Duration::from_secs(3), |s| {
        !lines(s).iter().any(|l| l.contains("routes"))
    });
    written_within_a_second(&daemon, &data, &outputs);
}

#[test]
fn out_13_without_any_route_the_default_is_back() {
    let outputs = wall(Some("room"), Some("stream"));
    let (_daemon, mut app, mut output) = started(Some(&outputs));
    output.follow();
    app.send(json!({"cmd": "routes", "outputs": []}));
    let state = app.until(Duration::from_secs(2), |s| s["routes"] == json!([]));
    assert_eq!(state["outputs"][0]["name"], "");
    assert_eq!(state["outputs"][0]["screens"], json!(["room"]));
    let scenes = output.scenes();
    assert!(scenes.get("outputs").is_none(), "{scenes}");
}

#[test]
fn out_13_a_change_of_routes_changes_nothing_live() {
    let (_daemon, mut app, mut output) = started(None);
    output.follow();
    app.send(json!({"cmd": "go"}));
    let shown = output.follow();
    let before = app.until(Duration::from_secs(2), |s| {
        !s["live"].is_null() && s["output"]["on"] == true
    });
    // The service went live, so the lock is on (OUT-09): the operator opens it.
    app.send(json!({"cmd": "lock", "on": false}));
    app.until(Duration::from_secs(2), |s| s["locked"] == false);
    let outputs = wall(Some("stream"), Some("room"));
    app.send(json!({"cmd": "routes", "outputs": outputs}));
    let state = app.until(Duration::from_secs(2), |s| s["routes"] == outputs);
    for same in ["live", "next", "black", "screens", "service"] {
        assert_eq!(state[same], before[same], "{same}");
    }
    let scenes = output.scenes();
    assert_eq!(scenes["screens"], shown["screens"]);
}

#[test]
fn out_13_two_outputs_with_one_name_or_on_one_display_are_refused() {
    let (_daemon, mut app, _output) = started(None);
    let one = |name: &str, display: &str| json!({"name": name, "display": display, "width": 1920, "height": 1080, "routes": []});
    for outputs in [
        json!([
            one("Wall", "0610-a050-00000001-1"),
            one("Wall", "0610-a050-00000002-1")
        ]),
        json!([
            one("Wall", "0610-a050-00000001-1"),
            one("Side", "0610-a050-00000001-1")
        ]),
        json!([one("", "0610-a050-00000001-1")]),
    ] {
        app.send(json!({"cmd": "routes", "outputs": outputs}));
        let error = loop {
            let message = app.next();
            if message["type"] == "error" {
                break message;
            }
        };
        assert!(
            error["message"].as_str().is_some_and(|m| !m.is_empty()),
            "{outputs}"
        );
    }
    app.send(json!({"cmd": "go"}));
    let state = app.until(Duration::from_secs(2), |s| !s["live"].is_null());
    assert_eq!(state["routes"], json!([]));
}

#[test]
fn out_10_routes_set_in_the_app_are_back_after_a_restart() {
    let data = folder();
    let outputs = wall(Some("room"), Some("stream"));
    {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        let mut app = daemon.app();
        app.state();
        app.after(json!({"cmd": "routes", "outputs": outputs}));
        written_within_a_second(&daemon, &data, &outputs);
    }
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    assert_eq!(app.state()["routes"], outputs);
    output.say();
    let scenes = output.scenes();
    assert_eq!(scenes["outputs"], outputs);
    // Black on every screen until the operator starts (ENG-08), and each output waits for its display.
    assert!(scenes["screens"]
        .as_object()
        .unwrap()
        .values()
        .all(|s| s["now"]["scene"]["slide"].is_null()));
    assert_eq!(app.state()["outputs"][0]["state"], "waiting");
}

#[test]
fn out_13_the_state_names_every_screen_a_route_can_take_also_before_go() {
    let daemon = Daemon::start(&fixture());
    let state = daemon.app().state();
    // No look is live yet: the screens of the look Go brings are listed, each with nothing drawn (UI-05).
    assert_eq!(state["screens"], json!({"room": null, "stream": null}));
    // The fixture's own and those of the look *Two languages* that every library gets (LAY-09).
    assert_eq!(
        state["screen_names"],
        json!(["Room", "Stage", "Stream", "room", "stream"])
    );
}

#[test]
fn out_13_routes_set_in_the_app_take_away_the_line_of_a_damaged_file() {
    let data = folder();
    std::fs::write(data.join("routes.json"), "{\"outputs\": [{\"name\": 7}").unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    let damaged = |s: &Value| lines(s).iter().any(|l| l.contains("routes.json"));
    assert!(damaged(&app.state()));
    let outputs = wall(Some("room"), None);
    app.send(json!({"cmd": "routes", "outputs": outputs}));
    let state = app.until(Duration::from_secs(2), |s| s["routes"] == outputs);
    assert!(!damaged(&state), "{state}");
    written_within_a_second(&daemon, &data, &outputs);
}
