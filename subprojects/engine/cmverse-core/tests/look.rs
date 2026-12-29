//! Looks (LAY-05, the core's half): a layout per kind of item and the layers of each screen, and choosing a look as a
//! live command that keeps the place.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Command, CoreError, Library, Look, Scene, Service, Show};
use serde_json::{from_value, json, to_value, Value};

fn library() -> Library {
    from_value(json!({
        "songs": {"a": {"id": "a", "title": "A", "parts": [
            {"label": "V1", "text": "a V1"}, {"label": "C", "text": "a C"}, {"label": "V2", "text": "a V2"}],
            "arrangements": {"Standard": "V1 C V2"}}},
        "layouts": {
            "full": {"id": "full", "name": "Full", "width": 100, "height": 50,
                "boxes": [{"x": 0, "y": 0, "w": 100, "h": 50, "content": "slide"}]},
            "lower": {"id": "lower", "name": "Lower", "width": 100, "height": 50,
                "boxes": [{"x": 0, "y": 40, "w": 100, "h": 10, "content": "slide"},
                          {"x": 0, "y": 0, "w": 100, "h": 10, "content": "title"}]},
            "title": {"id": "title", "name": "Title", "width": 100, "height": 50,
                "boxes": [{"x": 0, "y": 0, "w": 100, "h": 50, "content": "title"}]}
        },
        "looks": {
            "service": {"id": "service", "name": "Service", "leading": "room",
                "screens": {"room": "full", "stream": "lower"}},
            "sermon": {"id": "sermon", "name": "Sermon", "screens": {"stream": "lower"}},
            "kinds": {"id": "kinds", "name": "Kinds", "screens": {
                "room": {"layout": "full", "kinds": {"slides": "title"}},
                "stream": {"layout": "lower", "layers": ["background"]}}}
        }
    }))
    .unwrap()
}

fn service(id: &str, look: &str) -> Service {
    from_value(json!({"id": id, "name": id, "look": look, "items": [
        {"id": "hello", "kind": "slides", "title": "Hello", "slides": ["hello 1"]},
        {"id": "a", "kind": "song", "song": "a"}
    ]}))
    .unwrap()
}

struct Desk {
    show: Show,
    now: u64,
}

impl Desk {
    fn new(look: &str) -> Desk {
        Desk {
            show: Show::new(library(), service("sunday", look)).unwrap(),
            now: 0,
        }
    }
    fn run(&mut self, command: Command) -> Result<(), CoreError> {
        self.now += 1000;
        self.show.apply(self.now, command)
    }
    fn choose(&mut self, look: &str) {
        self.run(Command::ChooseLook(look.into())).unwrap();
    }
    /// The texts of the boxes on a screen, `-` when it shows nothing.
    fn on(&self, screen: &str) -> String {
        match self.show.scene(screen).unwrap().slide {
            None => "-".into(),
            Some(layer) => layer
                .boxes
                .iter()
                .map(|b| b.text.as_str())
                .collect::<Vec<_>>()
                .join(" | "),
        }
    }
    fn screens(&self) -> Vec<String> {
        ["room", "stream"].map(|s| self.on(s)).into()
    }
}

#[test]
fn lay_05_a_look_gives_each_kind_of_item_its_layout() {
    let mut desk = Desk::new("kinds");
    desk.run(Command::Go).unwrap();
    assert_eq!(
        desk.on("room"),
        "Hello",
        "a slides item gets the title layout"
    );
    desk.run(Command::Go).unwrap();
    assert_eq!(
        desk.on("room"),
        "a V1",
        "a song gets the layout for the rest"
    );
}

#[test]
fn lay_05_a_screen_shows_only_the_layers_its_look_gives_it() {
    let mut desk = Desk::new("kinds");
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.show.scene("stream").unwrap(), Scene::default());
    assert_ne!(desk.on("room"), "-");
}

#[test]
fn lay_05_a_layout_named_alone_is_for_every_kind_and_every_layer() {
    let short: Look =
        from_value(json!({"id": "l", "name": "L", "screens": {"room": "full"}})).unwrap();
    let long: Look = from_value(json!({"id": "l", "name": "L", "screens": {"room": {
        "layout": "full", "kinds": {},
        "layers": ["background", "slide", "overlay", "message"]}}}))
    .unwrap();
    assert_eq!(short, long);
    // What is written is read again as it was.
    let again: Look = from_value(to_value(&long).unwrap()).unwrap();
    assert_eq!(again, long);
    // A layout of its own for a kind; the rest as the screen says.
    let kinds: Look = from_value(json!({"id": "l", "name": "L", "screens": {"room": {
        "layout": "full", "kinds": {"song": "lower", "media": "title", "countdown": "title", "blank": "full"}}}}))
    .unwrap();
    assert_eq!(
        from_value::<Look>(to_value(&kinds).unwrap()).unwrap(),
        kinds
    );
}

#[test]
fn lay_05_choosing_a_look_changes_every_screen_and_keeps_the_place() {
    let mut desk = Desk::new("service");
    desk.run(Command::Go).unwrap();
    desk.run(Command::Go).unwrap();
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.screens(), ["a C", "a C | A"]);
    let (live, next) = (desk.show.live().clone(), desk.show.next());
    desk.choose("sermon");
    assert_eq!(
        desk.screens(),
        ["-", "a C | A"],
        "the room is not in the sermon's look"
    );
    assert_eq!(desk.show.live(), &live);
    assert_eq!(desk.show.next(), next);
    assert_eq!(desk.show.look(), "sermon");
    desk.choose("service");
    assert_eq!(desk.screens(), ["a C", "a C | A"]);
}

#[test]
fn lay_05_a_chosen_look_stays_until_another_or_another_service() {
    let mut desk = Desk::new("service");
    desk.run(Command::Go).unwrap();
    desk.choose("sermon");
    // Over items.
    desk.run(Command::Go).unwrap();
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.screens(), ["-", "a C | A"]);
    // An edit of the same service keeps it.
    desk.run(Command::SetService(service("sunday", "service")))
        .unwrap();
    desk.run(Command::Back).unwrap();
    assert_eq!(desk.screens(), ["-", "a V1 | A"]);
    // Another service brings its own, with its first live command; until then the screens keep the chosen one.
    desk.run(Command::SetService(service("evening", "service")))
        .unwrap();
    assert_eq!(desk.show.look(), "sermon", "the look on the screens");
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.show.look(), "service");
    assert_eq!(desk.screens(), ["hello 1", "hello 1 | Hello"]);
}

#[test]
fn lay_05_the_look_named_is_the_one_on_the_screens() {
    // Without a look chosen: two services that name different looks.
    let mut desk = Desk::new("service");
    desk.run(Command::Go).unwrap();
    desk.run(Command::SetService(service("evening", "sermon")))
        .unwrap();
    assert_eq!(desk.screens(), ["hello 1", "hello 1 | Hello"]);
    assert_eq!(desk.show.look(), "service", "what the screens show");
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.screens(), ["-", "hello 1 | Hello"]);
    assert_eq!(desk.show.look(), "sermon");
}

#[test]
fn lay_05_a_look_chosen_after_another_service_is_opened_comes_with_its_first_go() {
    let mut desk = Desk::new("service");
    desk.run(Command::Go).unwrap();
    desk.run(Command::SetService(service("evening", "service")))
        .unwrap();
    desk.choose("sermon");
    assert_eq!(
        desk.screens(),
        ["-", "hello 1 | Hello"],
        "at once, on what is on"
    );
    desk.run(Command::Go).unwrap();
    assert_eq!(
        desk.screens(),
        ["-", "hello 1 | Hello"],
        "and in the new service"
    );
    assert_eq!(desk.show.look(), "sermon");
}

#[test]
fn lay_05_a_look_chosen_before_the_first_go_stays_after_a_start() {
    let mut desk = Desk::new("service");
    desk.choose("sermon");
    let mut desk = started_again(&desk);
    assert_eq!(desk.show.look(), "sermon");
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.screens(), ["-", "hello 1 | Hello"]);
}

#[test]
fn lay_05_a_look_chosen_in_another_service_does_not_come_back_with_it() {
    let mut desk = Desk::new("service");
    desk.choose("sermon");
    desk.run(Command::Go).unwrap();
    desk.run(Command::SetService(service("evening", "service")))
        .unwrap();
    desk.run(Command::Go).unwrap();
    desk.run(Command::SetService(service("sunday", "service")))
        .unwrap();
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.show.look(), "service");
    assert_eq!(desk.screens(), ["hello 1", "hello 1 | Hello"]);
}

#[test]
fn lay_05_a_look_chosen_before_anything_is_live_comes_with_the_first_go() {
    let mut desk = Desk::new("service");
    desk.choose("sermon");
    assert_eq!(desk.screens(), ["-", "-"]);
    assert_eq!(desk.show.live().slide, None);
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.screens(), ["-", "hello 1 | Hello"]);
}

#[test]
fn lay_05_a_look_that_does_not_exist_is_refused_and_changes_nothing() {
    let mut desk = Desk::new("service");
    desk.run(Command::Go).unwrap();
    let before = (
        desk.screens(),
        desk.show.next(),
        desk.show.look().to_string(),
    );
    assert_eq!(
        desk.run(Command::ChooseLook("nope".into())),
        Err(CoreError::NoLook("nope".into()))
    );
    assert_eq!(
        (
            desk.screens(),
            desk.show.next(),
            desk.show.look().to_string()
        ),
        before
    );
}

#[test]
fn lay_05_an_edited_look_waits_for_a_live_command() {
    let mut desk = Desk::new("service");
    desk.run(Command::Go).unwrap();
    let mut look = library().looks["service"].clone();
    look.screens.insert("room".into(), "title".into());
    desk.run(Command::SetLook(look)).unwrap();
    assert_eq!(
        desk.on("room"),
        "hello 1",
        "ENG-02: an edit reaches no screen"
    );
    desk.choose("service");
    assert_eq!(desk.on("room"), "Hello");
}

#[test]
fn lay_05_choosing_a_look_leaves_an_edited_song_as_it_is_on_screen() {
    let mut desk = Desk::new("service");
    desk.run(Command::Go).unwrap();
    desk.run(Command::Go).unwrap();
    let mut song = library().songs["a"].clone();
    song.parts[0].text = "a V1 edited".into();
    desk.run(Command::SetSong(song)).unwrap();
    desk.choose("sermon");
    assert_eq!(
        desk.on("stream"),
        "a V1 | A",
        "LIV-09: an edit of what is live waits"
    );
}

/// The show as a file that was saved and read again holds it, after a start.
fn started_again(desk: &Desk) -> Desk {
    let saved = serde_json::to_string(&(desk.show.service(), desk.show.air())).unwrap();
    let (service, air) = serde_json::from_str(&saved).unwrap();
    Desk {
        show: Show::restore(library(), service, air).unwrap(),
        now: 0,
    }
}

#[test]
fn lay_05_the_chosen_look_stays_after_a_start() {
    let mut desk = Desk::new("service");
    desk.run(Command::Go).unwrap();
    desk.choose("sermon");
    let mut desk = started_again(&desk);
    assert_eq!(desk.show.look(), "sermon");
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.screens(), ["-", "a V1 | A"]);
}

#[test]
fn lay_05_choosing_a_look_is_a_live_command_that_takes_the_black_of_a_start_away() {
    let mut desk = Desk::new("service");
    desk.run(Command::Go).unwrap();
    let mut desk = started_again(&desk);
    assert!(desk.show.live().after_start());
    desk.choose("sermon");
    assert!(!desk.show.live().after_start());
    assert_eq!(desk.screens(), ["-", "hello 1 | Hello"]);
}

#[test]
fn lay_05_the_look_is_the_services_until_one_is_chosen() {
    let desk = Desk::new("service");
    assert_eq!(desk.show.look(), "service");
    let names: Vec<(&str, &str)> = desk
        .show
        .looks()
        .map(|l| (l.id.as_str(), l.name.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            ("kinds", "Kinds"),
            ("sermon", "Sermon"),
            ("service", "Service")
        ]
    );
}

#[test]
fn lay_05_kinds_and_layers_have_these_names() {
    let look: Value = to_value(
        from_value::<Look>(
            json!({"id": "l", "name": "L", "screens": {"room": {"layout": "full",
            "kinds": {"song": "a", "slides": "b", "media": "c", "countdown": "d", "blank": "e"},
            "layers": ["slide"]}}}),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(look["screens"]["room"]["layers"], json!(["slide"]));
    assert_eq!(look["screens"]["room"]["kinds"]["countdown"], "d");
}

#[test]
fn lay_05_a_look_chosen_while_another_service_is_open_stays_on_back() {
    let mut desk = Desk::new("service");
    desk.run(Command::Go).unwrap();
    desk.run(Command::Go).unwrap();
    desk.run(Command::SetService(service("evening", "service")))
        .unwrap();
    desk.choose("sermon");
    desk.run(Command::Back).unwrap();
    assert_eq!(
        desk.screens(),
        ["-", "hello 1 | Hello"],
        "still the chosen look"
    );
    assert_eq!(desk.show.look(), "sermon");
    // And the first Go in the service that was opened brings it too.
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.screens(), ["-", "hello 1 | Hello"]);
    assert_eq!(desk.show.look(), "sermon");
}

#[test]
fn lay_05_a_chosen_look_that_is_gone_gives_way_to_the_services_own() {
    let mut desk = Desk::new("service");
    desk.choose("sermon");
    desk.run(Command::Go).unwrap();
    desk.run(Command::RemoveLook("sermon".into())).unwrap();
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.screens(), ["a V1", "a V1 | A"]);
    assert_eq!(desk.show.look(), "service");
    // Also after a start with a library that lacks it.
    let mut desk = Desk::new("service");
    desk.choose("sermon");
    let saved = serde_json::to_string(&(desk.show.service(), desk.show.air())).unwrap();
    let (service, air) = serde_json::from_str(&saved).unwrap();
    let mut library = library();
    library.looks.remove("sermon");
    let mut show = Show::restore(library, service, air).unwrap();
    assert_eq!(show.look(), "service");
    show.apply(1000, Command::Go).unwrap();
    assert!(show.scene("room").unwrap().slide.is_some());
}

#[test]
fn eng_08_a_save_of_the_first_build_with_a_look_chosen_is_read() {
    let mut desk = Desk::new("service");
    desk.run(Command::Go).unwrap();
    desk.choose("sermon");
    let mut air = to_value(desk.show.air()).unwrap();
    // As the build of #32 wrote it: one service.
    air["chosen"] = json!({"service": "sunday", "look": "sermon"});
    let air = from_value(air).unwrap();
    let mut show = Show::restore(library(), service("sunday", "service"), air).unwrap();
    assert_eq!(
        show.live().slide,
        desk.show.live().slide,
        "the place is kept"
    );
    show.apply(1000, Command::Go).unwrap();
    assert_eq!(show.look(), "sermon");
    assert!(show.scene("room").unwrap().slide.is_none());
}
