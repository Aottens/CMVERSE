//! *Identify* (OUT-02) and the test picture (OUT-08), each on one display by a command, both refused while *Lock screens*
//! is on (OUT-09); on the real program with the small fake output.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::time::Duration;

use common::{fixture, folder, lines, App, Daemon, Output};
use serde_json::{json, Value};

const LOCKED: &str = "Lock screens is on";
const PROJECTOR: &str = "0610-a050-00000001-1";

fn routed(name: &str, display: &str) -> Value {
    json!({"name": name, "display": display, "width": 1920, "height": 1080,
           "routes": [{"screen": "room", "part": null, "place": null}]})
}

/// A daemon on the fixture with these routes, an app and an output that follows it.
fn started(outputs: &Value) -> (Daemon, App, Output) {
    let data = folder();
    std::fs::write(
        data.join("routes.json"),
        json!({"outputs": outputs}).to_string(),
    )
    .unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    app.until(LONG, |s| s["output"]["ready"] == true);
    (daemon, app, output)
}

const LONG: Duration = Duration::from_secs(2);

/// The state once the app's command has had its effect.
fn after(app: &mut App, command: Value, done: impl Fn(&Value) -> bool) -> Value {
    app.send(command);
    app.until(LONG, done)
}

/// Whether the state has the line of the lock.
fn refused(state: &Value) -> bool {
    lines(state).iter().any(|l| l.contains(LOCKED))
}

/// Go, followed by the output, until the lock is on (OUT-09).
fn live(app: &mut App, output: &mut Output) {
    app.send(json!({"cmd": "go"}));
    output.follow();
    app.until(LONG, |s| s["locked"] == true && s["output"]["on"] == true);
}

/// The `test` of every output, as the app reads it.
fn tests(state: &Value) -> Vec<(String, bool)> {
    let outputs = state["outputs"].as_array().unwrap();
    outputs
        .iter()
        .map(|o| {
            let test = o["test"].as_bool().expect("every output says test");
            (o["name"].as_str().unwrap().to_string(), test)
        })
        .collect()
}

/// The next message to the output that is not scenes.
fn told(output: &mut Output) -> Value {
    loop {
        let message = output.link.next();
        if message["type"] != "scenes" {
            return message;
        }
    }
}

#[test]
fn out_08_the_test_picture_goes_to_its_output_alone_and_away_again() {
    let both = json!([
        routed("Wall", PROJECTOR),
        routed("Side", "0610-a050-00000002-1")
    ]);
    let (_daemon, mut app, mut output) = started(&both);
    let on = json!({"cmd": "test", "output": "Wall", "on": true});
    let state = after(&mut app, on, |s| s["outputs"][0]["test"] == true);
    assert_eq!(
        tests(&state),
        [("Wall".to_string(), true), ("Side".to_string(), false)]
    );
    let scenes = output.scenes();
    assert_eq!(scenes["test"], json!(["Wall"]));
    // Go goes on underneath: the screens are as they would be without it.
    assert_eq!(scenes["outputs"], both);
    let off = json!({"cmd": "test", "output": "Wall", "on": false});
    let state = after(&mut app, off, |s| s["outputs"][0]["test"] == false);
    assert_eq!(
        tests(&state),
        [("Wall".to_string(), false), ("Side".to_string(), false)]
    );
    let scenes = output.scenes();
    assert!(scenes.get("test").is_none(), "{scenes}");
}

#[test]
fn out_08_until_a_route_is_set_the_one_output_has_the_test_picture() {
    let (_daemon, mut app, mut output) = started(&json!([]));
    let on = json!({"cmd": "test", "output": "", "on": true});
    let state = after(&mut app, on, |s| s["outputs"][0]["test"] == true);
    assert_eq!(tests(&state), [(String::new(), true)]);
    assert_eq!(output.scenes()["test"], json!([""]));
}

#[test]
fn out_08_an_output_that_goes_from_the_routes_takes_its_test_picture_with_it() {
    let (_daemon, mut app, mut output) = started(&json!([routed("Wall", PROJECTOR)]));
    let on = json!({"cmd": "test", "output": "Wall", "on": true});
    after(&mut app, on, |s| s["outputs"][0]["test"] == true);
    output.scenes();
    let side = json!([routed("Side", PROJECTOR)]);
    app.send(json!({"cmd": "routes", "outputs": side}));
    let state = app.until(LONG, |s| s["routes"] == side);
    assert_eq!(tests(&state), [("Side".to_string(), false)]);
    assert!(output.scenes().get("test").is_none());
    // Wall comes back: without a test picture.
    let wall = json!([routed("Wall", PROJECTOR)]);
    app.send(json!({"cmd": "routes", "outputs": wall}));
    let state = app.until(LONG, |s| s["routes"] == wall);
    assert_eq!(tests(&state), [("Wall".to_string(), false)]);
}

#[test]
fn out_08_an_output_that_is_not_there_changes_nothing() {
    let (_daemon, mut app, mut output) = started(&json!([routed("Wall", PROJECTOR)]));
    app.send(json!({"cmd": "test", "output": "Nowhere", "on": true}));
    app.nothing_said();
    output.silent(Duration::from_millis(300));
}

#[test]
fn out_09_the_test_picture_is_refused_while_locked_on_and_off() {
    let (_daemon, mut app, mut output) = started(&json!([routed("Wall", PROJECTOR)]));
    live(&mut app, &mut output);
    let on = json!({"cmd": "test", "output": "Wall", "on": true});
    let state = after(&mut app, on.clone(), refused);
    assert_eq!(tests(&state), [("Wall".to_string(), false)]);
    output.silent(Duration::from_millis(300));
    // Opened, on, closed again: it cannot be taken away either until the lock is opened.
    after(&mut app, json!({"cmd": "lock", "on": false}), |s| {
        s["locked"] == false
    });
    after(&mut app, on, |s| s["outputs"][0]["test"] == true);
    after(&mut app, json!({"cmd": "lock", "on": true}), |s| {
        s["locked"] == true
    });
    let off = json!({"cmd": "test", "output": "Wall", "on": false});
    let state = after(&mut app, off, refused);
    assert_eq!(tests(&state), [("Wall".to_string(), true)]);
}

#[test]
fn out_08_a_test_picture_is_not_kept_after_a_start() {
    let data = folder();
    std::fs::write(
        data.join("routes.json"),
        json!({"outputs": [routed("Wall", PROJECTOR)]}).to_string(),
    )
    .unwrap();
    {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        let mut app = daemon.app();
        app.state();
        app.send(json!({"cmd": "test", "output": "Wall", "on": true}));
        app.until(LONG, |s| s["outputs"][0]["test"] == true);
    }
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    assert_eq!(tests(&app.state()), [("Wall".to_string(), false)]);
    output.say();
    assert!(output.scenes().get("test").is_none());
}

#[test]
fn out_02_identify_goes_to_the_output_once_and_changes_no_state() {
    let (_daemon, mut app, mut output) = started(&json!([]));
    app.send(json!({"cmd": "identify", "display": PROJECTOR}));
    assert_eq!(
        told(&mut output),
        json!({"v": 1, "type": "identify", "display": PROJECTOR})
    );
    app.nothing_said();
    output.silent(Duration::from_millis(300));
}

#[test]
fn out_09_identify_is_refused_while_locked() {
    let (_daemon, mut app, mut output) = started(&json!([]));
    live(&mut app, &mut output);
    after(
        &mut app,
        json!({"cmd": "identify", "display": PROJECTOR}),
        refused,
    );
    output.silent(Duration::from_millis(300));
    // Opened, it goes.
    after(&mut app, json!({"cmd": "lock", "on": false}), |s| {
        s["locked"] == false
    });
    app.send(json!({"cmd": "identify", "display": PROJECTOR}));
    assert_eq!(told(&mut output)["type"], "identify");
}
