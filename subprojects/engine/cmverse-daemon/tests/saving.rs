//! The service and the live state are saved and found again after a power cut (ENG-08), on the real program.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{changed, fixture, folder, lines, on, App, Daemon};
use serde_json::{json, Value};

fn saved(data: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(data.join("live.json")).ok()?).ok()
}

/// Waits until `slide` is the saved place: ENG-08 gives it a second.
fn saved_at(daemon: &Daemon, data: &Path, slide: &Value) {
    saved_within_a_second(daemon, data, slide, Instant::now());
}

/// Waits until `slide` is the saved place, a second at most from `start`. Too late, it says what the daemon says.
fn saved_within_a_second(daemon: &Daemon, data: &Path, slide: &Value, start: Instant) {
    while saved(data).is_none_or(|s| s["air"]["live"]["slide"] != *slide) {
        if start.elapsed() >= Duration::from_secs(1) {
            let state = daemon.app().state();
            panic!(
                "not saved in time: {:?}; the daemon says {:?}",
                saved(data),
                lines(&state)
            );
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A daemon whose service went to `index` of the song before the power was cut.
fn cut_at(data: &Path, index: usize) -> Value {
    let daemon = Daemon::start_in(data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    let state = app.after(json!({"cmd": "slide", "item": "song1", "index": index}));
    saved_at(&daemon, data, &state["live"]);
    state
}

fn song(app: &mut App, index: usize) -> Value {
    app.after(json!({"cmd": "slide", "item": "song1", "index": index}))
}

#[test]
fn eng_08_after_a_power_cut_the_service_is_where_it_was_and_black_until_go() {
    let data = folder();
    let before = cut_at(&data, 1);
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    let state = app.state();
    for same in ["service", "live", "next", "why", "messages"] {
        assert_eq!(state[same], before[same], "{same}");
    }
    assert_eq!(state["black"], true);
    assert_eq!(
        state["screens"],
        json!({"room": {"slide": null}, "stream": {"slide": null}})
    );
    // A command that is refused shows nothing.
    let state = app.after(json!({"cmd": "part", "part": "T"}));
    assert_eq!(state["black"], true);
    assert_eq!(state["screens"]["room"]["slide"], Value::Null);

    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(state["black"], false);
    assert_eq!(on(&state, "room"), "The harbour is waking in silence");
    assert_eq!(on(&state, "stream"), "The harbour is waking in silence");
}

#[test]
fn eng_08_every_change_is_saved_within_a_second_and_only_whole() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    for n in 0..30 {
        let state = song(&mut app, n % 4);
        if n == 0 {
            saved_at(&daemon, &data, &state["live"]);
        }
        // What is there is a whole file at any moment, the one before or a newer one.
        assert!(saved(&data).is_some(), "half a file");
    }
    // A place that was not live before, so no older file can be taken for it.
    let state = app.after(json!({"cmd": "part", "part": "B"}));
    saved_at(&daemon, &data, &state["live"]);
    assert!(!data.join("live.json.tmp").exists());
}

/// A write the disk refuses for a moment (another program holding the file, as on Windows) is tried again soon,
/// so the change is saved within the second all the same (FIX-11).
/// FIX-53: refused for most of the second, as by a program that holds the file a while, it is saved within the second.
#[test]
fn eng_08_a_write_refused_for_most_of_a_second_is_saved_within_it_all_the_same() {
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    let state = song(&mut app, 1);
    saved_at(&daemon, &data, &state["live"]);
    // A folder where the new file is first written: the write fails until it is gone.
    let blocker = data.join("live.json.tmp");
    std::fs::create_dir_all(&blocker).unwrap();
    let start = Instant::now();
    app.send(json!({"cmd": "slide", "item": "song1", "index": 2}));
    let state = app.until(Duration::from_secs(1), |s| {
        lines(s).iter().any(|l| l.contains("cannot be saved"))
    });
    std::thread::sleep(Duration::from_millis(600).saturating_sub(start.elapsed()));
    std::fs::remove_dir_all(&blocker).unwrap();
    saved_within_a_second(&daemon, &data, &state["live"], start);
}

/// FIX-53: on Windows a file that another program holds without letting it be deleted, as a backup or a sync may, cannot
/// be replaced; once it lets go, the change is saved within the second all the same.
#[cfg(windows)]
#[test]
fn eng_08_a_file_held_by_another_program_is_saved_within_a_second_once_it_lets_go() {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 1;
    let data = folder();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    let state = song(&mut app, 1);
    saved_at(&daemon, &data, &state["live"]);
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(data.join("live.json"))
        .unwrap();
    let start = Instant::now();
    app.send(json!({"cmd": "slide", "item": "song1", "index": 2}));
    let state = app.until(Duration::from_secs(1), |s| {
        lines(s).iter().any(|l| l.contains("cannot be saved"))
    });
    std::thread::sleep(Duration::from_millis(600).saturating_sub(start.elapsed()));
    drop(held);
    saved_within_a_second(&daemon, &data, &state["live"], start);
}

/// The file is what the daemon wrote before a layout had type (VSA-02a): an update may not lose the service.
#[test]
fn eng_08_a_file_from_before_the_type_still_opens() {
    let data = folder();
    std::fs::create_dir_all(&data).unwrap();
    let old = include_str!("live-without-type.json");
    std::fs::write(data.join("live.json"), old).unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    let state = app.state();
    assert_eq!(state["messages"], json!([]));
    assert_eq!(
        state["live"],
        json!({"item": "song1", "index": 1, "aside": null})
    );
    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(on(&state, "room"), "The harbour is waking in silence");
}

#[test]
fn eng_08_what_was_saved_needs_no_file() {
    // The library comes from the file until VSA-04, so the song is gone; the service and the place are not.
    let data = folder();
    cut_at(&data, 1);
    let daemon = Daemon::start_in(&data, None);
    let state = daemon.app().state();
    assert_eq!(state["service"]["name"], "Sunday");
    assert_eq!(state["live"]["item"], "song1");
    assert_eq!(state["black"], true);
}

#[test]
fn eng_08_a_file_with_another_service_opens_that_one() {
    let data = folder();
    cut_at(&data, 1);
    let other = changed("other.json", |f| f["service"]["id"] = json!("evening"));
    let daemon = Daemon::start_in(&data, Some(&other));
    let state = daemon.app().state();
    assert_eq!(state["service"]["id"], "evening");
    assert_eq!(state["live"], Value::Null);
    assert_eq!(state["black"], false);
}

#[test]
fn eng_08_a_damaged_file_never_stops_the_daemon() {
    let data = folder();
    cut_at(&data, 1);
    let whole = std::fs::read(data.join("live.json")).unwrap();
    let mut nowhere: Value = serde_json::from_slice(&whole).unwrap();
    nowhere["air"]["live"]["slide"]["index"] = json!(99);
    for bad in [
        whole[..whole.len() / 2].to_vec(),
        Vec::new(),
        vec![0; whole.len()],
        b"{}".to_vec(),
        nowhere.to_string().into_bytes(),
    ] {
        let data = folder();
        std::fs::write(data.join("live.json"), &bad).unwrap();
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        let mut app = daemon.app();
        let state = app.state();
        let [line] = lines(&state)[..] else {
            panic!("one line: {state}")
        };
        assert!(line.contains("damaged"), "{line}");
        assert_eq!(state["service"]["id"], "sunday");
        assert_eq!(state["live"], Value::Null);
        // It is kept for who wants to look, and saving goes on.
        assert_eq!(std::fs::read(data.join("live.json.damaged")).unwrap(), bad);
        let state = song(&mut app, 0);
        saved_at(&daemon, &data, &state["live"]);
    }
}

#[test]
fn eng_08_a_half_written_new_file_leaves_the_last_whole_one() {
    let data = folder();
    let before = cut_at(&data, 2);
    std::fs::write(data.join("live.json.tmp"), "{\"service\": {\"id").unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let state = daemon.app().state();
    assert_eq!(state["live"], before["live"]);
    assert!(lines(&state).is_empty());
}

#[test]
fn eng_08_a_failure_to_save_is_one_line_until_it_is_solved() {
    // The folder cannot be made: a file has its name.
    let data = folder().join("data");
    std::fs::write(&data, "in the way").unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    let name = data.to_str().unwrap();
    let wait = Duration::from_secs(5);
    let state = app.until(wait, |s| !lines(s).is_empty());
    let [line] = lines(&state)[..] else {
        panic!("one line: {state}")
    };
    assert!(line.contains(name), "{line}");
    assert!(!line.contains("os error"), "plain words: {line}");
    assert_eq!(state["saved"], false);
    // The service goes on, and the same failure is not said twice.
    let after = song(&mut app, 0);
    assert_eq!(on(&after, "room").lines().count(), 2);
    assert_eq!(lines(&after), [line]);

    std::fs::remove_file(&data).unwrap();
    let state = app.until(wait, |s| lines(s).is_empty());
    assert_eq!(state["saved"], true);
    assert_eq!(state["live"], after["live"]);
    saved_at(&daemon, &data, &after["live"]);
}

/// The new file is a pipe nobody reads, so whoever opens it waits for ever, as on a dead network disk.
#[cfg(unix)]
#[test]
fn eng_08_a_disk_that_hangs_holds_up_no_command() {
    let data = folder();
    let pipe = std::process::Command::new("mkfifo")
        .arg(data.join("live.json.tmp"))
        .status();
    assert!(pipe.unwrap().success());
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let mut app = daemon.app();
    app.state();
    for n in 0..200 {
        // An answer that takes a second fails in here.
        song(&mut app, n % 4);
    }
    assert!(saved(&data).is_none());
}
