//! A song that is not in the service, shown all the same (LIV-03).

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
    ] {
        library.songs.insert(s.id.clone(), s);
    }
    let mute = json!({"id": "mute", "title": "Mute", "parts": []});
    library
        .songs
        .insert("mute".into(), from_value(mute).unwrap());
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

const X: &str = "off-list:x";

fn show(id: &str) -> Command {
    Command::ShowSong(id.into())
}

#[test]
fn liv_03_a_song_off_the_list_is_shown_and_go_returns_to_the_service() {
    let mut desk = Desk::at("a", 0);
    let service = desk.show.service().clone();
    assert!(desk.show.off_list().is_none());
    assert_eq!(desk.run(show("x")), "x V1");
    assert_eq!(desk.show.service(), &service, "it is not in the service");
    let item = desk.show.off_list().unwrap();
    assert_eq!((item.id.as_str(), desk.show.title(item)), (X, "X"));
    assert_eq!(desk.on("stage"), "x V1|x C|X");
    assert_eq!(desk.run(Command::Go), "x C");
    // The stage and what Go brings already say what comes after it.
    assert_eq!(desk.on("stage"), "x C|a C|X");
    assert_eq!(
        texts(desk.show.ahead().unwrap().scene("room").unwrap()),
        "a C"
    );
    assert_eq!(desk.run(Command::Go), "a C", "as if nothing came between");
    assert!(desk.show.off_list().is_none());
    assert_eq!(desk.run(Command::Back), "a V1");
}

#[test]
fn liv_03_go_back_a_click_and_the_part_keys_work_in_it() {
    let mut desk = Desk::at("a", 1);
    desk.run(show("x"));
    assert_eq!(desk.to(X, 1), "x C");
    assert_eq!(desk.run(Command::Back), "x V1");
    assert_eq!(desk.run(Command::ToPart("B".parse().unwrap())), "x B");
    assert_eq!(desk.run(Command::Go), "x C");
    assert_eq!(desk.run(Command::ToPart("V1".parse().unwrap())), "x V1");
    assert_eq!(desk.run(Command::Back), "a C", "what was on in the service");
    assert!(desk.show.off_list().is_none());
    // A slide of the service ends it as well.
    desk.run(show("x"));
    assert_eq!(desk.to("bye", 0), "bye 1");
    assert!(desk.show.off_list().is_none());
    assert_eq!(
        desk.try_run(Command::ToSlide {
            item: X.into(),
            index: 0
        }),
        Err(CoreError::NoItem)
    );
}

#[test]
fn liv_03_with_nothing_on_go_then_brings_the_first_slide_and_back_none() {
    let mut desk = Desk::new();
    assert_eq!(desk.run(show("y")), "y V1");
    assert_eq!(desk.on("stage"), "y V1|hello 1|Y");
    assert_eq!(desk.try_run(Command::Back), Err(CoreError::FirstSlide));
    assert_eq!(desk.run(Command::Go), "hello 1");
}

#[test]
fn liv_03_after_the_end_of_the_service_go_says_so_and_the_song_stays() {
    let mut desk = Desk::at("bye", 0);
    desk.run(show("y"));
    assert_eq!(desk.on("stage"), "y V1||Y");
    assert_eq!(desk.try_run(Command::Go), Err(CoreError::LastSlide));
    assert_eq!(desk.on("room"), "y V1");
    assert_eq!(desk.run(Command::Back), "bye 1");
}

#[test]
fn liv_03_a_second_song_takes_the_place_of_the_first_and_the_place_stays() {
    let mut desk = Desk::at("a", 0);
    desk.run(show("x"));
    desk.run(Command::Go);
    assert_eq!(desk.run(show("y")), "y V1");
    assert_eq!(desk.run(Command::Go), "a C");
    // The same song again begins again.
    desk.run(show("x"));
    desk.run(Command::Go);
    assert_eq!(desk.run(show("x")), "x V1");
    assert_eq!(desk.run(Command::Back), "a C");
}

#[test]
fn liv_03_the_place_follows_edits_of_the_service_and_its_item_stays() {
    let mut desk = Desk::at("a", 0);
    desk.run(show("y"));
    assert_eq!(
        desk.try_run(Command::RemoveItem("a".into())),
        Err(CoreError::LiveItem)
    );
    desk.run(Command::RemoveItem("hello".into()));
    desk.run(Command::SetSong(song("a", "V1 C V2 B", "V2 V1 B")));
    let place = desk.show.service_place().unwrap();
    assert_eq!((place.slide.item.as_str(), place.slide.index), ("a", 1));
    assert_eq!(desk.run(Command::Go), "a B");
    // Without a song off the list it is the live place; with nothing on there is none.
    assert_eq!(desk.show.service_place(), desk.show.place());
    let mut desk = Desk::new();
    desk.run(show("y"));
    assert_eq!(desk.show.service_place(), None);
}

#[test]
fn liv_03_opening_another_service_leaves_it_on() {
    let mut desk = Desk::at("a", 0);
    desk.run(show("x"));
    let mut other = service("next week");
    other.items.remove(0);
    desk.run(Command::SetService(other));
    assert_eq!(desk.on("room"), "x V1");
    assert_eq!(desk.run(Command::Go), "x C");
    assert_eq!(desk.run(Command::Go), "a V1", "the first of that service");
}

/// ENG-02, LIV-09: an edit of it waits as that of any live song, and *Update live* puts it on.
#[test]
fn liv_03_an_edit_of_it_waits_and_update_live_puts_it_on() {
    let mut desk = Desk::at("a", 0);
    desk.run(show("x"));
    let mut edited = song("x", "V1 C B", "V1 C");
    edited.parts[0].text = "x V1 corrected".into();
    desk.run(Command::SetSong(edited));
    assert_eq!(desk.on("room"), "x V1");
    assert!(desk.show.changed());
    assert_eq!(desk.run(Command::UpdateLive), "x V1 corrected");
    assert_eq!(desk.show.off_list().unwrap().id, X);
    desk.run(Command::Go);
    // Deleted while it is on: sung to its end, and Go still returns.
    desk.run(Command::RemoveSong("x".into()));
    assert_eq!(desk.on("room"), "x C");
    assert_eq!(desk.run(Command::Go), "a C");
}

#[test]
fn liv_03_a_song_that_cannot_be_shown_is_refused_and_nothing_changes() {
    let mut desk = Desk::at("a", 0);
    for (id, error) in [("none", CoreError::NoItem), ("mute", CoreError::NoSlides)] {
        assert_eq!(desk.try_run(show(id)), Err(error), "{id}");
        assert_eq!(desk.on("room"), "a V1");
    }
}

/// It takes the live look, also a chosen one, and that stays chosen after it. It is a slide that is brought (LIV-06, 08).
#[test]
fn liv_03_it_comes_in_the_live_look_ends_a_clear_and_leaves_black_on() {
    let mut desk = Desk::at("a", 0);
    desk.run(Command::ChooseLook("other".into()));
    desk.run(show("y"));
    assert_eq!(desk.show.look(), "other");
    desk.run(Command::ChooseLook("service".into()));
    assert_eq!(desk.on("stage"), "y V1|a C|Y", "chosen while it is on");
    desk.run(Command::ChooseLook("other".into()));
    desk.run(Command::Go);
    assert_eq!(desk.show.look(), "other");
    desk.run(Command::ClearSlide);
    assert_eq!(desk.run(show("y")), "y V1");
    desk.run(Command::ChooseLook("service".into()));
    desk.run(Command::Black(true));
    assert_eq!(desk.run(show("x")), "-");
    assert_eq!(desk.on("stage"), "x V1|x C|X");
    assert_eq!(desk.run(Command::Black(false)), "x V1");
}

#[test]
fn eng_08_a_song_off_the_list_is_there_again_after_a_start() {
    let mut desk = Desk::at("a", 0);
    desk.run(show("x"));
    let mut desk = desk.started_again();
    assert_eq!(desk.on("room"), "-");
    assert_eq!(desk.show.off_list().unwrap().id, X);
    assert_eq!(desk.run(Command::Restore), "x V1");
    desk.run(Command::Go);
    assert_eq!(desk.run(Command::Go), "a C");
}

/// UI-08: its slides have pictures as those of any item.
#[test]
fn liv_03_its_slides_have_pictures() {
    let mut desk = Desk::at("a", 0);
    desk.run(show("x"));
    let shown = desk.show.item_scenes(X, &[0, 1]);
    let all: Vec<_> = (shown.into_iter())
        .map(|s| texts(s.scene.unwrap()))
        .collect();
    assert_eq!(all, ["x V1", "x C"]);
}
