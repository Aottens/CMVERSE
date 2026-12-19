//! LAY-09: the layouts and looks CMVERSE begins with draw a song on every screen, without a problem and inside the screen.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use cmverse_core::{Command, Library, Service, Show};
use cmverse_draw::Painter;
use common::*;
use serde_json::{from_value, json};

/// Made-up words, a verse of four lines and its translation.
const VERSE: &str = "The morning comes over the water\nand every window is gold\nthe harbour is waking in silence\nand the boats are coming home";
const DUTCH: &str = "De morgen komt over het water\nen ieder raam is van goud\nde haven ontwaakt in de stilte\nen de boten komen thuis";

fn show(look: &str) -> Show {
    let mut library = Library::default();
    library.begin();
    library.songs.insert(
        "m".to_string(),
        from_value(json!({"id": "m", "title": "Morning", "parts": [
            {"label": "V1", "text": VERSE, "translations": {"Dutch": DUTCH}}], "arrangements": {}}))
        .unwrap(),
    );
    let service: Service = from_value(json!({"id": "s", "name": "S", "look": look,
        "items": [{"id": "m", "kind": "song", "song": "m"}]}))
    .unwrap();
    Show::new(library, service).unwrap()
}

#[test]
fn lay_09_every_screen_of_both_looks_draws_a_song_without_a_problem() {
    let mut painter = Painter::new();
    for look in ["service", "two-languages"] {
        let mut show = show(look);
        show.apply(0, Command::Go).unwrap();
        for screen in ["Room", "Stream", "Stage"] {
            let drawing = painter.draw(&show.scene(screen).unwrap(), 1920, 1080);
            assert_eq!(drawing.problems, [], "{look}, {screen}");
            assert!(
                drawing.bounds_of(|p| p[3] >= 128).is_some(),
                "{look}, {screen}: nothing drawn"
            );
            // Inside the safe area of 5 % at every edge.
            inside(
                &drawing,
                [96.0, 54.0, 1728.0, 972.0],
                &format!("{look}, {screen}"),
            );
        }
    }
}

#[test]
fn lay_09_the_room_of_two_languages_shows_the_translation_below_the_verse() {
    let mut show = show("two-languages");
    show.apply(0, Command::Go).unwrap();
    let mut painter = Painter::new();
    let both = painter.draw(&show.scene("Room").unwrap(), 1920, 1080);
    let mut one = self::show("service");
    one.apply(0, Command::Go).unwrap();
    let first = painter.draw(&one.scene("Room").unwrap(), 1920, 1080);
    assert_eq!(
        both.rows().len(),
        8,
        "four lines and their four translations"
    );
    assert_eq!(first.rows().len(), 4, "four lines");
}
