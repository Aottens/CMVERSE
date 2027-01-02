//! SVC-02 on the real program: `find_songs`, the search of the field that adds to the service. It is answered to the app
//! that asked alone, by the 50, and is no state: what the *Songs* page searched stays as it was. Every song here is made up.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::path::PathBuf;
use std::time::Duration;

use common::{changed, App, Daemon};
use serde_json::{json, Value};

/// The fixture with `n` more songs, *Lantern 00000* and on, each with the word `even` or `odd` in its text.
fn with(n: usize) -> PathBuf {
    changed("find.json", |file| {
        let songs = &mut file["library"]["songs"];
        for i in 0..n {
            let id = format!("l{i:05}");
            let word = if i % 2 == 0 { "even" } else { "odd" };
            let song = json!({"id": id, "title": format!("Lantern {i:05}"), "key": "D",
                "parts": [{"label": "V1", "text": format!("A light that is {word}")}]});
            match songs {
                Value::Array(list) => list.push(song),
                Value::Object(map) => {
                    map.insert(id, song);
                }
                _ => panic!("songs: {songs}"),
            }
        }
    })
}

fn found(app: &mut App, text: &str, from: usize) -> Value {
    app.send(json!({"cmd": "find_songs", "text": text, "from": from}));
    let answer = app.next();
    assert_eq!(answer["type"], "songs_found", "{answer}");
    assert_eq!(
        (&answer["text"], &answer["from"]),
        (&json!(text), &json!(from)),
        "the answer says what it answers"
    );
    answer
}

fn ids(answer: &Value) -> Vec<&str> {
    let songs = answer["songs"].as_array().unwrap();
    songs.iter().map(|s| s["id"].as_str().unwrap()).collect()
}

#[test]
fn svc_02_the_field_that_adds_gets_the_matches_by_the_50_and_how_many_there_are() {
    let daemon = Daemon::start(&with(120));
    let mut app = daemon.app();
    app.state();
    let first = found(&mut app, "lantern", 0);
    assert_eq!(first["total"], 120);
    assert_eq!(ids(&first).len(), 50);
    assert_eq!(
        first["songs"][0],
        json!({"id": "l00000", "title": "Lantern 00000", "key": "D"})
    );
    let second = found(&mut app, "lantern", 50);
    assert_eq!((ids(&second)[0], ids(&second).len()), ("l00050", 50));
    let third = found(&mut app, "lantern", 100);
    assert_eq!((ids(&third)[0], ids(&third).len()), ("l00100", 20));
    assert_eq!(third["total"], 120);
    // Past the end there is nothing, and that is no fault.
    for from in [120, 100_000] {
        let past = found(&mut app, "lantern", from);
        assert_eq!((ids(&past).len(), &past["total"]), (0, &json!(120)));
    }
    // Words of the text count as in SNG-04, the order too.
    assert_eq!(found(&mut app, "ODD light", 0)["total"], 60);
    // With nothing typed the whole library, by title.
    let all = found(&mut app, "", 100);
    assert_eq!(all["total"], 121);
    assert_eq!(ids(&all).last(), Some(&"morning"));
    let none = found(&mut app, "zzz", 0);
    assert_eq!((ids(&none).len(), &none["total"]), (0, &json!(0)));
    // `from` left out is the beginning.
    app.send(json!({"cmd": "find_songs", "text": "lantern"}));
    assert_eq!(ids(&app.next())[0], "l00000");
}

#[test]
fn svc_02_it_is_answered_to_the_app_that_asks_and_changes_no_state() {
    let daemon = Daemon::start(&with(3));
    let (mut app, mut other) = (daemon.app(), daemon.app());
    app.state();
    other.state();
    let searched = app.after(json!({"cmd": "search", "text": "harbour"}));
    other.state();
    found(&mut app, "lantern", 0);
    app.nothing_said();
    other.nothing_said();
    // What the *Songs* page searched stays, also for an app that comes later.
    let later = daemon.app().state();
    assert_eq!(later["search"], "harbour");
    assert_eq!(later["found"], searched["found"]);
    // The other way round too: a search of the page does not change what the field gets.
    other.after(json!({"cmd": "search", "text": "zzz"}));
    app.state();
    assert_eq!(found(&mut app, "lantern", 0)["total"], 3);
}

#[test]
fn svc_16_finding_a_song_to_add_changes_nothing_on_the_screens() {
    let daemon = Daemon::start(&with(3));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    app.until(Duration::from_secs(1), |s| s["output"]["on"] == true);
    app.after(json!({"cmd": "go"}));
    output.follow();
    app.until(Duration::from_secs(1), |s| {
        s["output"] == json!({"on": true, "ready": true})
    });
    let refused = app.after(json!({"cmd": "look", "look": "nowhere"}));
    for text in ["lan", "zzz", ""] {
        found(&mut app, text, 0);
    }
    app.nothing_said();
    output.silent(Duration::from_millis(300));
    assert_eq!(
        daemon.app().state()["messages"],
        refused["messages"],
        "the line of a refused command stays"
    );
}

#[test]
fn svc_02_a_malformed_ask_is_a_fault_of_the_app() {
    let daemon = Daemon::start(&with(0));
    let mut app = daemon.app();
    app.state();
    for wrong in [
        json!({"cmd": "find_songs"}),
        json!({"cmd": "find_songs", "text": "a", "from": -1}),
    ] {
        app.send(wrong);
        assert!(!app.error().is_empty());
    }
}

/// The answer does not carry the library: as small with a thousand songs as with fifty. The time itself is SNG-04's,
/// measured on the search in the core's tests and over the socket in the hand check.
#[test]
fn sng_04_an_answer_is_small_whatever_the_library() {
    let daemon = Daemon::start(&with(1000));
    let mut app = daemon.app();
    app.until(Duration::from_secs(20), |_| true);
    for text in ["l", "lantern", "even light", ""] {
        let answer = found(&mut app, text, 0);
        assert!(answer.to_string().len() < 5_000, "{text:?}");
    }
}
