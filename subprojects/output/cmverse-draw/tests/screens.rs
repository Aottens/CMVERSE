//! LAY-11: a screen with less room shows the same whole slide in its own layout, and one Go changes both. Measured on the
//! drawn pictures of the scenes the core makes.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use cmverse_core::{Command, Library, Service, Show};
use cmverse_draw::{Drawing, Painter};
use common::*;
use serde_json::{from_value, json};

const ROOM: [f64; 4] = [160.0, 140.0, 1600.0, 800.0];
const STREAM: [f64; 4] = [200.0, 820.0, 1520.0, 160.0];

/// Capitals only, so that no tail joins two lines and each line is a row of its own.
const VERSE: &str = "THE MORNING COMES OVER THE WATER\nAND EVERY WINDOW IS GOLD\nTHE HARBOUR IS WAKING IN SILENCE\nAND THE BOATS ARE COMING HOME";
const CHORUS: &str = "SING FOR THE NIGHT IS BEHIND US\nSING FOR THE DAY HAS BEGUN";

fn show() -> Show {
    let slide = |[x, y, w, h]: [f64; 4], size: u32| {
        json!({"x": x, "y": y, "w": w, "h": h, "content": "slide", "style": {"weight": 400, "size": size}})
    };
    let library: Library = from_value(json!({
        "songs": {"m": {"id": "m", "title": "M", "parts": [
            {"label": "V1", "text": VERSE}, {"label": "C", "text": CHORUS}],
            "arrangements": {"Standard": "V1 C"}}},
        "layouts": {
            "full": {"id": "full", "name": "Full text", "width": 1920, "height": 1080, "boxes": [slide(ROOM, 60)]},
            "lower": {"id": "lower", "name": "Lower third", "width": 1920, "height": 1080, "boxes": [slide(STREAM, 80)]}
        },
        "looks": {"service": {"id": "service", "name": "Service", "leading": "room",
            "screens": {"room": "full", "stream": "lower"}}}
    }))
    .unwrap();
    let service: Service = from_value(json!({"id": "s", "name": "S", "look": "service",
        "items": [{"id": "m", "kind": "song", "song": "m"}]}))
    .unwrap();
    Show::new(library, service).unwrap()
}

fn drawn(painter: &mut Painter, show: &Show, screen: &str) -> Drawing {
    let drawing = painter.draw(&show.scene(screen).unwrap(), 1920, 1080);
    assert_eq!(drawing.problems, [], "{screen}");
    drawing
}

#[test]
fn lay_11_one_go_changes_the_room_and_the_stream_each_in_its_own_layout() {
    let (mut show, mut painter) = (show(), Painter::new());
    for (now, lines) in [(1000, 4), (2000, 2)] {
        show.apply(now, Command::Go).unwrap();
        let room = drawn(&mut painter, &show, "room");
        let stream = drawn(&mut painter, &show, "stream");
        inside(&room, ROOM, "the room");
        inside(&stream, STREAM, "the stream");
        assert_eq!(room.rows().len(), lines, "every line in the room");
        assert_eq!(stream.rows().len(), lines, "every line on the stream");
    }
}

#[test]
fn lay_11_the_whole_slide_fits_on_the_stream_smaller() {
    let (mut show, mut painter) = (show(), Painter::new());
    show.apply(1000, Command::Go).unwrap();
    let room = drawn(&mut painter, &show, "room").rows();
    let stream = drawn(&mut painter, &show, "stream").rows();
    let height = |rows: &[(f64, f64)]| rows[0].1 - rows[0].0;
    // Four lines of 1.2 in 160 units: a size of 33 at most, where the room keeps its 60.
    near(height(&room), 60.0 * CAP, 1.5, "a capital in the room");
    assert!(height(&stream) <= 33.4 * CAP, "a capital on the stream: {}", height(&stream));
    assert!(height(&stream) >= 30.0 * CAP, "no smaller than needed: {}", height(&stream));
}
