//! The stage, the core's half (LAY-06, LAY-01): what the next slide, next title, part, arrangement and note boxes of a
//! stage layout get in the scene. The drawing of the arrangement's mark is measured in `cmverse-draw/tests/stage.rs`.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Command, Item, Library, PartLabel, Service, Show};
use serde_json::{from_value, json, to_value, Value};

/// Made-up words.
const A_V1: &str = "Light on the hill";
const A_C: &str = "Sing for the morning";
const A_V2: &str = "Rivers run to the sea";
const A_B: &str = "Over and over";
const B_V1: &str = "Stars above the field";
const B_V1_DUTCH: &str = "Sterren boven het veld";
const YELLOW: [u8; 4] = [255, 214, 0, 255];

/// The stage's boxes in this order: slide, next slide, next title, part, arrangement, note; the arrangement's second
/// type is green, the next slide shows both languages line by line with one size for its item.
fn library() -> Library {
    let b = |content: Value| json!({"x": 0, "y": 0, "w": 100, "h": 50, "content": content});
    let mut next = b(json!("next_slide"));
    next["languages"] = json!("line_by_line");
    next["style"] = json!({"same_size": true});
    let mut arrangement = b(json!("arrangement"));
    arrangement["second"] = json!({"color": [0, 255, 0, 255]});
    from_value(json!({
        "songs": {
            "a": {"id": "a", "title": "Song A", "parts": [
                {"label": "V1", "text": A_V1}, {"label": "C", "text": A_C},
                {"label": "V2", "text": A_V2}, {"label": "B", "text": A_B}],
                "arrangements": {"Standard": "V1 C V2 C"}},
            "b": {"id": "b", "title": "Song B", "parts": [
                {"label": "V1", "text": B_V1, "translations": {"Dutch": B_V1_DUTCH}}],
                "arrangements": {"Standard": "V1"}}
        },
        "layouts": {
            "stage": {"id": "stage", "name": "Stage", "width": 100, "height": 50, "boxes": [
                b(json!("slide")), next, b(json!("next_title")), b(json!("part")), arrangement,
                b(json!("note"))]},
            "plain": {"id": "plain", "name": "Plain", "width": 100, "height": 50, "boxes": [
                b(json!("arrangement"))]}
        },
        "looks": {"l": {"id": "l", "name": "L", "screens": {"stage": "stage", "plain": "plain"}}}
    }))
    .unwrap()
}

/// Song A with a note, a heading Go passes by, song B.
fn service() -> Service {
    from_value(json!({"id": "s", "name": "S", "look": "l", "items": [
        {"id": "a", "kind": "song", "song": "a", "note": "Down a key after V2"},
        {"id": "h", "kind": "heading", "title": "Prayer"},
        {"id": "b", "kind": "song", "song": "b"}
    ]}))
    .unwrap()
}

struct Desk {
    show: Show,
    now: u64,
}

impl Desk {
    fn new() -> Desk {
        Desk {
            show: Show::new(library(), service()).unwrap(),
            now: 0,
        }
    }
    fn run(&mut self, command: Command) {
        self.now += 1000;
        self.show.apply(self.now, command).unwrap();
    }
    fn to(&mut self, item: &str, index: usize) {
        self.run(Command::ToSlide {
            item: item.into(),
            index,
        });
    }
    /// The boxes of a screen as JSON.
    fn boxes(&self, screen: &str) -> Vec<Value> {
        let scene = self.show.scene(screen).unwrap();
        to_value(&scene).unwrap()["slide"]["boxes"]
            .as_array()
            .unwrap()
            .clone()
    }
    /// The text of each box of the stage, in order.
    fn texts(&self) -> Vec<String> {
        self.boxes("stage")
            .iter()
            .map(|b| b["text"].as_str().unwrap().to_string())
            .collect()
    }
    fn arrangement(&self) -> Value {
        self.boxes("stage")[4].clone()
    }
}

/// The part of `text` the mark of a box covers.
fn marked(b: &Value) -> &str {
    let text = b["text"].as_str().unwrap();
    let start = b["mark"]["start"].as_u64().unwrap() as usize;
    let end = b["mark"]["end"].as_u64().unwrap() as usize;
    &text[start..end]
}

#[test]
fn lay_01_the_boxes_of_the_stage_read_and_are_saved_as_written() {
    let layout = &library().layouts["stage"];
    let again = to_value(layout).unwrap();
    let kinds: Vec<&str> = again["boxes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["content"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "slide",
            "next_slide",
            "next_title",
            "part",
            "arrangement",
            "note"
        ]
    );
}

#[test]
fn lay_06_the_next_slide_is_what_go_brings_within_the_item() {
    let mut desk = Desk::new();
    desk.run(Command::Go);
    let t = desk.texts();
    assert_eq!(t[0], A_V1);
    assert_eq!(t[1], A_C, "the next slide of the item");
    assert_eq!(
        t[2], "",
        "no next title while the next slide is in the live item"
    );
}

#[test]
fn lay_06_at_the_end_of_an_item_the_next_slide_is_the_first_of_the_next_item_with_slides() {
    let mut desk = Desk::new();
    desk.to("a", 3);
    let t = desk.texts();
    assert_eq!(t[1], B_V1, "the heading has no slides: Go passes it by");
    assert_eq!(t[2], "Song B", "the title of the next slide's item");
}

#[test]
fn lay_06_after_the_last_slide_of_the_service_the_next_boxes_are_empty() {
    let mut desk = Desk::new();
    desk.to("b", 0);
    let t = desk.texts();
    assert_eq!(t[0], B_V1);
    assert_eq!(t[1], "");
    assert_eq!(t[2], "");
}

#[test]
fn lay_06_the_next_slide_shows_its_languages_and_one_size_over_its_own_item() {
    let mut desk = Desk::new();
    desk.to("a", 3);
    let next = &desk.boxes("stage")[1];
    assert_eq!(next["text"], B_V1);
    assert_eq!(next["second"]["text"], B_V1_DUTCH);
    assert_eq!(next["second"]["line_by_line"], true);
    assert_eq!(
        next["same_size_as"],
        json!([B_V1]),
        "the slides of its own item"
    );
    assert_eq!(next["second"]["same_size_as"], json!([B_V1_DUTCH]));

    desk.to("a", 0);
    let next = &desk.boxes("stage")[1];
    assert_eq!(next["text"], A_C);
    assert_eq!(
        next["same_size_as"],
        json!([A_V1, A_C, A_V2]),
        "each text once, in order"
    );
}

#[test]
fn lay_06_the_part_box_shows_the_live_part_also_from_aside() {
    let mut desk = Desk::new();
    desk.run(Command::Go);
    assert_eq!(desk.texts()[3], "V1");
    desk.run(Command::Go);
    assert_eq!(desk.texts()[3], "C", "a chorus without its number");
    desk.run(Command::ToPart("B".parse::<PartLabel>().unwrap()));
    assert_eq!(desk.texts()[0], A_B);
    assert_eq!(desk.texts()[3], "B", "the part from aside");
}

#[test]
fn lay_06_the_arrangement_marks_the_place_go_takes_it_from() {
    let mut desk = Desk::new();
    desk.to("a", 2);
    let b = desk.arrangement();
    assert_eq!(b["text"], "V1 C V2 C");
    assert_eq!(marked(&b), "V2");
    desk.to("a", 3);
    let b = desk.arrangement();
    assert_eq!(b["mark"]["start"], 8, "the second C, not the first");
    assert_eq!(marked(&b), "C");
}

#[test]
fn lay_06_while_a_part_from_aside_is_live_the_place_where_go_goes_on_stays_marked() {
    let mut desk = Desk::new();
    desk.to("a", 2);
    desk.run(Command::ToPart("B".parse::<PartLabel>().unwrap()));
    let b = desk.arrangement();
    assert_eq!(
        b["text"], "V1 C V2 C",
        "the bridge is not in the arrangement"
    );
    assert_eq!(marked(&b), "V2");
}

#[test]
fn lay_06_the_mark_takes_the_second_type_else_yellow() {
    let mut desk = Desk::new();
    desk.to("a", 1);
    let b = desk.arrangement();
    assert_eq!(b["mark"]["style"]["color"], json!([0, 255, 0, 255]));

    let plain = &desk.boxes("plain")[0];
    assert_eq!(marked(plain), "C");
    let mut style = plain["style"].clone();
    style["color"] = json!(YELLOW);
    assert_eq!(plain["mark"]["style"], style, "the box's type in yellow");
}

#[test]
fn lay_06_the_stage_boxes_are_empty_for_an_item_without_parts() {
    let service: Service = from_value(json!({"id": "s", "name": "S", "look": "l", "items": [
        {"id": "x", "kind": "slides", "title": "Welcome", "slides": ["Good morning", "Coffee after"]}
    ]}))
    .unwrap();
    let mut desk = Desk {
        show: Show::new(library(), service).unwrap(),
        now: 0,
    };
    desk.run(Command::Go);
    let boxes = desk.boxes("stage");
    assert_eq!(boxes[1]["text"], "Coffee after");
    assert_eq!(boxes[3]["text"], "", "a slide without a part");
    assert_eq!(boxes[4]["text"], "", "no song, no arrangement");
    assert!(boxes[4].get("mark").is_none());
    assert_eq!(boxes[5]["text"], "", "no note");
}

#[test]
fn lay_06_the_note_box_shows_the_note_of_the_live_item() {
    let mut desk = Desk::new();
    desk.run(Command::Go);
    assert_eq!(desk.texts()[5], "Down a key after V2");
    desk.to("b", 0);
    assert_eq!(desk.texts()[5], "");
}

#[test]
fn lay_06_an_item_carries_its_note_and_one_without_is_saved_as_before() {
    let service = service();
    assert_eq!(service.items[0].note, "Down a key after V2");
    let saved = to_value(&service).unwrap();
    assert_eq!(saved["items"][0]["note"], "Down a key after V2");
    assert!(saved["items"][2].get("note").is_none());
    let read: Item = from_value(json!({"id": "h", "kind": "heading", "title": "Prayer"})).unwrap();
    assert_eq!(read.note, "");
}

#[test]
fn lay_06_an_edit_of_the_service_reaches_the_next_slide_at_the_next_live_command() {
    let mut desk = Desk::new();
    desk.to("a", 3);
    let x: Item =
        from_value(json!({"id": "x", "kind": "slides", "title": "Offering", "slides": ["Give"]}))
            .unwrap();
    desk.run(Command::AddItem {
        item: x,
        after: Some("a".into()),
    });
    assert_eq!(desk.texts()[1], B_V1, "ENG-02: an edit reaches no screen");
    desk.to("a", 3);
    assert_eq!(desk.texts()[1], "Give");
    assert_eq!(desk.texts()[2], "Offering");
}

#[test]
fn lay_06_the_next_song_stays_on_the_stage_when_it_is_deleted() {
    let mut desk = Desk::new();
    desk.to("a", 3);
    desk.run(Command::RemoveSong("b".into()));
    assert_eq!(desk.texts()[1], B_V1, "the air holds what the stage shows");
}
