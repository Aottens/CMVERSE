//! The contract with the output (`INTERFACE.md`), on the real program, with a small fake output: every
//! screen's scene, the next one ahead of time, and what the output says back (ENG-04, the daemon's half).

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::time::Duration;

use common::{changed, fixture, folder, lines, Daemon};
use serde_json::{json, Value};

/// The text a scene puts in its first box.
fn text(scene: &Value) -> &str {
    let text = &scene["scene"]["slide"]["boxes"][0]["text"];
    text.as_str().unwrap_or_else(|| panic!("no text: {scene}"))
}

const COMING: [&str; 6] = [
    "Good morning",
    "Coffee after the service",
    "The morning comes over the water\nand every window is gold",
    "Sing, for the night is behind us",
    "The harbour is waking in silence",
    "Sing, for the night is behind us",
];

#[test]
fn eng_04_the_next_scene_is_there_before_go() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    let mut scenes = output.follow();
    // Before the first Go the screens are empty, and the first slide is on its way.
    for screen in ["room", "stream"] {
        assert_eq!(
            scenes["screens"][screen]["now"]["scene"],
            json!({"slide": null})
        );
    }
    for coming in COMING {
        for screen in ["room", "stream"] {
            assert_eq!(text(&scenes["screens"][screen]["next"]), coming);
        }
        app.send(json!({"cmd": "go"}));
        let after = output.follow();
        for screen in ["room", "stream"] {
            assert_eq!(
                after["screens"][screen]["now"],
                scenes["screens"][screen]["next"]
            );
        }
        scenes = after;
        std::thread::sleep(Duration::from_millis(160)); // LIV-05
    }
    assert_eq!(scenes["screens"]["room"]["next"], Value::Null);
    assert_eq!(scenes["screens"]["stream"]["next"], Value::Null);
}

#[test]
fn eng_04_the_message_is_the_one_in_the_contract() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    let state = app.until(Duration::from_secs(1), |s| s["output"]["ready"] == true);
    assert_eq!(state["output"], json!({"on": true, "ready": true}));
    app.send(json!({"cmd": "slide", "item": "song1", "index": 3}));
    let mut scenes = output.scenes();
    for screen in ["room", "stream"] {
        let id = scenes["screens"][screen]["now"]["id"].take();
        assert!(id.as_str().is_some_and(|id| !id.is_empty()), "{id}");
    }
    let state = app.state();
    assert_eq!(
        scenes,
        json!({"v": 1, "type": "scenes", "leading": "room", "screens": {
            "room": {"now": {"id": null, "scene": state["screens"]["room"]}, "next": null},
            "stream": {"now": {"id": null, "scene": state["screens"]["stream"]}, "next": null}
        }})
    );
}

#[test]
fn eng_04_the_scenes_name_the_screen_that_leads() {
    // The output has no look: it is told which screen goes to its display when nobody chose one.
    for (name, change, leads) in [
        ("leads.json", json!("stream"), json!("stream")),
        ("nobody-leads.json", Value::Null, json!("room")),
    ] {
        let file = changed(name, |f| {
            f["library"]["looks"]["service"]["leading"] = change;
        });
        let daemon = Daemon::start(&file);
        let mut output = daemon.output();
        output.say();
        assert_eq!(output.scenes()["leading"], leads, "{name}");
    }
}

#[test]
fn eng_04_the_same_scene_has_the_same_id_also_after_a_restart() {
    let data = folder();
    let ids = |index: usize| {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        let (mut app, mut output) = (daemon.app(), daemon.output());
        app.state();
        app.send(json!({"cmd": "slide", "item": "song1", "index": index}));
        app.state();
        output.say();
        output.follow();
        output.on
    };
    // The chorus is sung twice: nothing on the screen changes between them.
    let chorus = ids(1);
    assert_eq!(chorus, ids(3));
    let verse = ids(2);
    for screen in ["room", "stream"] {
        assert_ne!(chorus[screen], verse[screen]);
    }
    assert_ne!(chorus["room"], chorus["stream"]);
}

#[test]
fn eng_04_the_output_speaks_first() {
    // A daemon that comes back must know what is on before it says anything (ENG-06, VSA-01g).
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = (daemon.app(), daemon.output());
    let state = app.state();
    assert_eq!(state["output"], Value::Null);
    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(state["output"], Value::Null);
    output.silent(Duration::from_millis(300));
    output.say();
    assert_eq!(
        text(&output.follow()["screens"]["room"]["now"]),
        "Good morning"
    );
}

#[test]
fn eng_04_what_is_on_and_what_is_ready_is_in_the_state() {
    // Both screens count (OUT-12) because both have a route.
    let data = common::folder();
    let route = |screen| json!({"screen": screen, "part": null, "place": null});
    let outputs = json!([{"name": "Wall", "display": null, "width": 1920, "height": 1080,
        "routes": [route("room"), route("stream")]}]);
    std::fs::write(
        data.join("routes.json"),
        json!({"outputs": outputs}).to_string(),
    )
    .unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    let wait = Duration::from_secs(1);
    let is =
        |on: bool, ready: bool| move |s: &Value| s["output"] == json!({"on": on, "ready": ready});
    let scenes = output.scenes();
    app.until(wait, is(false, false));
    output.take(&scenes);
    let ready = std::mem::take(&mut output.ready);
    output.say();
    app.until(wait, is(true, false));
    // Only one screen's next picture, then both.
    output.ready = ready.iter().take(1).cloned().collect();
    output.say();
    output.ready = ready;
    output.say();
    app.until(wait, is(true, true));

    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(state["output"], json!({"on": false, "ready": false}));
    let scenes = output.scenes();
    output.take(&scenes);
    let stream = output.on.remove("stream").unwrap();
    output.say();
    app.until(wait, is(false, true));
    output.on.insert("stream".into(), stream);
    output.say();
    app.until(wait, is(true, true));

    drop(output);
    app.until(wait, |s| s["output"].is_null());
}

#[test]
fn eng_04_a_screen_that_cannot_be_drawn_keeps_its_picture() {
    let file = changed("no-layout.json", |f| {
        f["library"]["looks"]["service"]["screens"]["stage"] = json!("notes");
    });
    let daemon = Daemon::start(&file);
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    app.after(json!({"cmd": "go"}));
    output.on.insert("stage".into(), "what was on".into());
    output.say();
    let scenes = output.follow();
    assert_eq!(
        scenes["screens"]["stage"],
        json!({"now": null, "next": null})
    );
    assert_eq!(output.on["stage"], "what was on");
    assert_eq!(text(&scenes["screens"]["room"]["now"]), "Good morning");
    // It is said already, so it does not keep the output from being in step.
    let state = app.until(Duration::from_secs(1), |s| s["output"]["ready"] == true);
    assert_eq!(state["output"]["on"], true);
    assert_eq!(lines(&state).len(), 1);
}

#[test]
fn eng_02_the_output_hears_only_what_changes() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    output.link.nothing_said();
    app.send(json!({"cmd": "go"}));
    output.follow();
    app.send(json!({"cmd": "go"})); // the second one within 150 ms
    app.send(json!({"cmd": "back"})); // refused
    app.send(json!({"cmd": "part", "part": "V1"})); // refused
    daemon.app().state();
    app.until(Duration::from_secs(1), |s| lines(s) == ["No song is live."]);
    output.link.nothing_said();
}

#[test]
fn eng_04_an_output_that_comes_back_has_the_scenes_at_once() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let mut output = daemon.output();
    output.say();
    output.follow();
    app.send(json!({"cmd": "go"}));
    let scenes = output.follow();
    drop(output);
    app.until(Duration::from_secs(1), |s| {
        s["output"].is_null() && s["live"].is_object()
    });
    // It may have nothing on, or still all of it.
    for keeps in [false, true] {
        let mut output = daemon.output();
        if keeps {
            output.take(&scenes);
        }
        output.say();
        assert_eq!(output.scenes(), scenes);
    }
}

#[test]
fn eng_12_what_the_output_cannot_do_is_a_line_until_it_is_solved() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    let wait = Duration::from_secs(1);
    let line = "The stream screen has no output.";
    output.failed = vec![line.into(), line.into()];
    output.say();
    app.until(wait, |s| lines(s) == [line]);
    // It stays with what else is wrong, and when a command works.
    app.send(json!({"cmd": "part", "part": "C"}));
    app.until(wait, |s| lines(s) == [line, "No song is live."]);
    app.send(json!({"cmd": "go"}));
    app.until(wait, |s| lines(s) == [line]);
    output.failed.clear();
    output.say();
    app.until(wait, |s| lines(s).is_empty());
    // What an output said goes with it.
    output.failed = vec![line.into()];
    output.say();
    app.until(wait, |s| lines(s) == [line]);
    drop(output);
    app.until(wait, |s| lines(s).is_empty());
}

#[test]
fn eng_08_after_a_power_cut_the_output_gets_black_and_the_next_slide() {
    let data = folder();
    let first = Daemon::start_in(&data, Some(&fixture()));
    let mut app = first.app();
    app.state();
    app.after(json!({"cmd": "slide", "item": "song1", "index": 1}));
    std::thread::sleep(Duration::from_secs(1));
    drop(first);
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut output = daemon.output();
    output.say();
    let scenes = output.follow();
    for screen in ["room", "stream"] {
        let screen = &scenes["screens"][screen];
        assert_eq!(screen["now"]["scene"], json!({"slide": null}));
        assert_eq!(text(&screen["next"]), "The harbour is waking in silence");
    }
}

#[test]
fn eng_04_what_is_no_answer_is_told_to_its_sender_and_changes_nothing() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    let state = app.until(Duration::from_secs(1), |s| s["output"]["ready"] == true);
    let answer = json!({"v": 1, "type": "output", "on": {}, "ready": [], "failed": []});
    for (key, wrong) in [
        ("v", json!(2)),
        ("type", json!("state")),
        ("on", json!([])),
        ("ready", Value::Null),
        ("failed", json!(["a line"])),
    ] {
        let mut message = answer.clone();
        message[key] = wrong;
        output.link.text(&message.to_string());
        assert!(!output.link.error().is_empty(), "{message}");
    }
    // The output gives no commands, and an app does not speak for the output.
    output.link.send(json!({"cmd": "go"}));
    output.link.error();
    app.text(&answer.to_string());
    app.error();
    assert_eq!(daemon.app().state(), state);
    // The connection is still good.
    app.send(json!({"cmd": "go"}));
    assert_eq!(
        text(&output.follow()["screens"]["room"]["now"]),
        "Good morning"
    );
}
