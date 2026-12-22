//! SNG-06 on the real program: the slides of the state are broken with the screens' own text layout (`cmverse-draw`), in
//! the layout *Full text* that CMVERSE begins with: ten lines of 80. The words are made up.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::collections::BTreeMap;

use common::{changed, Daemon};
use serde_json::{json, Value};

const LINES: [&str; 6] = [
    "The morning comes over the quiet water",
    "and every window slowly turns to gold",
    "the harbour wakes, the gulls begin to call",
    "and nobody remembers it was cold",
    "We carry what the night has left behind us",
    "down to the place where all the rivers meet",
];

fn lines(n: usize) -> String {
    let all: Vec<&str> = LINES.iter().cycle().take(n).copied().collect();
    all.join("\n")
}

/// How many lines each slide of the song has, with this text as its only part and this layout for the room.
fn counts(text: &str, layout: Option<Value>) -> Vec<usize> {
    let file = changed("service.json", |file| {
        let song = &mut file["library"]["songs"]["morning"];
        song["parts"] = json!([{"label": "V1", "text": text}]);
        song["arrangements"] = json!({});
        file["library"]["looks"]["service"]["screens"]["room"] = json!("full-text");
        if let Some(layout) = layout {
            file["library"]["layouts"]["full-text"] = layout;
        }
    });
    let daemon = Daemon::start(&file);
    let state = daemon.app().state();
    let slides = state["service"]["items"][2]["slides"].as_array().unwrap();
    let texts: Vec<&str> = slides.iter().map(|s| s["text"].as_str().unwrap()).collect();
    texts.iter().map(|t| t.lines().count()).collect()
}

#[test]
fn sng_06_a_part_breaks_by_what_the_layout_holds() {
    assert_eq!(counts(&lines(10), None), [10]);
    assert_eq!(counts(&lines(11), None), [6, 5]);
    assert_eq!(counts(&lines(21), None), [7, 7, 7]);
    let marked = format!("{}\n/\n{}\n\n{}", lines(4), lines(8), lines(2));
    assert_eq!(counts(&marked, None), [4, 8, 2]);
}

/// A lower third as the leading screen: 220 high, its type 56, so three lines; none under the smallest size.
#[test]
fn sng_06_a_line_that_wraps_counts_where_the_text_would_get_too_small() {
    let low = |smallest: u32| {
        Some(
            json!({"id": "full-text", "name": "Low", "width": 1920, "height": 1080, "boxes": [
            {"x": 96, "y": 800, "w": 864, "h": 220, "content": "slide", "style": {"size": 56, "smallest": smallest}}]}),
        )
    };
    // Half as wide as the lines at 56: each takes two rows, and three lines take six.
    assert_eq!(counts(&lines(3), low(0)), [3]);
    assert_eq!(counts(&lines(4), low(0)), [2, 2]);
    assert_eq!(counts(&lines(3), low(50)), [1, 1, 1]);
}

#[test]
fn sng_06_the_breaks_are_no_edit_of_the_library() {
    let file = changed("service.json", |file| {
        let parts = json!([{"label": "V1", "text": lines(25)}]);
        file["library"]["songs"]["morning"]["parts"] = parts;
    });
    let data = common::folder();
    let daemon = Daemon::start_in(&data, Some(&file));
    let mut app = daemon.app();
    let state = app.state();
    assert!(
        state["service"]["items"][2]["slides"]
            .as_array()
            .unwrap()
            .len()
            > 1
    );
    app.after(json!({"cmd": "go"}));
    drop(daemon);
    // By name: a file may be in both folders for a moment.
    let edits = || {
        let mut all = BTreeMap::new();
        for folder in ["Outbox", "Library/Edits"] {
            let Ok(files) = std::fs::read_dir(data.join(folder)) else {
                continue;
            };
            for file in files.map(|f| f.unwrap()) {
                // Half written when the daemon was killed: no edit yet, the whole one is still in the outbox.
                if file.path().extension().is_some_and(|e| e == "tmp") {
                    continue;
                }
                let text = std::fs::read_to_string(file.path()).unwrap();
                all.insert(file.file_name(), text);
            }
        }
        all.into_values().collect::<Vec<String>>()
    };
    let made = edits();
    assert!(!made.is_empty());
    assert!(
        made.iter().all(|e| !e.contains("breaks")),
        "breaks in an edit"
    );
    // Started again, with the breaks measured anew: nothing changed, so no edit.
    let n = made.iter().filter(|e| e.contains("\"song\"")).count();
    drop(Daemon::start_in(&data, None).app().state());
    assert_eq!(edits().iter().filter(|e| e.contains("\"song\"")).count(), n);
}

/// LIV-09: a layout saved while a song is live breaks it anew. The screens keep their slide, the state says where it is
/// in the new slides, and says so in words when it is not there any more.
#[test]
fn liv_09_a_new_break_of_what_is_live_waits_and_the_state_gives_the_place() {
    let file = changed("service.json", |file| {
        let song = &mut file["library"]["songs"]["morning"];
        song["parts"] = json!([{"label": "V1", "text": lines(8)}, {"label": "C", "text": "Sing"}]);
        song["arrangements"] = json!({});
    });
    let daemon = Daemon::start(&file);
    let mut app = daemon.app();
    let first = app.state();
    let mut full = first["layouts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == "full")
        .unwrap()
        .clone();
    let texts = |state: &Value| -> Vec<usize> {
        let slides = state["service"]["items"][2]["slides"].as_array().unwrap();
        slides
            .iter()
            .map(|s| s["text"].as_str().unwrap().lines().count())
            .collect()
    };
    let on = |state: &Value| state["screens"]["room"]["slide"]["boxes"][0]["text"].clone();
    assert_eq!(texts(&first), [8, 1]);
    app.after(json!({"cmd": "slide", "item": "song1", "index": 0}));
    app.after(json!({"cmd": "lock", "on": false}));
    // Half as high: the eight lines on screen are now two slides, and all of them were sung.
    full["boxes"][0]["h"] = json!(400);
    let state = app.after(json!({"cmd": "layout", "layout": full}));
    assert_eq!(texts(&state), [4, 4, 1]);
    assert_eq!(on(&state), json!(lines(8)));
    assert_eq!(
        state["live"],
        json!({"item": "song1", "index": 1, "aside": null})
    );
    assert_eq!(state["next"]["index"], 2);
    assert_eq!(state["messages"], json!([]));
    // The first half on, and the halves become one slide again.
    let state = app.after(json!({"cmd": "slide", "item": "song1", "index": 0}));
    let half = on(&state);
    full["boxes"][0]["h"] = json!(800);
    let state = app.after(json!({"cmd": "layout", "layout": full}));
    assert_eq!(texts(&state), [8, 1]);
    assert_eq!(on(&state), half);
    assert_eq!(
        state["live"],
        json!({"item": "song1", "index": 0, "aside": null, "gone": true})
    );
    assert_eq!(state["next"]["index"], 0);
    let line = "The slide that is on is not in “Morning Over Water” any more: the screens keep it until the next one.";
    assert_eq!(state["messages"], json!([{"text": line}]));
    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(on(&state), json!(lines(8)));
    assert_eq!(
        state["live"],
        json!({"item": "song1", "index": 0, "aside": null})
    );
    assert_eq!(state["messages"], json!([]));
}

/// LIV-02: a part beside the arrangement in two slides; `piece` says which one is on and which one comes.
#[test]
fn liv_02_the_state_says_which_slide_of_a_part_beside_the_arrangement_is_on() {
    let file = changed("service.json", |file| {
        file["library"]["songs"]["morning"]["parts"][3]["text"] = json!("Hold on\n\nhold on");
    });
    let daemon = Daemon::start(&file);
    let mut app = daemon.app();
    app.state();
    app.after(json!({"cmd": "slide", "item": "song1", "index": 1}));
    let state = app.after(json!({"cmd": "part", "part": "B"}));
    assert_eq!(
        state["live"],
        json!({"item": "song1", "index": 1, "aside": "B"})
    );
    assert_eq!(
        state["next"],
        json!({"item": "song1", "index": 1, "aside": "B", "piece": 1})
    );
    let state = app.after(json!({"cmd": "back"}));
    assert_eq!(
        state["live"],
        json!({"item": "song1", "index": 1, "aside": null})
    );
}
