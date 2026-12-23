//! The library is safe (ENG-09): a copy a day in `Backups`, 30 kept; a damaged library is set aside with its name and
//! date, the last good copy is opened and the app says so in one line. On the real program; with `--data` the copies
//! go to `<data>/Backups`.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{fixture, folder, library, lines, on_disk, Daemon};

/// The daily copies in `data`'s `Backups`, by name.
fn copies(data: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(data.join("Backups"))
        .map(|dir| {
            dir.filter_map(|e| e.ok()?.file_name().into_string().ok())
                .filter(|n| n.starts_with("library ") && n.ends_with(".sqlite"))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Waits up to 3 s for `wanted` to be true of the copies.
fn copied(data: &Path, wanted: impl Fn(&[String]) -> bool) -> Vec<String> {
    let end = Instant::now() + common::DISK;
    loop {
        let names = copies(data);
        if wanted(&names) {
            return names;
        }
        assert!(Instant::now() < end, "copies: {names:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The files in `data` whose name starts with `begin`.
fn named(data: &Path, begin: &str) -> Vec<PathBuf> {
    std::fs::read_dir(data)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(begin))
        })
        .collect()
}

const GARBAGE: &[u8] = b"This is no library, it was damaged on the way.";

#[test]
fn eng_09_a_copy_a_day_in_backups_30_kept() {
    let data = folder();
    let backups = data.join("Backups");
    std::fs::create_dir_all(&backups).unwrap();
    // 31 copies of days long gone, and a file that is not a copy.
    let old: Vec<String> = (1..=31)
        .map(|day| format!("library 2020-01-{day:02}.sqlite"))
        .collect();
    for name in &old {
        std::fs::write(backups.join(name), b"old").unwrap();
    }
    std::fs::write(backups.join("notes.txt"), b"mine").unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    daemon.app().state();
    let names = copied(&data, |names| {
        names.iter().any(|n| !old.contains(n)) && names.len() == 30
    });
    let today = names.last().unwrap().clone();
    assert!(!old.contains(&today), "{names:?}");
    assert!(
        !names.contains(&old[0]) && !names.contains(&old[1]),
        "the oldest go"
    );
    assert!(
        backups.join("notes.txt").exists(),
        "a file that is no copy stays"
    );
    // The copy is a whole library.
    let copy = folder();
    std::fs::copy(backups.join(&today), copy.join("library.sqlite")).unwrap();
    assert_eq!(
        library(&copy).unwrap()["songs"]["morning"]["title"],
        "Morning Over Water"
    );
    // One a day: a second start the same day makes no second one.
    drop(daemon);
    let daemon = Daemon::start_in(&data, None);
    daemon.app().state();
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(copies(&data), names);
}

#[test]
fn eng_09_a_damaged_library_is_set_aside_and_the_last_good_copy_opened() {
    let data = folder();
    {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        daemon.app().state();
        copied(&data, |names| names.len() == 1);
    }
    std::fs::write(data.join("library.sqlite"), GARBAGE).unwrap();
    let daemon = Daemon::start_in(&data, None);
    let state = daemon.app().state();
    let [line] = lines(&state)[..] else {
        panic!("one line: {state}")
    };
    assert!(
        line.contains("damaged") && line.contains("library damaged "),
        "{line}"
    );
    let [aside] = &named(&data, "library damaged ")[..] else {
        panic!("one set aside: {:?}", named(&data, "library"))
    };
    assert_eq!(
        std::fs::read(aside).unwrap(),
        GARBAGE,
        "set aside as it was"
    );
    assert!(aside.to_str().unwrap().ends_with(".sqlite"));
    assert_eq!(state["songs"][0]["title"], "Morning Over Water");
    assert_eq!(state["service"]["id"], "sunday");
    assert!(library(&data).is_some(), "the copy is the library now");
}

#[test]
fn eng_09_a_damaged_copy_is_passed_for_an_older_good_one() {
    let data = folder();
    {
        let daemon = Daemon::start_in(&data, Some(&fixture()));
        daemon.app().state();
        copied(&data, |names| names.len() == 1);
    }
    let backups = data.join("Backups");
    let good = copies(&data).pop().unwrap();
    on_disk("rename the copy", || {
        std::fs::rename(
            backups.join(&good),
            backups.join("library 2020-01-01.sqlite"),
        )
    });
    std::fs::write(backups.join(&good), GARBAGE).unwrap();
    std::fs::write(data.join("library.sqlite"), GARBAGE).unwrap();
    let daemon = Daemon::start_in(&data, None);
    let state = daemon.app().state();
    let [line] = lines(&state)[..] else {
        panic!("one line: {state}")
    };
    assert!(line.contains("2020-01-01"), "{line}");
    assert_eq!(state["songs"][0]["title"], "Morning Over Water");
}

#[test]
fn eng_09_a_damaged_library_without_a_copy_starts_from_the_file_and_says_so() {
    let data = folder();
    std::fs::write(data.join("library.sqlite"), GARBAGE).unwrap();
    let daemon = Daemon::start_in(&data, Some(&fixture()));
    let state = daemon.app().state();
    let [line] = lines(&state)[..] else {
        panic!("one line: {state}")
    };
    assert!(line.contains("damaged"), "{line}");
    assert_eq!(named(&data, "library damaged ").len(), 1);
    assert_eq!(state["songs"][0]["title"], "Morning Over Water");
    assert!(library(&data).is_some_and(|l| l["songs"]["morning"].is_object()));
}
