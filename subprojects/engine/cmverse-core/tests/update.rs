//! *Update live*: the text that was edited while it is on, put on in place (LIV-09).

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Air, Command, CoreError, Library, Scene, Service, Show, Song};
use serde_json::{from_value, json, Value};

fn song(id: &str, parts: &str, order: &str) -> Song {
    let parts: Vec<Value> = (parts.split(' '))
        .map(|label| json!({"label": label, "text": format!("{id} {label}")}))
        .collect();
    from_value(json!({"id": id, "title": id.to_uppercase(), "arrangements": {"Standard": order}, "parts": parts}))
        .unwrap()
}

fn library() -> Library {
    let box_of =
        |content: &str, y: i32| json!({"x": 0, "y": y, "w": 100, "h": 10, "content": content});
    let mut library: Library = from_value(json!({
        "layouts": {
            "full": {"id": "full", "name": "Full", "width": 100, "height": 50, "boxes": [box_of("slide", 0)]},
            "stage": {"id": "stage", "name": "Stage", "width": 100, "height": 50, "stage": true, "boxes": [
                box_of("slide", 0), box_of("next_slide", 20), box_of("title", 30)]}
        },
        "looks": {
            "service": {"id": "service", "name": "Service", "leading": "room", "screens": {"room": "full", "stage": "stage"}},
            "other": {"id": "other", "name": "Other", "leading": "room", "screens": {"room": "full"}}
        }
    }))
    .unwrap();
    for s in [
        song("a", "V1 C V2 B", "V1 C V2"),
        song("x", "V1 C B", "V1 C"),
        song("y", "V1", "V1"),
        song("mute", "V1", ""),
    ] {
        library.songs.insert(s.id.clone(), s);
    }
    library
}

fn service(id: &str) -> Service {
    from_value(json!({"id": id, "name": id, "look": "service", "items": [
        {"id": "hello", "kind": "slides", "title": "Hello", "slides": ["hello 1", "hello 2"]},
        {"id": "a", "kind": "song", "song": "a"},
        {"id": "bye", "kind": "slides", "title": "Bye", "slides": ["bye 1"]}]}))
    .unwrap()
}

struct Desk {
    show: Show,
    now: u64,
}

impl Desk {
    fn new() -> Desk {
        Desk {
            show: Show::new(library(), service("sunday")).unwrap(),
            now: 0,
        }
    }
    fn at(item: &str, index: usize) -> Desk {
        let mut desk = Desk::new();
        desk.to(item, index);
        desk
    }
    fn try_run(&mut self, command: Command) -> Result<(), CoreError> {
        self.now += 1000;
        self.show.apply(self.now, command)
    }
    /// Runs it and says what the room then shows.
    fn run(&mut self, command: Command) -> String {
        self.try_run(command).unwrap();
        self.on("room")
    }
    fn to(&mut self, item: &str, index: usize) -> String {
        self.run(Command::ToSlide {
            item: item.into(),
            index,
        })
    }
    fn on(&self, screen: &str) -> String {
        texts(self.show.scene(screen).unwrap())
    }
    /// The show as a file that was saved and read again holds it, after a start.
    fn started_again(&self) -> Desk {
        let saved = serde_json::to_string(&(self.show.service(), self.show.air())).unwrap();
        let (service, air): (Service, Air) = serde_json::from_str(&saved).unwrap();
        Desk {
            show: Show::restore(library(), service, air).unwrap(),
            now: 0,
        }
    }
}

/// The texts of a scene, `-` when it shows nothing.
fn texts(scene: Scene) -> String {
    scene.slide.map_or_else(
        || "-".into(),
        |l| {
            let all: Vec<_> = l.boxes.into_iter().map(|b| b.text).collect();
            all.join("|")
        },
    )
}

/// Song a with `text` in its part `label`.
fn corrected(label: &str, text: &str) -> Command {
    let mut song = song("a", "V1 C V2 B", "V1 C V2");
    let label = label.parse().unwrap();
    (song.parts.iter_mut().filter(|p| p.label == label)).for_each(|p| p.text = text.into());
    Command::SetSong(song)
}

#[test]
fn liv_09_update_live_puts_the_corrected_text_on_in_place() {
    let mut desk = Desk::at("a", 0);
    assert!(!desk.show.changed());
    desk.run(corrected("V1", "a V1 corrected"));
    assert_eq!(desk.on("room"), "a V1");
    assert!(desk.show.changed());
    assert_eq!(desk.run(Command::UpdateLive), "a V1 corrected");
    assert_eq!(desk.on("stage"), "a V1 corrected|a C|A");
    assert_eq!(desk.show.live().slide.as_ref().unwrap().index, 0);
    assert!(!desk.show.changed());
    assert_eq!(desk.run(Command::Go), "a C");
}

/// What does not touch a screen is no change, and the words that come are on the stage.
#[test]
fn liv_09_it_shows_only_when_a_screen_would_look_different() {
    let mut desk = Desk::at("a", 0);
    desk.run(corrected("V2", "other"));
    assert!(!desk.show.changed());
    desk.run(corrected("C", "other"));
    assert!(desk.show.changed(), "the stage shows the next slide");
    assert_eq!(desk.run(Command::UpdateLive), "a V1");
    assert_eq!(desk.on("stage"), "a V1|other|A");
    // Another item's edit, a removed song and a look are none; and before the first Go nothing is.
    desk.run(Command::RemoveSong("a".into()));
    desk.run(Command::RemoveLook("service".into()));
    assert!(!desk.show.changed());
    let mut desk = Desk::new();
    desk.run(corrected("V1", "other"));
    assert!(!desk.show.changed());
}

/// Put in a slide before the live one: the place moves along, the words on the screen are the same ones.
#[test]
fn liv_09_the_slide_is_the_one_where_the_live_words_are_now() {
    let mut desk = Desk::at("a", 1);
    let mut longer = song("a", "V1 C V2 B", "V2 V1 C V2");
    longer.parts[1].text = "a C more".into();
    desk.run(Command::SetSong(longer));
    assert_eq!(desk.run(Command::UpdateLive), "a C more");
    assert_eq!(desk.show.live().slide.as_ref().unwrap().index, 2);
    // A part from aside too.
    let mut desk = Desk::at("a", 1);
    desk.run(Command::ToPart("B".parse().unwrap()));
    desk.run(corrected("B", "a B more"));
    assert_eq!(desk.run(Command::UpdateLive), "a B more");
    assert_eq!(desk.run(Command::Go), "a V2");
}

/// The look and the layouts on the screens stay as they are, also when the library lost the look (ENG-02).
#[test]
fn liv_09_the_look_and_the_layouts_wait_for_go() {
    let mut desk = Desk::at("a", 0);
    let mut layout = library().layouts["full"].clone();
    layout.boxes[0].x = 5.0;
    desk.run(Command::SetLayout(layout));
    assert!(!desk.show.changed(), "a layout is no edit of what is live");
    desk.run(Command::RemoveLook("service".into()));
    assert_eq!(
        desk.run(corrected("V1", "a V1 corrected")),
        "a V1",
        "an edit"
    );
    desk.run(Command::UpdateLive);
    let slide = desk.show.scene("room").unwrap().slide.unwrap();
    assert_eq!(
        (slide.boxes[0].x, slide.boxes[0].text.as_str()),
        (0.0, "a V1 corrected")
    );
}

/// It lifts no clear and no *Black*; the words come when those go. *Restore* alone brings the words that were on.
#[test]
fn liv_09_it_lifts_no_clear_and_no_black() {
    for (take, back) in [
        (Command::ClearSlide, Command::Restore),
        (Command::Black(true), Command::Black(false)),
    ] {
        let mut desk = Desk::at("a", 0);
        desk.run(take.clone());
        assert!(!desk.show.changed(), "{take:?}");
        desk.run(corrected("V1", "a V1 corrected"));
        assert!(desk.show.changed(), "{take:?}");
        let mut old = Desk {
            show: desk.show.clone(),
            now: desk.now,
        };
        assert_eq!(old.run(back.clone()), "a V1", "{take:?}");
        assert_eq!(desk.run(Command::UpdateLive), "-", "{take:?}");
        assert!(!desk.show.changed(), "{take:?}");
        assert_eq!(desk.run(back.clone()), "a V1 corrected", "{take:?}");
    }
    // The black of a start stays until a slide is brought or *Restore*.
    let mut desk = Desk::at("a", 0).started_again();
    desk.run(corrected("V1", "a V1 corrected"));
    assert_eq!(desk.run(Command::UpdateLive), "-");
    assert_eq!(desk.run(Command::Restore), "a V1 corrected");
}

#[test]
fn liv_09_when_the_live_slide_is_gone_it_is_refused_and_go_brings_the_next() {
    let mut desk = Desk::at("a", 1);
    desk.run(Command::SetSong(song("a", "V1 V2", "V1 V2")));
    assert!(desk.show.place().unwrap().gone);
    assert!(desk.show.changed(), "it is there, and says why it is off");
    assert_eq!(
        desk.try_run(Command::UpdateLive),
        Err(CoreError::LiveSlideGone)
    );
    assert_eq!(desk.on("room"), "a C");
    assert_eq!(desk.run(Command::Go), "a V2");
    // Nothing on: nothing to update, and no trouble.
    let mut desk = Desk::new();
    desk.try_run(Command::UpdateLive).unwrap();
    assert!(desk.show.live().slide.is_none());
}

/// The live service stays the live one when another is open (ENG-02), and the chosen look stays chosen.
#[test]
fn liv_09_also_when_another_service_is_open() {
    let mut desk = Desk::at("a", 0);
    desk.run(Command::ChooseLook("other".into()));
    desk.run(Command::SetService(service("next week")));
    desk.run(corrected("V1", "a V1 corrected"));
    assert_eq!(desk.run(Command::UpdateLive), "a V1 corrected");
    assert_eq!(desk.show.look(), "other");
    assert_eq!(desk.run(Command::Go), "hello 1");
}
