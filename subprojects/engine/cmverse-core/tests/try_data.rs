//! The try's made-up service (`subprojects/app/scripts/try.json`), as the daemon gives it to the app: its library with
//! what CMVERSE begins with (LAY-09). A hand check on it sees what a new user sees, and can try the stage's chords (LAY-06).

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use std::collections::BTreeSet;

use cmverse_core::{chords, Library, Service, Show};
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    library: Library,
    service: Service,
}

fn try_file() -> File {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../app/scripts/try.json");
    let text = std::fs::read_to_string(path).unwrap();
    let mut file: File = serde_json::from_str(&text).unwrap();
    file.library.begin();
    file
}

#[test]
fn lay_09_the_try_lists_each_layout_and_look_once_with_the_screens_cmverse_begins_with() {
    let file = try_file();
    let library = &file.library;
    let names: Vec<&str> = library.layouts.values().map(|l| l.name.as_str()).collect();
    let once: BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(names.len(), once.len(), "a layout twice: {names:?}");
    let looks: Vec<&str> = library.looks.keys().map(String::as_str).collect();
    assert_eq!(looks, ["service", "two-languages"]);
    for look in library.looks.values() {
        let screens: Vec<&str> = look.screens.keys().map(String::as_str).collect();
        assert_eq!(screens, ["Room", "Stage", "Stream"], "{}", look.id);
    }
    Show::new(file.library.clone(), file.service.clone()).unwrap();
}

#[test]
fn lay_06_a_song_of_the_try_has_chords_typed_in_brackets() {
    let file = try_file();
    let song = serde_json::to_value(&file.service).unwrap()["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item["song"].as_str().map(str::to_string))
        .filter_map(|id| file.library.songs.get(&id))
        .find(|song| song.parts.iter().any(|p| !chords(&p.text).1.is_empty()));
    assert!(song.is_some(), "no song of the service has chords");
}
