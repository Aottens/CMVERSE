//! The song editor on the real program (SNG-05, 01, 07; LIV-09): `open_song`, `break_song` and `song`. A song being
//! typed changes nothing but the answer to its own app; a saved one counts everywhere, and what is on waits.
//! The words are made up.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{changed, fixture, folder, library, lines, on, App, Daemon, DISK};
use serde_json::{json, Value};

const LINES: [&str; 6] = [
    "The morning comes over the quiet water",
    "and every window slowly turns to gold",
    "the harbour wakes, the gulls begin to call",
    "and nobody remembers it was cold",
    "We carry what the night has left behind us",
    "down to the place where all the rivers meet",
];

fn some(n: usize) -> String {
    let all: Vec<&str> = LINES.iter().cycle().take(n).copied().collect();
    all.join("\n")
}

/// The song of the fixture as the editor gets it.
fn opened(app: &mut App) -> Value {
    app.send(json!({"cmd": "open_song", "song": "morning"}));
    answer(app, "song")["song"].clone()
}

fn answer(app: &mut App, kind: &str) -> Value {
    let message = app.next();
    assert_eq!(message["type"], kind, "{message}");
    message
}

/// The slides of a broken song as (label, text).
fn slides(broken: &Value) -> Vec<(&str, &str)> {
    let all = broken["slides"].as_array().unwrap();
    all.iter()
        .map(|s| (s["label"].as_str().unwrap(), s["text"].as_str().unwrap()))
        .collect()
}

fn broken(app: &mut App, song: &Value) -> Value {
    app.send(json!({"cmd": "break_song", "song": song}));
    answer(app, "broken")
}

/// Saves the song: the answer to its app and then the state.
fn saved(app: &mut App, song: &Value) -> Value {
    app.send(json!({"cmd": "song", "song": song}));
    assert_eq!(answer(app, "song")["song"]["id"], song["id"]);
    app.state()
}

/// The names of the edits of songs, in the outbox or the folder.
fn song_edits(data: &Path) -> std::collections::BTreeSet<std::ffi::OsString> {
    let mut all = std::collections::BTreeSet::new();
    for folder in ["Outbox", "Library/Edits"] {
        let Ok(files) = std::fs::read_dir(data.join(folder)) else {
            continue;
        };
        for file in files.flatten() {
            let text = std::fs::read_to_string(file.path()).unwrap_or_default();
            if file.path().extension().is_none_or(|e| e != "tmp") && text.contains("\"song\"") {
                all.insert(file.file_name());
            }
        }
    }
    all
}

#[test]
fn sng_05_an_opened_song_comes_whole_to_its_own_app_alone() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut other) = (daemon.app(), daemon.app());
    app.state();
    other.state();
    let song = opened(&mut app);
    assert_eq!(
        (&song["id"], &song["title"], &song["key"]),
        (&json!("morning"), &json!("Morning Over Water"), &json!("G"))
    );
    assert_eq!(
        song["text"],
        "[Verse 1]\nThe morning comes over the water\nand every window is gold\n\n[Chorus]\nSing, for the night is behind us\n\n\
         [Verse 2]\nThe harbour is waking in silence\n\n[Bridge]\nHold on, hold on"
    );
    assert_eq!(song["arrangements"], json!({"Standard": "V1 C V2 C"}));
    assert!(song.get("parts").is_none(), "{song}");
    other.nothing_said();
    app.nothing_said();
    app.send(json!({"cmd": "open_song", "song": "nowhere"}));
    assert!(!app.error().is_empty());
}

#[test]
fn sng_05_a_song_being_typed_comes_back_as_the_leading_screen_breaks_it() {
    let daemon = Daemon::start(&changed("service.json", |file| {
        file["library"]["looks"]["service"]["screens"]["room"] = json!("full-text");
    }));
    let (mut app, mut other) = (daemon.app(), daemon.app());
    app.state();
    other.state();
    let mut song = opened(&mut app);
    // Ten lines fit the room's layout: eleven are two slides (SNG-06). The user's own mark breaks too, chords go out.
    song["text"] = json!(format!(
        "V1:\n{}\n\n[Refrein]\nOne [G]line\n\nand an[Am]other\n\n[Verse 3]",
        some(11)
    ));
    let answer = broken(&mut app, &song);
    assert_eq!(answer["song"], "morning");
    let expected: Vec<(&str, String)> = vec![
        ("V1", some(6)),
        (
            "V1",
            some(12)
                .lines()
                .skip(6)
                .take(5)
                .collect::<Vec<_>>()
                .join("\n"),
        ),
        ("C", "One line".into()),
        ("C", "and another".into()),
        ("V3", String::new()),
    ];
    let expected: Vec<(&str, &str)> = expected.iter().map(|(l, t)| (*l, t.as_str())).collect();
    assert_eq!(slides(&answer), expected, "in the order of the text");
    assert_eq!(answer["refused"], Value::Null);
    other.nothing_said();
    app.nothing_said();
}

/// SNG-01: what *Save* would refuse is said while typing, in the words of the refusal.
#[test]
fn sng_01_a_typed_song_without_a_title_says_why_it_cannot_be_saved() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let mut song = opened(&mut app);
    song["title"] = json!(" ");
    let answer = broken(&mut app, &song);
    assert_eq!(answer["refused"], "A song needs a title.");
    assert_eq!(
        slides(&answer).len(),
        4,
        "the slides are there all the same"
    );
    // Refused all the same when it is sent: a line for the operator, no `song`, nothing saved.
    let state = app.after(json!({"cmd": "song", "song": song}));
    assert_eq!(lines(&state), ["A song needs a title."]);
    assert_eq!(state["songs"][0]["title"], "Morning Over Water");
    song["title"] = json!("Morning");
    let state = saved(&mut app, &song);
    assert!(lines(&state).is_empty(), "{state}");
}

#[test]
fn eng_02_typing_a_song_changes_no_screen_no_state_and_no_library() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    app.until(Duration::from_secs(1), |s| s["output"]["ready"] == true);
    let live = app.after(json!({"cmd": "slide", "item": "song1", "index": 0}));
    assert_eq!(live["locked"], true);
    output.follow();
    let live = app.until(Duration::from_secs(1), |s| {
        s["output"] == json!({"on": true, "ready": true})
    });
    let mut song = opened(&mut app);
    for n in 1..6 {
        song["text"] = json!(some(n));
        broken(&mut app, &song);
    }
    app.nothing_said();
    output.silent(Duration::from_millis(300));
    assert_eq!(daemon.app().state(), live);
    assert_eq!(
        opened(&mut app)["text"],
        library_text(),
        "not in the library"
    );
}

fn library_text() -> Value {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    opened(&mut app)["text"].clone()
}

/// The engine's part of SNG-05's 100 ms, for a long song: what the app asks at every key. The best of the tries: a machine
/// that stalls for a moment is slow once.
#[test]
fn sng_05_the_slides_of_a_long_song_come_within_100_ms_of_the_text() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let mut song = opened(&mut app);
    let text: Vec<String> = (1..8)
        .map(|n| format!("[Verse {n}]\n{}", some(12)))
        .collect();
    let mut best = Duration::MAX;
    for n in 0..20 {
        song["text"] = json!(format!("{} {n}", text.join("\n\n")));
        let start = Instant::now();
        assert!(slides(&broken(&mut app, &song)).len() >= 7);
        best = best.min(start.elapsed());
    }
    println!("84 lines: {best:?}");
    assert!(best < Duration::from_millis(100), "{best:?}");
}

#[test]
fn sng_05_a_saved_song_is_one_edit_and_is_in_the_library() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let (mut app, mut other) = (daemon.app(), daemon.app());
    app.state();
    other.state();
    let start = Instant::now();
    while song_edits(&data).is_empty() {
        assert!(start.elapsed() < DISK, "the first edits");
        std::thread::sleep(Duration::from_millis(5));
    }
    let before = song_edits(&data);
    let mut song = opened(&mut app);
    song["title"] = json!("Evening Over Water");
    song["authors"] = json!(["A. Maker"]);
    song["tempo"] = json!(80);
    song["text"] = json!("[Verse 1]\nThe evening\n\n[Chorus]\nSing");
    let state = saved(&mut app, &song);
    assert_eq!(state["songs"][0]["title"], "Evening Over Water");
    assert_eq!(
        other.state()["songs"],
        state["songs"],
        "every app hears of it"
    );
    let row = || library(&data).map(|l| l["songs"]["morning"].clone());
    let start = Instant::now();
    while row().is_none_or(|s| s["title"] != "Evening Over Water") {
        assert!(start.elapsed() < DISK, "{:?}", row());
        std::thread::sleep(Duration::from_millis(5));
    }
    let kept = row().unwrap();
    assert_eq!(
        (&kept["authors"], &kept["tempo"]),
        (&json!(["A. Maker"]), &json!(80))
    );
    assert_eq!(kept["parts"].as_array().unwrap().len(), 2);
    let after = song_edits(&data);
    assert_eq!(after.difference(&before).count(), 1, "{after:?}");
}

/// SNG-07: every item that points at the song has the new text, also with something else live.
#[test]
fn sng_07_a_saved_song_counts_in_every_item_of_the_service() {
    let daemon = Daemon::start(&changed("service.json", |file| {
        let items = file["service"]["items"].as_array_mut().unwrap();
        items.push(json!({"id": "again", "kind": "song", "song": "morning"}));
    }));
    let mut app = daemon.app();
    app.state();
    let mut song = opened(&mut app);
    song["text"] = json!("[Verse 1]\nNew words\n\n[Chorus]\nSing");
    let state = saved(&mut app, &song);
    for item in [2, 3] {
        assert_eq!(
            state["service"]["items"][item]["slides"],
            json!([{"label": "V1", "text": "New words"}, {"label": "C", "text": "Sing"}, {"label": "C", "text": "Sing"}])
        );
    }
}

/// LIV-09: a saved edit of the live song waits. The room keeps its slide, the place moves along, Go takes the new text.
#[test]
fn liv_09_a_saved_edit_of_the_live_song_waits_and_go_takes_the_new_text() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    app.until(Duration::from_secs(1), |s| s["output"]["ready"] == true);
    app.after(json!({"cmd": "slide", "item": "song1", "index": 1}));
    let scenes = output.scenes();
    let now = scenes["screens"]["room"]["now"].clone();
    output.take(&scenes);
    output.say();
    app.until(Duration::from_secs(1), |s| {
        s["output"] == json!({"on": true, "ready": true})
    });
    let mut song = opened(&mut app);
    // The verse before the live chorus is two slides now, and the verse after it has other words.
    song["text"] = json!(
        "[Verse 1]\nThe morning comes over the water\n\nand every window is gold\n\n[Chorus]\nSing, for the night is behind us\n\n[Verse 2]\nThe harbour is awake"
    );
    let state = saved(&mut app, &song);
    assert_eq!(on(&state, "room"), "Sing, for the night is behind us");
    assert_eq!(
        state["live"],
        json!({"item": "song1", "index": 2, "aside": null})
    );
    assert_eq!(state["next"]["index"], 3);
    assert_eq!(state["messages"], json!([]));
    assert_eq!(
        output.scenes()["screens"]["room"]["now"],
        now,
        "the room is told nothing new"
    );
    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(on(&state, "room"), "The harbour is awake");

    // The live slide itself taken out: the room keeps it, the line says so and Go goes on.
    song["text"] = json!(
        "[Verse 1]\nThe morning comes over the water\n\n[Chorus]\nSing, for the night is behind us"
    );
    let state = saved(&mut app, &song);
    assert_eq!(on(&state, "room"), "The harbour is awake");
    assert_eq!(state["live"]["gone"], true);
    assert_eq!(lines(&state).len(), 1);
    // A second Go within 150 ms of the first is ignored (LIV-05).
    std::thread::sleep(Duration::from_millis(200));
    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(on(&state, "room"), "Sing, for the night is behind us");
    assert_eq!(state["messages"], json!([]));
}

#[test]
fn sng_05_a_malformed_song_is_a_fault_of_the_app() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    for cmd in ["song", "break_song"] {
        app.send(json!({"cmd": cmd, "song": {"id": "morning", "title": "No text"}}));
        assert!(!app.error().is_empty(), "{cmd}");
    }
}

/// SNG-03: what is wrong with each arrangement is named while typing, and stops nothing.
#[test]
fn sng_03_an_unknown_label_and_a_part_never_sung_are_named_and_saved_all_the_same() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let mut song = opened(&mut app);
    let answer = broken(&mut app, &song);
    assert_eq!(
        answer["labels"],
        json!(["V1", "C", "V2", "B"]),
        "in the order of the text"
    );
    let never = |label: &str, name: &str| json!({"text": format!("{label} is not sung in this arrangement."), "arrangement": name});
    assert_eq!(answer["notes"], json!([never("B", "Standard")]));
    song["arrangements"] = json!({"Standard": "V1 C V9 V2 B", "Short": "V1 what C C", "Whole": ""});
    let answer = broken(&mut app, &song);
    assert_eq!(
        answer["notes"],
        json!([
            {"text": "“what” is not a part of a song: a letter and a number, such as V2.", "arrangement": "Short"},
            never("V2", "Short"),
            never("B", "Short"),
            {"text": "This song has no V9.", "arrangement": "Standard"}
        ])
    );
    assert_eq!(answer["refused"], Value::Null);
    let state = saved(&mut app, &song);
    assert!(lines(&state).is_empty(), "{state}");
    let labels: Vec<&Value> = state["service"]["items"][2]["slides"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| &s["label"])
        .collect();
    assert_eq!(labels, ["V1", "C", "V2", "B"], "Go passes V9 by");
    assert_eq!(
        opened(&mut app)["arrangements"],
        song["arrangements"],
        "every line as it was typed"
    );
}

/// FIX-107: a part that comes twice is one part to drag, and two places in the order of the text.
#[test]
fn sng_03_a_part_that_comes_twice_is_twice_in_the_order_of_the_text() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let mut song = opened(&mut app);
    song["text"] = json!(
        "[Verse 1]\nThe morning\n\n[Chorus]\nSing\n\n[Verse 2]\nThe harbour\n\n[Refrein]\nSing"
    );
    let answer = broken(&mut app, &song);
    assert_eq!(answer["labels"], json!(["V1", "C", "V2"]));
    assert_eq!(answer["order"], json!(["V1", "C", "V2", "C"]));
}

/// FIX-110: a line that sings the first chorus twice says so; it is the line that a chip on an empty order writes. It is saved all the
/// same and no label changes.
#[test]
fn sng_03_a_second_chorus_with_other_words_is_named_as_soon_as_the_order_has_a_line() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let mut song = opened(&mut app);
    song["text"] = json!(
        "[Verse 1]\nThe morning\n\n[Chorus]\nSing\n\n[Verse 2]\nThe harbour\n\n[Chorus]\nSing again"
    );
    song["arrangements"] = json!({"Standard": ""});
    let answer = broken(&mut app, &song);
    assert_eq!(answer["notes"], json!([]), "an empty order sings both");
    song["arrangements"] = json!({"Standard": "V1 C V2 C V1"});
    let answer = broken(&mut app, &song);
    assert_eq!(
        answer["notes"],
        json!([{"text": "A later C with other words is not sung: give it its own label, such as Chorus 2, sung with C2.",
            "arrangement": "Standard"}])
    );
    assert_eq!(answer["refused"], Value::Null);
    assert!(lines(&saved(&mut app, &song)).is_empty());
    let again = opened(&mut app);
    assert_eq!(again["text"], song["text"], "nothing is renamed");
    assert_eq!(again["arrangements"], song["arrangements"]);
}

/// SNG-02: a language is typed beside the song's text. Its lines go with the slides as the engine pairs them, and a label
/// that the song lacks is named and stops nothing.
#[test]
fn sng_02_a_language_being_typed_goes_with_the_slides_and_names_a_label_the_song_lacks() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let mut song = opened(&mut app);
    let answer = broken(&mut app, &song);
    assert_eq!(
        answer["headings"], "[Verse 1]\n\n[Chorus]\n\n[Verse 2]\n\n[Bridge]",
        "what a new language begins with"
    );
    assert!(answer["slides"][0].get("translations").is_none());
    song["text"] = json!("[Verse 1]\nThe morning\n\nover the water\n\n[Chorus]\nSing");
    song["translations"] = json!({
        "Dutch": "[Couplet 1]\nDe [G]morgen\n\nover het water\n\n[Verse 3]\nWeg",
        "Frisian": "[Chorus]\nSjong"
    });
    let answer = broken(&mut app, &song);
    assert_eq!(
        answer["slides"],
        json!([
            {"label": "V1", "text": "The morning", "translations": {"Dutch": "De morgen"}},
            {"label": "V1", "text": "over the water", "translations": {"Dutch": "over het water"}},
            {"label": "C", "text": "Sing", "translations": {"Frisian": "Sjong"}}
        ])
    );
    let notes: Vec<&Value> = answer["notes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n.get("language").is_some())
        .collect();
    assert_eq!(
        notes,
        [
            &json!({"text": "V3 in Dutch has no part in this song: it is kept, and no screen shows it.", "language": "Dutch"})
        ]
    );
    assert_eq!(answer["refused"], Value::Null);
    let state = saved(&mut app, &song);
    assert!(lines(&state).is_empty(), "{state}");
    assert_eq!(
        opened(&mut app)["translations"],
        json!({"Dutch": "[Verse 1]\nDe [G]morgen\n\nover het water\n\n[Chorus]\n\n[Verse 3]\nWeg", "Frisian": "[Verse 1]\n\n[Chorus]\nSjong"})
    );
    // One more than the song has is named in other words.
    song["translations"] = json!({"Dutch": "[Verse 1]\nDe morgen\n\n[Verse 1]\nWeg"});
    assert_eq!(
        broken(&mut app, &song)["notes"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()["text"],
        "Some of V1 in Dutch belongs to no V1 of this song: it is kept, and no screen shows it."
    );
    // A language left empty is no language of the song.
    song["translations"] = json!({"Dutch": "[Verse 1]\n\n[Chorus]"});
    app.send(json!({"cmd": "song", "song": song}));
    assert_eq!(app.next()["type"], "song"); // and no state: nothing in it changed
    assert!(opened(&mut app).get("translations").is_none());
}

/// FIX-108: a part renamed keeps its translation with the song under the old label, over a start too: no slide has it, and it
/// is the part's again when the label is back.
#[test]
fn sng_02_a_renamed_parts_translation_is_kept_over_a_start_and_shown_nowhere() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    let mut song = opened(&mut app);
    song["arrangements"] = json!({"Standard": ""});
    song["text"] = json!("[Verse 1]\nThe morning\n\n[Bridge]\nThe harbour");
    song["translations"] = json!({"Dutch": "[Verse 1]\nDe morgen\n\n[Verse 2]\nDe haven"});
    saved(&mut app, &song);
    let start = Instant::now();
    while library(&data).is_none_or(|l| !l["songs"]["morning"].to_string().contains("De haven")) {
        assert!(start.elapsed() < DISK, "kept in the library");
        std::thread::sleep(Duration::from_millis(5));
    }
    drop(app);
    drop(daemon);
    let daemon = Daemon::start_in(&data, None);
    let mut app = daemon.app();
    let state = app.state();
    assert!(!state.to_string().contains("De haven"), "{state}");
    let mut song = opened(&mut app);
    assert_eq!(
        song["translations"]["Dutch"],
        "[Verse 1]\nDe morgen\n\n[Bridge]\n\n[Verse 2]\nDe haven"
    );
    let answer = broken(&mut app, &song);
    assert_eq!(answer["notes"][0]["language"], "Dutch");
    assert!(answer["slides"][1].get("translations").is_none());
    assert_eq!(answer["headings"], "[Verse 1]\n\n[Bridge]");
    song["text"] = json!("[Verse 1]\nThe morning\n\n[Verse 2]\nThe harbour");
    let answer = broken(&mut app, &song);
    assert_eq!(answer["slides"][1]["translations"]["Dutch"], "De haven");
    // Or given the part's new label, with that one's empty line still there: by the song as saved, to look at and to save.
    song["text"] = json!("[Verse 1]\nThe morning\n\n[Bridge]\nThe harbour");
    song["translations"]["Dutch"] = json!("[Verse 1]\nDe morgen\n\n[Bridge]\n\n[Bridge]\nDe haven");
    let answer = broken(&mut app, &song);
    assert_eq!(answer["slides"][1]["translations"]["Dutch"], "De haven");
    app.send(json!({"cmd": "song", "song": song}));
    assert_eq!(app.next()["type"], "song"); // and no state: nothing in it changed
    assert_eq!(
        opened(&mut app)["translations"]["Dutch"],
        "[Verse 1]\nDe morgen\n\n[Bridge]\nDe haven"
    );
}

/// FIX-114: `broken` says what the engine knows of the song, and with that sent along a translation follows its own part, also in
/// a song the library does not have; it is saved so.
#[test]
fn sng_02_what_broken_knows_goes_back_so_that_a_translation_follows_its_part() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    let both = "[Chorus]\nSing for the light\n\n[Chorus]\nThe evening falls";
    let mut song = json!({"id": "new", "title": "Quiet Harbour", "text": both,
        "translations": {"Dutch": "[Chorus]\nZing voor het licht"}});
    let whole = broken(&mut app, &song);
    assert!(whole["known"].is_object(), "{whole}");
    song["known"] = whole["known"].clone();
    song["text"] = json!("[Chorus]\nThe evening falls");
    let left = broken(&mut app, &song);
    assert!(left["slides"][0].get("translations").is_none(), "{left}");
    assert_eq!(left["notes"][0]["language"], "Dutch");
    app.send(json!({"cmd": "song", "song": song}));
    let saved = answer(&mut app, "song")["song"].clone();
    assert_eq!(
        saved["translations"]["Dutch"],
        "[Chorus]\n\n[Chorus]\nZing voor het licht"
    );
    assert!(saved.get("known").is_none());
}

/// SNG-15: a new song is only broken until *Save*; then it is in the library, for every app and after a start, in no service.
#[test]
fn sng_15_a_new_song_is_in_the_library_only_after_save_and_in_no_service() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    let before = app.state();
    let mut song = json!({"id": "song-1", "title": "", "text": some(2)});
    assert_eq!(broken(&mut app, &song)["refused"], "A song needs a title.");
    song["title"] = json!("morning over water");
    let answer = broken(&mut app, &song);
    assert_eq!(answer["refused"], Value::Null);
    assert_eq!(slides(&answer).len(), 1);
    assert_eq!(
        answer["notes"],
        json!([{"text": "The library already has “Morning Over Water”.", "field": "title"}])
    );
    app.nothing_said();
    assert_eq!(daemon.app().state()["songs"], before["songs"]);
    song["title"] = json!("Quiet Harbour");
    song["text"] = json!("");
    assert_eq!(broken(&mut app, &song)["notes"], json!([]));
    let state = saved(&mut app, &song);
    let there = |state: &Value| {
        let all = state["songs"].as_array().unwrap();
        all.iter()
            .any(|s| s["id"] == "song-1" && s["title"] == "Quiet Harbour")
    };
    assert!(there(&state), "{state}");
    assert_eq!(state["service"], before["service"]);
    let start = Instant::now();
    while library(&data).is_none_or(|l| l["songs"]["song-1"]["title"] != "Quiet Harbour") {
        assert!(start.elapsed() < DISK);
        std::thread::sleep(Duration::from_millis(5));
    }
    // Once saved it is a song of the library like any other: its own title is no news.
    assert_eq!(broken(&mut app, &song)["notes"], json!([]));
    drop(app);
    drop(daemon);
    let daemon = Daemon::start_in(&data, None);
    assert!(there(&daemon.app().state()));
}
