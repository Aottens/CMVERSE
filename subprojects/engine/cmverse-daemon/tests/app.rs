//! The contract with the app (`INTERFACE.md`), on the real program: the state at once, commands in, an app
//! that may go (ENG-05), and this computer alone (ENG-11).

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::io::Write;
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::time::Duration;

use common::{changed, fixture, on, Daemon};
use serde_json::{json, Value};
use tungstenite::client::IntoClientRequest;
use tungstenite::{Error, HandshakeError, Message};

#[test]
fn eng_05_an_app_gets_the_whole_state_at_once() {
    let daemon = Daemon::start(&fixture());
    let mut state = daemon.app().state();
    // Every layout, whole (LAY-08): checked in `layouts.rs`.
    assert_eq!(state["layouts"].as_array().map(Vec::len), Some(7));
    state.as_object_mut().unwrap().remove("layouts");
    let v1 = "The morning comes over the water\nand every window is gold";
    let c = "Sing, for the night is behind us";
    let v2 = "The harbour is waking in silence";
    assert_eq!(
        state,
        json!({
            "v": 1,
            "type": "state",
            "look": "service",
            "looks": [{"id": "service", "name": "Service"}, {"id": "two-languages", "name": "Two languages"}],
            "service": {"id": "sunday", "name": "Sunday", "look": "service", "items": [
                {"id": "h1", "kind": "heading", "title": "Before the service", "key": null, "slides": [], "aside": []},
                {"id": "welcome", "kind": "slides", "title": "Welcome", "key": null, "aside": [], "slides": [
                    {"label": null, "text": "Good morning"},
                    {"label": null, "text": "Coffee after the service"}
                ]},
                {"id": "song1", "kind": "song", "title": "Morning Over Water", "key": "G",
                 "aside": [{"label": "B", "text": "Hold on, hold on"}], "slides": [
                    {"label": "V1", "text": v1},
                    {"label": "C", "text": c},
                    {"label": "V2", "text": v2},
                    {"label": "C", "text": c}
                ]}
            ]},
            "songs": [{"id": "morning", "title": "Morning Over Water", "key": "G"}],
            "search": "",
            "found": ["morning"],
            "saved": true,
            "live": null,
            "words": null,
            "black": false,
            "black_on": false,
            "covered": [],
            "cleared": false,
            "restore": false,
            "changed": false,
            "off_list": null,
            "service_place": null,
            "next": {"item": "welcome", "index": 0, "aside": null},
            "why": null,
            "screens": {"room": null, "stream": null},
            "leading": "room",
            "output": null,
            "messages": [],
            "displays": [],
            "outputs": [{"name": "", "display": null, "screens": ["room"], "state": "waiting", "why": null, "test": false}],
            "routes": [],
            "screen_names": ["Room", "Stage", "Stream", "room", "stream"],
            "locked": false
        })
    );
}

/// UI-05: the app puts the room first and largest, and may not guess which screen that is (SNG-06).
#[test]
fn ui_05_the_state_says_which_screen_leads() {
    let file = changed("leading.json", |f| {
        let look = &mut f["library"]["looks"]["service"];
        look["leading"] = json!("stream");
    });
    let daemon = Daemon::start(&file);
    let mut app = daemon.app();
    assert_eq!(app.state()["leading"], "stream", "also before the first Go");
    assert_eq!(app.after(json!({"cmd": "go"}))["leading"], "stream");
}

/// UI-05, UI-11: before the first live command the screens zone lists the screens of the look Go brings, each with
/// nothing drawn yet, and no line for the operator; once live, their scenes.
#[test]
fn ui_05_before_the_first_live_command_the_state_lists_the_screens_of_the_look_go_brings() {
    let file = changed("coming.json", |f| {
        f["library"]["looks"]["other"] =
            json!({"id": "other", "name": "Other", "screens": {"wall": "full"}});
    });
    let daemon = Daemon::start(&file);
    let mut app = daemon.app();
    let state = app.state();
    assert_eq!(state["look"], "service");
    assert_eq!(state["screens"], json!({"room": null, "stream": null}));
    assert_eq!(state["leading"], "room");
    assert_eq!(state["messages"], json!([]));
    let state = app.after(json!({"cmd": "look", "look": "other"}));
    assert_eq!(state["screens"], json!({"wall": null}), "the chosen look");
    assert_eq!(state["leading"], "wall");
    let state = app.after(json!({"cmd": "go"}));
    assert!(state["screens"]["wall"].is_object(), "{state}");
}

/// SNG-13, UI-08, UI-10: the app shows a song's slides as the room does, without its chord marks; a slides item as typed.
#[test]
fn sng_13_the_state_gives_a_songs_slides_and_parts_aside_without_chords() {
    let file = changed("chords.json", |f| {
        let parts = &mut f["library"]["songs"]["morning"]["parts"];
        parts[0]["text"] =
            json!("[G]The morning [C]comes over the water\n[D] [G]\nand every window is gold");
        parts[3]["text"] = json!("[Em]Hold on, [*Coda]hold on");
        f["service"]["items"][1]["slides"][0] = json!("Good [morning]");
    });
    let daemon = Daemon::start(&file);
    let state = daemon.app().state();
    let items = &state["service"]["items"];
    assert_eq!(
        items[2]["slides"][0]["text"],
        "The morning comes over the water\nand every window is gold"
    );
    assert_eq!(items[2]["aside"][0]["text"], "Hold on, hold on");
    assert_eq!(items[1]["slides"][0]["text"], "Good [morning]");
}

/// FIX-85: what takes long at a start (looking up the fonts, measuring the breaks) is done when the daemon says that it
/// listens. So many lines on a slide take seconds to measure; `state` waits one.
#[test]
fn eng_05_the_state_is_ready_when_the_daemon_says_that_it_listens() {
    let file = changed("long.json", |f| {
        let long = vec!["the harbour is waking in silence"; 400].join("\n");
        f["library"]["songs"]["morning"]["parts"][0]["text"] = json!(long);
        f["library"]["layouts"]["full"]["boxes"][0]["style"] = json!({"size": 4});
    });
    let daemon = Daemon::start(&file);
    daemon.app().state();
}

#[test]
fn eng_05_every_app_follows_every_command() {
    let daemon = Daemon::start(&fixture());
    let (mut a, mut b) = (daemon.app(), daemon.app());
    a.state();
    b.state();
    for (command, text) in [
        (json!({"cmd": "go"}), "Good morning"),
        (
            json!({"cmd": "slide", "item": "song1", "index": 1}),
            "Sing, for the night is behind us",
        ),
        (
            json!({"cmd": "part", "part": "V2"}),
            "The harbour is waking in silence",
        ),
        (json!({"cmd": "part", "part": "B"}), "Hold on, hold on"),
        (json!({"cmd": "back"}), "The harbour is waking in silence"),
    ] {
        let state = a.after(command);
        assert_eq!(on(&state, "room"), text);
        assert_eq!(on(&state, "stream"), text);
        assert_eq!(b.state(), state);
    }
    let state = a.after(json!({"cmd": "slide", "item": "song1", "index": 3}));
    assert_eq!(
        state["live"],
        json!({"item": "song1", "index": 3, "aside": null})
    );
    assert_eq!(state["next"], Value::Null);
    assert_eq!(state["why"], "This is the last slide of the service.");
}

#[test]
fn eng_05_an_app_that_goes_and_comes_back_changes_nothing() {
    let daemon = Daemon::start(&fixture());
    let mut first = daemon.app();
    first.state();
    first.after(json!({"cmd": "slide", "item": "song1", "index": 2}));
    let live = first.after(json!({"cmd": "part", "part": "B"}));
    assert_eq!(on(&live, "room"), "Hold on, hold on");
    let mut other = daemon.app();
    assert_eq!(other.state(), live);

    // One that closes as it should, one that is gone at once, one that is killed halfway a message.
    first.0.close(None).unwrap();
    drop(daemon.app());
    let mut killed = daemon.app();
    killed
        .0
        .get_mut()
        .write_all(&[0x81, 0xfe, 0x10, 0x00, 1, 2, 3])
        .unwrap();
    drop(killed);
    // One that never finishes connecting.
    let mut half = TcpStream::connect(daemon.addr).unwrap();
    half.write_all(b"GET / HTTP/1.1\r\n").unwrap();

    assert_eq!(daemon.app().state(), live);
    other.nothing_said();
    let state = other.after(json!({"cmd": "go"}));
    assert_eq!(on(&state, "room"), "Sing, for the night is behind us");
}

#[test]
fn eng_05_an_app_that_hangs_holds_up_nothing() {
    // Slides so large that what is not read soon fills every buffer on the way.
    let file = changed("large.json", |f| {
        f["service"]["items"][1]["slides"] = json!(["a".repeat(200_000), "b".repeat(200_000)]);
    });
    let daemon = Daemon::start(&file);
    let mut hangs = daemon.app();
    let mut app = daemon.app();
    app.state();
    let rounds = 100;
    for n in 0..rounds {
        // An answer that takes a second fails in here.
        let index = n % 2;
        let state = app.after(json!({"cmd": "slide", "item": "welcome", "index": index}));
        let text = on(&state, "room");
        assert!(text.starts_with(if index == 0 { "a" } else { "b" }));
    }
    let mut got = 0;
    while hangs.0.read().is_ok() {
        got += 1;
    }
    assert!(
        got < rounds,
        "the app that hung was never let go: {got} states"
    );
    // The daemon has said so on a stderr that nobody reads, and goes on.
    app.after(json!({"cmd": "slide", "item": "song1", "index": 0}));
}

#[test]
fn eng_05_what_is_no_command_is_told_to_its_sender_and_changes_nothing() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut other) = (daemon.app(), daemon.app());
    app.state();
    other.state();
    let live = app.after(json!({"cmd": "go"}));
    other.state();
    for text in [
        "go",
        "[]",
        r#"{"cmd": "go"}"#,
        r#"{"v": 2, "cmd": "go"}"#,
        r#"{"v": 1, "cmd": "clear_everything"}"#,
        r#"{"v": 1, "cmd": "slide", "item": "song1"}"#,
        r#"{"v": 1, "cmd": "slide", "item": "song1", "index": -1}"#,
        r#"{"v": 1, "cmd": "part", "part": "Q9"}"#,
    ] {
        app.text(text);
        assert!(!app.error().is_empty(), "{text}");
    }
    app.0.send(Message::binary(vec![1, 2, 3])).unwrap();
    app.error();
    assert_eq!(daemon.app().state(), live);
    other.nothing_said();
}

#[test]
fn liv_05_the_daemon_gives_the_core_its_time_in_milliseconds() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    app.send(json!({"cmd": "go"}));
    app.send(json!({"cmd": "go"}));
    assert_eq!(on(&app.state(), "room"), "Good morning");
    app.nothing_said();
    std::thread::sleep(Duration::from_millis(200));
    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(on(&state, "room"), "Coffee after the service");
}

#[test]
fn eng_11_a_browser_is_refused() {
    let daemon = Daemon::start(&fixture());
    for (path, origin) in [
        ("/", "http://evil.example"),
        ("/", "http://127.0.0.1:7330"),
        ("/", "null"),
        ("/output", "http://evil.example"),
    ] {
        let url = format!("ws://127.0.0.1{path}");
        let mut request = url.into_client_request().unwrap();
        request
            .headers_mut()
            .insert("Origin", origin.parse().unwrap());
        let stream = TcpStream::connect(daemon.addr).unwrap();
        match tungstenite::client(request, stream) {
            Err(HandshakeError::Failure(Error::Http(answer))) => assert_eq!(answer.status(), 403),
            other => panic!("{origin}: {other:?}"),
        }
    }
    daemon.app().state();
}

#[test]
fn eng_11_listens_on_this_computer_alone() {
    let daemon = Daemon::start(&fixture());
    assert!(daemon.addr.ip().is_loopback());
    // This computer's address on its network, found without sending anything. Without a network there is none.
    let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
    let Ok(outside) = socket
        .connect("192.0.2.1:9")
        .and_then(|()| socket.local_addr())
    else {
        return;
    };
    let outside = SocketAddr::new(outside.ip(), daemon.addr.port());
    assert!(TcpStream::connect_timeout(&outside, Duration::from_secs(1)).is_err());
}
