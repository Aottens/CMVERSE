//! The daemon's half of the watch between daemon and output, on the real program: a daemon that comes back leaves
//! the picture alone (ENG-06), the output is started again when it stops (ENG-07), and *Quit* stops both for good
//! (ENG-05). With the small fake output of `common` and the fake output program of `examples/fake_output.rs`.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{
    fake_program, fixture, folder, kill, lines, saved_at, shown, shown_until, starts, stopped,
    Daemon, Output,
};
use serde_json::{json, Value};

const RESTARTED: &str = "The output stopped and was started again.";
const KEEPS_STOPPING: &str =
    "The output keeps stopping: it is started again less often, at most every 30 s.";

/// Generous, for what is waited for and has no limit of its own: the machine may be busy.
const LONG: Duration = Duration::from_secs(20);

/// A daemon that came this far in the service, with the fake output following it.
fn live_at(data: &Path, index: usize) -> (Daemon, Output, Value) {
    let daemon = Daemon::start_in(data, Some(&fixture()));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    app.send(json!({"cmd": "slide", "item": "song1", "index": index}));
    output.follow();
    let state = app.until(Duration::from_secs(1), |s| {
        s["live"]["index"] == index && s["output"]["on"] == true
    });
    (daemon, output, state)
}

/// The same output, as it connects again to a daemon that came back: it still shows what it showed.
fn again(daemon: &Daemon, before: &Output, keep: &[&str]) -> Output {
    let mut output = daemon.output();
    output.on = before.on.clone();
    output
        .on
        .retain(|screen, _| keep.contains(&screen.as_str()));
    output.ready = before.ready.clone();
    output
}

/// The ids of what each screen shows now, as the scenes message says.
fn now(scenes: &Value) -> Value {
    let screens = scenes["screens"].as_object().unwrap();
    screens
        .iter()
        .map(|(name, s)| (name.clone(), s["now"]["id"].clone()))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

#[test]
fn eng_06_a_daemon_that_comes_back_leaves_the_picture_that_is_on() {
    // A real output shows one screen and says only that one; a fake one may say all.
    for keep in [&["room", "stream"][..], &["room"]] {
        let data = folder();
        let (first, output, before) = live_at(&data, 1);
        saved_at(&data, &before["live"]);
        let ids = json!(output.on);
        drop(first);

        let second = Daemon::start_in(&data, Some(&fixture()));
        let mut app = second.app();
        // Until the output has spoken, the daemon knows nothing better than ENG-08's black.
        assert_eq!(app.state()["black"], true);
        let mut output = again(&second, &output, keep);
        output.say();
        assert_eq!(now(&output.scenes()), ids, "{keep:?}");
        let state = app.until(Duration::from_secs(1), |s| s["black"] == false);
        for same in ["live", "next", "screens", "messages"] {
            assert_eq!(state[same], before[same], "{same}, {keep:?}");
        }
    }
}

#[test]
fn eng_06_the_go_that_came_after_the_last_save_is_found_again() {
    let data = folder();
    let (first, mut output, before) = live_at(&data, 1);
    saved_at(&data, &before["live"]);
    let saved = std::fs::read(data.join("live.json")).unwrap();
    let mut app = first.app();
    app.state();
    app.send(json!({"cmd": "go"}));
    output.follow();
    let gone = app.until(Duration::from_secs(1), |s| {
        s["live"]["index"] == 2 && s["output"]["on"] == true
    });
    let ids = json!(output.on);
    drop(first);
    // The crash came before the Go was saved.
    std::fs::write(data.join("live.json"), saved).unwrap();

    let second = Daemon::start_in(&data, Some(&fixture()));
    let mut app = second.app();
    app.state();
    let mut output = again(&second, &output, &["room"]);
    output.say();
    assert_eq!(now(&output.scenes()), ids);
    let state = app.until(Duration::from_secs(1), |s| s["black"] == false);
    for same in ["live", "next", "screens"] {
        assert_eq!(state[same], gone[same], "{same}");
    }
}

#[test]
fn eng_06_a_picture_that_is_not_the_saved_one_makes_the_screens_black() {
    // Neither what was saved nor the Go after it: the daemon cannot know what is on, so ENG-08 holds.
    let data = folder();
    let (first, output, before) = live_at(&data, 1);
    saved_at(&data, &before["live"]);
    drop(first);
    let second = Daemon::start_in(&data, Some(&fixture()));
    let mut app = second.app();
    app.state();
    let mut output = again(&second, &output, &["room"]);
    output.on.insert("room".into(), "something else".into());
    output.say();
    let scenes = output.scenes();
    assert_eq!(
        scenes["screens"]["room"]["now"]["scene"],
        json!({"slide": null})
    );
    assert_eq!(second.app().state()["black"], true);
}

/// A daemon that watches the fake output program, which writes what it shows in `file`.
fn watching(port: u16, data: &Path, file: &Path, more: &[&str]) -> Daemon {
    let log = std::fs::File::create(log(file)).unwrap();
    let program = fake_program();
    let mut args: Vec<&OsStr> = vec![
        OsStr::new("--output"),
        program.as_os_str(),
        OsStr::new("--output-arg"),
        OsStr::new("--memory"),
        OsStr::new("--output-arg"),
        file.as_os_str(),
    ];
    for arg in more {
        args.extend([OsStr::new("--output-arg"), OsStr::new(arg)]);
    }
    Daemon::run_into(port, data, Some(&fixture()), &args, log.into())
}

/// What the daemon of `watching` says.
fn log(file: &Path) -> PathBuf {
    file.with_extension("log")
}

fn picture() -> (PathBuf, PathBuf) {
    let dir = folder();
    (dir.join("data"), dir.join("picture.json"))
}

#[test]
fn eng_07_the_daemon_starts_the_output_and_again_when_it_stops() {
    let (data, file) = picture();
    let daemon = watching(0, &data, &file, &[]);
    let mut app = daemon.app();
    app.state();
    app.until(Duration::from_secs(5), |s| s["output"]["on"] == true);
    app.send(json!({"cmd": "go"}));
    app.until(Duration::from_secs(1), |s| {
        s["live"].is_object() && s["output"]["on"] == true
    });
    let first = shown_until(&file, Duration::from_secs(1), |s| {
        s["on"].as_object().is_some_and(|on| on.len() == 2)
    });
    assert!(lines(&daemon.app().state()).is_empty());

    kill(first["pid"].as_u64().unwrap() as u32);
    let since = Instant::now();
    let back = shown_until(&file, Duration::from_secs(3), |s| {
        s["pid"] != first["pid"] && s["on"] == first["on"]
    });
    assert!(since.elapsed() < Duration::from_secs(3), "{back}");
    // The app says once what happened, until the operator goes on.
    app.until(Duration::from_secs(1), |s| {
        lines(s) == [RESTARTED] && s["output"]["on"] == true
    });
    // An edit is no live command (SVC-03): the line stays.
    let item = json!({"id": "x", "kind": "heading", "title": "X"});
    let edited = app.after(json!({"cmd": "add", "item": item, "after": null}));
    assert_eq!(edited["service"]["items"][0]["id"], "x");
    assert_eq!(lines(&edited), [RESTARTED]);
    std::thread::sleep(Duration::from_millis(160)); // LIV-05
    app.send(json!({"cmd": "go"}));
    app.until(Duration::from_secs(1), |s| lines(s).is_empty());
    assert_eq!(starts(&file).len(), 2);
}

#[test]
fn eng_06_a_daemon_that_comes_back_finds_its_output_and_starts_no_second_one() {
    let (data, file) = picture();
    let first = watching(0, &data, &file, &[]);
    let port = first.addr.port();
    let mut app = first.app();
    app.state();
    app.until(Duration::from_secs(5), |s| s["output"]["on"] == true);
    app.send(json!({"cmd": "slide", "item": "song1", "index": 1}));
    // The output wrote what it shows before it said so.
    let state = app.until(Duration::from_secs(1), |s| {
        s["live"]["index"] == 1 && s["output"]["on"] == true
    });
    saved_at(&data, &state["live"]);
    let before = shown(&file).unwrap();
    drop(first);

    let second = watching(port, &data, &file, &[]);
    let mut app = second.app();
    let state = app.until(Duration::from_secs(2), |s| s["black"] == false);
    assert_eq!(state["live"]["index"], 1);
    std::thread::sleep(Duration::from_secs(2));
    let after = shown(&file).unwrap();
    assert_eq!(
        (&after["pid"], &after["on"]),
        (&before["pid"], &before["on"])
    );
    assert_eq!(starts(&file).len(), 1);
    assert!(lines(&second.app().state()).is_empty());

    // When that one goes, this daemon starts one, although it did not start the first.
    kill(before["pid"].as_u64().unwrap() as u32);
    shown_until(&file, Duration::from_secs(3), |s| {
        s["pid"] != before["pid"] && s["on"] == before["on"]
    });
    assert_eq!(starts(&file).len(), 2);
}

#[test]
fn eng_07_an_output_that_keeps_stopping_is_started_less_often() {
    let (data, file) = picture();
    let started = Instant::now();
    let daemon = watching(0, &data, &file, &["--crash"]);
    let mut app = daemon.app();
    let state = app.until(Duration::from_secs(6), |s| {
        lines(s).contains(&KEEPS_STOPPING)
    });
    assert_eq!(
        lines(&state)
            .iter()
            .filter(|l| **l == KEEPS_STOPPING)
            .count(),
        1
    );
    std::thread::sleep(Duration::from_secs(6).saturating_sub(started.elapsed()));
    // Again at once, then after 1, 2 and 4 s: not a loop that eats the Mac.
    let n = starts(&file).len();
    assert!((3..=6).contains(&n), "{n} starts in 6 s");
}

#[test]
fn eng_07_an_output_that_cannot_be_started_is_one_line() {
    let dir = folder();
    let missing = dir.join("no-such-output");
    let args = [OsStr::new("--output"), missing.as_os_str()];
    let daemon = Daemon::run(0, &dir.join("data"), Some(&fixture()), &args);
    let mut app = daemon.app();
    let state = app.until(Duration::from_secs(3), |s| !lines(s).is_empty());
    let [line] = lines(&state)[..] else {
        panic!("one line: {state}")
    };
    assert!(line.contains(missing.to_str().unwrap()), "{line}");
    assert!(!line.contains("os error"), "plain words: {line}");
    // The service goes on without it.
    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(lines(&state), [line]);
}

#[test]
fn eng_07_starts_that_failed_do_not_slow_the_restart_after_a_crash() {
    // The program is not there at first, as while it is being built; then it is.
    let dir = folder();
    let program = dir.join(format!("late-output{}", std::env::consts::EXE_SUFFIX));
    let file = dir.join("picture.json");
    let args = [
        OsStr::new("--output"),
        program.as_os_str(),
        OsStr::new("--output-arg"),
        OsStr::new("--memory"),
        OsStr::new("--output-arg"),
        file.as_os_str(),
    ];
    let daemon = Daemon::run(0, &dir.join("data"), Some(&fixture()), &args);
    let mut app = daemon.app();
    app.until(Duration::from_secs(4), |s| {
        lines(s).iter().any(|l| l.contains("cannot be started"))
    });
    std::thread::sleep(Duration::from_millis(1500)); // three failed starts: at once, then after 0 and 1 s
    std::fs::copy(fake_program(), &program).unwrap();
    let first = shown_until(&file, Duration::from_secs(8), |s| s["pid"].is_u64());
    app.until(Duration::from_secs(2), |s| lines(s).is_empty());

    kill(first["pid"].as_u64().unwrap() as u32);
    let since = Instant::now();
    shown_until(&file, Duration::from_secs(3), |s| s["pid"] != first["pid"]);
    assert!(
        since.elapsed() < Duration::from_secs(1),
        "{:?}",
        since.elapsed()
    );
    let state = app.until(Duration::from_secs(1), |s| lines(s) == [RESTARTED]);
    assert!(!lines(&state).contains(&KEEPS_STOPPING));
}

#[test]
fn eng_07_a_start_that_works_after_failed_ones_no_longer_keeps_stopping() {
    // FIX-12: three stops, a start that fails because the program is gone, then it is back and runs.
    let dir = folder();
    let program = dir.join(format!("going-output{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(fake_program(), &program).unwrap();
    let file = dir.join("picture.json");
    let args = [
        OsStr::new("--output"),
        program.as_os_str(),
        OsStr::new("--output-arg"),
        OsStr::new("--memory"),
        OsStr::new("--output-arg"),
        file.as_os_str(),
    ];
    let daemon = Daemon::run(0, &dir.join("data"), Some(&fixture()), &args);
    let mut app = daemon.app();
    let mut pid = shown_until(&file, Duration::from_secs(8), |s| s["pid"].is_u64())["pid"].clone();
    // Started again at once, then after 1 s; after the third stop it waits 2 s.
    for stop in 1..=3 {
        kill(pid.as_u64().unwrap() as u32);
        if stop < 3 {
            pid = shown_until(&file, Duration::from_secs(3), |s| {
                s["pid"].is_u64() && s["pid"] != pid
            })["pid"]
                .clone();
        }
    }
    app.until(Duration::from_secs(1), |s| {
        lines(s).contains(&KEEPS_STOPPING)
    });
    // Gone before the next start; a program that just stopped may be held a moment.
    let end = Instant::now() + Duration::from_secs(1);
    while std::fs::remove_file(&program).is_err() {
        assert!(
            Instant::now() < end,
            "{} cannot be removed",
            program.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    app.until(Duration::from_secs(3), |s| {
        lines(s).iter().any(|l| l.contains("cannot be started"))
    });
    std::fs::copy(fake_program(), &program).unwrap();
    shown_until(&file, Duration::from_secs(6), |s| {
        s["pid"].is_u64() && s["pid"] != pid
    });
    app.until(Duration::from_secs(1), |s| {
        !lines(s).iter().any(|l| l.contains("cannot be started"))
    });
    std::thread::sleep(Duration::from_millis(200));
    // It runs: only that it was started again is left.
    assert_eq!(lines(&daemon.app().state()), [RESTARTED]);
}

#[test]
fn eng_05_quit_tells_the_output_to_stop_and_ends_the_daemon() {
    let mut daemon = Daemon::start(&fixture());
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.say();
    output.follow();
    app.send(json!({"cmd": "quit"}));
    assert_eq!(output.link.next(), json!({"v": 1, "type": "quit"}));
    assert_eq!(daemon.ended(LONG), Some(0));
}

#[test]
fn eng_05_quit_stops_the_output_it_started_for_good() {
    // One that stops when it is told, and one that has to be stopped.
    for more in [&[][..], &["--stubborn"]] {
        let (data, file) = picture();
        let mut daemon = watching(0, &data, &file, more);
        let mut app = daemon.app();
        app.state();
        app.until(Duration::from_secs(5), |s| s["output"]["on"] == true);
        let since = Instant::now();
        app.send(json!({"cmd": "quit"}));
        assert_eq!(daemon.ended(LONG), Some(0), "{more:?}");
        let took = since.elapsed();
        assert!(stopped(&file), "{more:?}");
        assert_eq!(starts(&file).len(), 1, "{more:?}");
        // The log says which of the two it was, never neither (FIX-105): also one that goes by itself may need longer
        // than its second on a busy machine.
        let said = std::fs::read_to_string(log(&file)).unwrap();
        let left = said.contains("the output stopped");
        let forced = said.contains("the output did not leave within a second and was stopped");
        assert!(left != forced, "{more:?}: {said}");
        if !more.is_empty() {
            assert!(forced && took >= Duration::from_secs(1), "{took:?}: {said}");
        }
    }
}
