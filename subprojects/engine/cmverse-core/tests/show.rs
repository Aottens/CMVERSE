//! The running service: live commands (LIV-01, 02, 04, 05, the core's half) and all that must leave the
//! screens alone (ENG-02).

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Command, CoreError, Item, Library, Scene, Service, Show, Song};
use serde_json::{from_value, json, Value};

/// Parts whose text is their label, so a test reads as what is on the screen.
fn song(id: &str, parts: &str, standard: &str) -> Song {
    let parts: Vec<Value> = parts
        .split_whitespace()
        .map(|l| json!({"label": l, "text": format!("{id} {l}")}))
        .collect();
    from_value(
        json!({"id": id, "title": id, "parts": parts, "arrangements": {"Standard": standard}}),
    )
    .unwrap()
}

fn library() -> Library {
    let mut library: Library = from_value(json!({
        "layouts": {
            "full": {"id": "full", "name": "Full", "width": 100, "height": 50,
                "boxes": [{"x": 0, "y": 0, "w": 100, "h": 50, "content": "slide"}]},
            "lower": {"id": "lower", "name": "Lower", "width": 100, "height": 50,
                "boxes": [{"x": 0, "y": 40, "w": 100, "h": 10, "content": "slide"},
                          {"x": 0, "y": 0, "w": 100, "h": 10, "content": "title"}]}
        },
        "looks": {"look": {"id": "look", "name": "Service", "screens": {"room": "full", "stream": "lower"}}}
    }))
    .unwrap();
    for s in [
        song("a", "V1 C V2 B", "V1 C V2 C"),
        song("b", "V1 C", ""),
        song("empty", "", ""),
    ] {
        library.songs.insert(s.id.clone(), s);
    }
    library
}

fn service(id: &str, items: Value) -> Service {
    from_value(json!({"id": id, "name": id, "look": "look", "items": items})).unwrap()
}

/// Headings and items without slides at every place where Go and Back can meet them.
fn sunday() -> Service {
    service(
        "sunday",
        json!([
            {"id": "h1", "kind": "heading", "title": "Start"},
            {"id": "hello", "kind": "slides", "title": "Hello", "slides": ["hello 1", "hello 2"]},
            {"id": "h2", "kind": "heading", "title": "Songs"},
            {"id": "gone", "kind": "song", "song": "not in the library"},
            {"id": "none", "kind": "song", "song": "empty"},
            {"id": "a", "kind": "song", "song": "a"},
            {"id": "b", "kind": "song", "song": "b"},
            {"id": "h3", "kind": "heading", "title": "End"}
        ]),
    )
}

const ORDER: [&str; 8] = [
    "hello 1", "hello 2", "a V1", "a C", "a V2", "a C", "b V1", "b C",
];

/// A show with a clock that goes a second per command, so only the LIV-05 tests meet the guard.
struct Desk {
    show: Show,
    now: u64,
}

impl Desk {
    fn new(library: Library, service: Service) -> Desk {
        Desk {
            show: Show::new(library, service).unwrap(),
            now: 0,
        }
    }
    fn sunday() -> Desk {
        Desk::new(library(), sunday())
    }
    fn run(&mut self, command: Command) -> Result<(), CoreError> {
        self.now += 1000;
        self.show.apply(self.now, command)
    }
    fn go(&mut self) -> String {
        self.run(Command::Go).unwrap();
        self.room()
    }
    fn back(&mut self) -> String {
        self.run(Command::Back).unwrap();
        self.room()
    }
    fn part(&mut self, label: &str) -> String {
        self.run(to_part(label)).unwrap();
        self.room()
    }
    fn at(item: &str, index: usize) -> Desk {
        let mut desk = Desk::sunday();
        desk.run(to_slide(item, index)).unwrap();
        desk
    }
    fn room(&self) -> String {
        let scene = self.show.scene("room").unwrap();
        scene
            .slide
            .map_or_else(|| "-".into(), |l| l.boxes[0].text.clone())
    }
    fn scenes(&self) -> Vec<Result<Scene, CoreError>> {
        ["room", "stream", "stage"]
            .map(|s| self.show.scene(s))
            .into()
    }
    /// A command that must be refused and leave every screen and the next slide as they were.
    fn refused(&mut self, command: Command) -> CoreError {
        let before = (self.scenes(), self.show.next());
        let error = self.run(command).unwrap_err();
        assert_eq!((self.scenes(), self.show.next()), before);
        error
    }
}

fn to_slide(item: &str, index: usize) -> Command {
    Command::ToSlide {
        item: item.into(),
        index,
    }
}

fn to_part(label: &str) -> Command {
    Command::ToPart(label.parse().unwrap())
}

// LIV-01

#[test]
fn liv_01_go_walks_the_service_over_headings_and_items_without_slides() {
    let mut desk = Desk::sunday();
    assert_eq!(desk.room(), "-");
    for want in ORDER {
        assert_eq!(desk.go(), want);
    }
}

#[test]
fn liv_01_after_the_last_slide_the_screens_stay() {
    let mut desk = Desk::at("b", 1);
    assert_eq!(desk.refused(Command::Go), CoreError::LastSlide);
    // An edit does not slip through with a Go that brings nothing.
    let mut edited = song("b", "V1 C", "");
    edited.parts[1].text = "new".into();
    desk.run(Command::SetSong(edited)).unwrap();
    assert_eq!(desk.refused(Command::Go), CoreError::LastSlide);
    assert_eq!(desk.room(), "b C");
    // A longer service goes on from there.
    let mut longer = sunday();
    longer.items.push(
        from_value(json!({"id": "bye", "kind": "slides", "title": "", "slides": ["bye"]})).unwrap(),
    );
    desk.run(Command::SetService(longer)).unwrap();
    assert_eq!(desk.go(), "bye");
}

#[test]
fn liv_01_a_service_without_slides_is_said() {
    for items in [
        json!([]),
        json!([{"id": "h", "kind": "heading", "title": "Only this"}]),
    ] {
        let mut desk = Desk::new(library(), service("s", items));
        assert_eq!(desk.refused(Command::Go), CoreError::NoSlides);
        assert_eq!(desk.refused(Command::Back), CoreError::FirstSlide);
        assert_eq!(desk.room(), "-");
    }
}

#[test]
fn liv_01_what_go_brings_is_known_before() {
    let mut desk = Desk::sunday();
    loop {
        let next = desk.show.next();
        match desk.run(Command::Go) {
            Ok(()) => assert_eq!(desk.show.live().slide, Some(next.unwrap())),
            Err(e) => {
                assert_eq!(next, Err(e));
                break;
            }
        }
    }
}

#[test]
fn liv_01_go_follows_the_service_as_it_is_now() {
    let mut desk = Desk::at("hello", 1);
    let mut moved = sunday();
    let b = moved.items.remove(6);
    moved.items.insert(2, b);
    desk.run(Command::SetService(moved)).unwrap();
    assert_eq!(desk.room(), "hello 2");
    assert_eq!(desk.go(), "b V1");
}

#[test]
fn liv_01_go_finds_its_place_in_an_arrangement_that_changed() {
    // (live slide of V1 C V2 C, the new arrangement, what Go brings)
    for (index, standard, want) in [
        (2, "V1 V2 C", "a C"),      // a part before it went out: no chorus is missed
        (1, "B V1 C V2 C", "a V2"), // a part came in before it: nothing is sung again
        (2, "V1 C C", "a C"),       // the live part itself went out
        (3, "V1 C V2 B", "a B"),    // the live one was the second chorus
        (3, "V1 C V2", "b V1"),     // and the last slide
        (3, "V1 C", "b V1"),
    ] {
        let mut desk = Desk::at("a", index);
        desk.run(Command::SetSong(song("a", "V1 C V2 B", standard)))
            .unwrap();
        assert_eq!(desk.go(), want, "{index} in {standard}");
    }
}

#[test]
fn liv_01_an_opened_service_starts_at_its_first_slide() {
    let mut desk = Desk::at("a", 1);
    // The same item id as the live one, in another service.
    let other = service(
        "other",
        json!([
        {"id": "x", "kind": "slides", "title": "", "slides": ["x"]}, {"id": "a", "kind": "song", "song": "b"}]),
    );
    desk.run(Command::SetService(other)).unwrap();
    assert_eq!(desk.room(), "a C");
    assert_eq!(desk.go(), "x");
    assert_eq!(desk.go(), "b V1");
}

#[test]
fn liv_01_a_look_that_is_gone_is_said_and_the_screens_stay() {
    let mut desk = Desk::at("a", 0);
    desk.run(Command::RemoveLook("look".into())).unwrap();
    assert_eq!(desk.refused(Command::Go), CoreError::NoLook("look".into()));
    assert_eq!(desk.room(), "a V1");
}

// LIV-02

#[test]
fn liv_02_any_slide_of_the_service_and_go_goes_on_there() {
    let mut desk = Desk::sunday();
    desk.run(to_slide("a", 2)).unwrap();
    assert_eq!(desk.room(), "a V2");
    assert_eq!(desk.go(), "a C");
    desk.run(to_slide("hello", 0)).unwrap();
    assert_eq!(desk.room(), "hello 1");
    assert_eq!(desk.go(), "hello 2");
}

#[test]
fn liv_02_a_slide_that_does_not_exist_changes_nothing() {
    for mut desk in [Desk::sunday(), Desk::at("a", 1)] {
        assert_eq!(desk.refused(to_slide("nobody", 0)), CoreError::NoItem);
        for item in ["a", "h1", "gone", "none"] {
            assert_eq!(
                desk.refused(to_slide(item, 4)),
                CoreError::NoSlide,
                "{item}"
            );
        }
    }
}

#[test]
fn liv_02_a_part_key_goes_to_the_nearest_one_and_go_goes_on_there() {
    // The song is V1 C V2 C. (live slide, key, what is on, what Go brings)
    for (index, key, on, then) in [
        (0, "C", "a C", "a V2"), // the first chorus after the live slide
        (2, "C", "a C", "b V1"), // the second one
        (1, "C", "a C", "a V2"), // the live one again
        (3, "C", "a C", "b V1"),
        (3, "V1", "a V1", "a C"), // only before it
        (3, "v2", "a V2", "a C"),
        (2, "C1", "a C", "b V1"), // C and C1 are one part
    ] {
        let mut desk = Desk::at("a", index);
        assert_eq!(desk.part(key), on, "{key} at {index}");
        assert_eq!(desk.go(), then, "Go after {key} at {index}");
    }
}

#[test]
fn liv_02_a_part_before_the_live_slide_is_the_last_one_sung() {
    let mut library = library();
    library
        .songs
        .insert("a".into(), song("a", "V1 C V2 B", "V1 C V2 C B"));
    let mut desk = Desk::new(library, sunday());
    desk.run(to_slide("a", 4)).unwrap();
    assert_eq!(desk.part("C"), "a C");
    assert_eq!(desk.go(), "a B");
}

#[test]
fn liv_02_a_part_outside_the_arrangement_keeps_the_place() {
    let mut desk = Desk::at("a", 1);
    assert_eq!(desk.part("B"), "a B");
    assert_eq!(desk.go(), "a V2");
    let mut desk = Desk::at("a", 1);
    desk.part("B");
    assert_eq!(desk.part("B"), "a B");
    assert_eq!(desk.back(), "a C");
    desk.part("B");
    assert_eq!(desk.part("C"), "a C");
    assert_eq!(desk.go(), "a V2");
}

#[test]
fn liv_02_a_part_that_does_not_exist_changes_nothing() {
    assert_eq!(Desk::sunday().refused(to_part("C")), CoreError::NoSong);
    assert_eq!(
        Desk::at("hello", 0).refused(to_part("C")),
        CoreError::NoSong
    );
    let v7 = "V7".parse().unwrap();
    assert_eq!(
        Desk::at("a", 1).refused(Command::ToPart(v7)),
        CoreError::NoPart(v7)
    );
}

#[test]
fn liv_02_a_part_of_the_live_song_also_when_another_service_is_open() {
    let mut desk = Desk::at("a", 2);
    desk.run(Command::SetService(service(
        "other",
        json!([
        {"id": "x", "kind": "slides", "title": "", "slides": ["x"]}]),
    )))
    .unwrap();
    assert_eq!(desk.part("C"), "a C");
    assert_eq!(desk.back(), "a V2");
    assert_eq!(desk.go(), "x");
}

// LIV-04

#[test]
fn liv_04_back_walks_the_same_way_over_items() {
    let mut desk = Desk::at("b", 1);
    for want in ORDER.iter().rev().skip(1) {
        assert_eq!(desk.back(), *want);
    }
    assert_eq!(desk.refused(Command::Back), CoreError::FirstSlide);
    assert_eq!(desk.room(), "hello 1");
}

#[test]
fn liv_04_back_before_anything_is_live_brings_nothing() {
    let mut desk = Desk::sunday();
    assert_eq!(desk.refused(Command::Back), CoreError::FirstSlide);
    assert_eq!(desk.room(), "-");
}

#[test]
fn liv_04_back_takes_back_a_go() {
    let mut desk = Desk::at("a", 3);
    assert_eq!(desk.go(), "b V1");
    assert_eq!(desk.back(), "a C");
    assert_eq!(desk.go(), "b V1");
}

// LIV-05

#[test]
fn liv_05_a_second_go_within_150_ms_is_ignored() {
    let mut desk = Desk::sunday();
    let mut go = |now| {
        desk.show.apply(now, Command::Go).unwrap();
        desk.room()
    };
    assert_eq!(go(10_000), "hello 1");
    assert_eq!(go(10_000), "hello 1");
    assert_eq!(go(10_149), "hello 1");
    // Counted from the first, not from the ignored one.
    assert_eq!(go(10_151), "hello 2");
    assert_eq!(go(10_300), "hello 2");
    assert_eq!(go(10_302), "a V1");
}

#[test]
fn liv_05_an_ignored_go_changes_nothing_at_all() {
    let mut desk = Desk::sunday();
    desk.show.apply(0, Command::Go).unwrap();
    let mut edited = sunday();
    edited.items[1] = from_value(
        json!({"id": "hello", "kind": "slides", "title": "", "slides": ["new 1", "new 2"]}),
    )
    .unwrap();
    desk.show.apply(1, Command::SetService(edited)).unwrap();
    desk.show.apply(2, Command::Go).unwrap();
    assert_eq!(desk.room(), "hello 1");
}

#[test]
fn liv_05_only_go_is_guarded() {
    let mut desk = Desk::sunday();
    desk.show.apply(0, Command::Go).unwrap();
    desk.show.apply(1, to_slide("a", 0)).unwrap();
    desk.show.apply(2, to_part("V2")).unwrap();
    desk.show.apply(3, Command::Back).unwrap();
    desk.show.apply(4, Command::Back).unwrap();
    assert_eq!(desk.room(), "a V1");
}

#[test]
fn liv_05_the_time_is_a_setting_and_0_turns_it_off() {
    let mut desk = Desk::sunday();
    desk.run(Command::SetGoGuard(0)).unwrap();
    for want in ORDER {
        desk.show.apply(5, Command::Go).unwrap();
        assert_eq!(desk.room(), want);
    }
    let mut desk = Desk::sunday();
    desk.run(Command::SetGoGuard(500)).unwrap();
    for (now, want) in [(5000, "hello 1"), (5499, "hello 1"), (5501, "hello 2")] {
        desk.show.apply(now, Command::Go).unwrap();
        assert_eq!(desk.room(), want);
    }
    // A typing error must not take Go away.
    assert_eq!(
        desk.refused(Command::SetGoGuard(150_000)),
        CoreError::GoGuard
    );
}

#[test]
fn liv_05_a_clock_that_starts_again_does_not_block_go() {
    let mut desk = Desk::sunday();
    desk.show.apply(1_000_000, Command::Go).unwrap();
    desk.show.apply(3, Command::Go).unwrap();
    assert_eq!(desk.room(), "hello 2");
}

// ENG-02

/// Every command that is not live, each as an edit of what is on the screens. A new command does not compile
/// here until somebody has said which of the two it is.
fn not_live() -> Vec<Command> {
    let mut louder = song("a", "V1 C V2 B", "C");
    louder.title = "Another title".into();
    louder
        .parts
        .iter_mut()
        .for_each(|p| p.text = "edited".into());
    let mut layouts = library().layouts;
    layouts.values_mut().for_each(|l| l.boxes.clear());
    let mut look = library().looks["look"].clone();
    look.screens = [("room".into(), "lower".into())].into();
    let mut edited = sunday();
    edited.look = "another".into();
    edited.items.reverse();
    let mut all = vec![
        Command::SetSong(louder),
        Command::SetSong(song("new", "V1", "")),
        Command::RemoveSong("a".into()),
        Command::SetLook(look),
        Command::RemoveLook("look".into()),
        // SVC-03: the live item too is moved.
        add(json!({"id": "new", "kind": "blank"}), None),
        move_to("a", None),
        Command::RemoveItem("h2".into()),
        Command::SetService(edited),
        Command::SetService(service("sunday 2", json!([]))),
        Command::SetGoGuard(0),
    ];
    all.extend(layouts.into_values().map(Command::SetLayout));
    all.extend(["full", "lower"].map(|l| Command::RemoveLayout(l.into())));
    for command in &all {
        match command {
            Command::Go
            | Command::Back
            | Command::ToSlide { .. }
            | Command::ToPart(_)
            | Command::ChooseLook(_)
            | Command::ClearSlide
            | Command::ClearAll
            | Command::Restore
            | Command::Black(_)
            | Command::UpdateLive
            | Command::ShowSong(_) => {
                panic!("live")
            }
            Command::SetSong(_)
            | Command::RemoveSong(_)
            | Command::SetLayout(_)
            | Command::RemoveLayout(_)
            | Command::SetLook(_)
            | Command::RemoveLook(_)
            | Command::SetService(_)
            | Command::AddItem { .. }
            | Command::MoveItem { .. }
            | Command::RemoveItem(_)
            | Command::SetGoGuard(_) => {}
        }
    }
    all
}

#[test]
fn eng_02_no_other_command_changes_a_screen() {
    // Alone, from before the first slide, on a slide, and on a part outside the arrangement.
    let mut aside = Desk::at("a", 1);
    aside.part("B");
    for desk in [
        Desk::sunday(),
        Desk::at("hello", 0),
        Desk::at("a", 1),
        aside,
    ] {
        let before = desk.scenes();
        for command in not_live() {
            let mut desk = Desk {
                show: desk.show.clone(),
                now: desk.now,
            };
            desk.run(command.clone()).unwrap();
            assert_eq!(desk.scenes(), before, "{command:?}");
        }
    }
    // And all of them after each other.
    let mut desk = Desk::at("a", 1);
    let before = desk.scenes();
    for command in not_live() {
        desk.run(command.clone()).unwrap();
        assert_eq!(desk.scenes(), before, "{command:?}");
    }
}

#[test]
fn eng_02_an_edit_of_the_live_song_waits_for_go() {
    let mut desk = Desk::at("a", 0);
    let mut edited = song("a", "V1 C V2 B", "V1 C V2 C");
    edited
        .parts
        .iter_mut()
        .for_each(|p| p.text.push_str(" edited"));
    desk.run(Command::SetSong(edited)).unwrap();
    assert_eq!(desk.room(), "a V1");
    assert_eq!(desk.go(), "a C edited");
    assert_eq!(desk.back(), "a V1 edited");
}

#[test]
fn eng_02_an_edited_layout_and_look_wait_for_go() {
    let mut desk = Desk::at("a", 0);
    let mut full = library().layouts["full"].clone();
    full.boxes[0].x = 7.0;
    desk.run(Command::SetLayout(full)).unwrap();
    let x = |desk: &Desk| desk.show.scene("room").unwrap().slide.unwrap().boxes[0].x;
    assert_eq!(x(&desk), 0.0);
    desk.go();
    assert_eq!(x(&desk), 7.0);
}

#[test]
fn eng_02_a_layout_that_is_gone_touches_only_its_own_screen() {
    let mut desk = Desk::at("a", 0);
    desk.run(Command::RemoveLayout("lower".into())).unwrap();
    desk.go();
    assert_eq!(desk.room(), "a C");
    let error = desk.show.scene("stream").unwrap_err();
    assert_eq!(
        error,
        CoreError::NoLayout {
            screen: "stream".into(),
            layout: "lower".into()
        }
    );
}

#[test]
fn eng_02_a_live_song_that_is_deleted_is_sung_to_its_end() {
    let mut desk = Desk::at("a", 0);
    desk.run(Command::RemoveSong("a".into())).unwrap();
    for want in ["a C", "a V2", "a C", "b V1"] {
        assert_eq!(desk.go(), want);
    }
    assert_eq!(desk.back(), "hello 2");
}

// SVC-03, the part that Go needs: without its item the live slide has no place to go on from.

#[test]
fn svc_03_the_live_item_is_not_removed() {
    let mut without = sunday();
    without.items.retain(|i| i.id != "a");
    let mut other_song = sunday();
    other_song.items[5] = from_value(json!({"id": "a", "kind": "song", "song": "b"})).unwrap();
    let mut desk = Desk::at("a", 1);
    assert_eq!(
        desk.refused(Command::SetService(without.clone())),
        CoreError::LiveItem
    );
    assert_eq!(
        desk.refused(Command::SetService(other_song)),
        CoreError::LiveItem
    );
    // Another arrangement is an edit of the item, not another item.
    let mut short = sunday();
    short.items[5] =
        from_value(json!({"id": "a", "kind": "song", "song": "a", "arrangement": "Short"}))
            .unwrap();
    desk.run(Command::SetService(short)).unwrap();
    // Not live any more: it may go.
    desk.run(to_slide("b", 0)).unwrap();
    desk.run(Command::SetService(without)).unwrap();
}

#[test]
fn svc_01_two_items_with_one_id_are_refused() {
    // Go would find the first of them again and again.
    let twice = service(
        "s",
        json!([{"id": "x", "kind": "song", "song": "a"}, {"id": "x", "kind": "song", "song": "b"}]),
    );
    assert_eq!(
        Show::new(library(), twice.clone()).err(),
        Some(CoreError::DoubleItem("x".into()))
    );
    assert_eq!(
        Desk::sunday().refused(Command::SetService(twice)),
        CoreError::DoubleItem("x".into())
    );
}

#[test]
fn eng_02_the_same_commands_give_the_same_show() {
    let run = || {
        let mut desk = Desk::sunday();
        for command in [
            Command::Go,
            Command::Go,
            to_slide("a", 2),
            to_part("B"),
            Command::Go,
            Command::Back,
        ] {
            desk.run(command).unwrap();
        }
        desk.scenes()
    };
    assert_eq!(run(), run());
}

#[test]
fn liv_01_a_service_opens_without_its_look_and_go_says_so() {
    let mut library = library();
    let look = library.looks.remove("look").unwrap();
    let mut desk = Desk::new(library, sunday());
    assert_eq!(desk.refused(Command::Go), CoreError::NoLook("look".into()));
    assert_eq!(desk.room(), "-");
    desk.run(Command::SetLook(look)).unwrap();
    assert_eq!(desk.go(), "hello 1");
}

#[test]
fn liv_02_a_part_outside_the_arrangement_whose_place_is_edited_away() {
    for (command, want) in [(Command::Go, "a V2"), (Command::Back, "a V1")] {
        let mut desk = Desk::at("a", 1);
        desk.part("B");
        let edited = song("a", "V1 C V2 B", "V1 V2");
        desk.run(Command::SetSong(edited)).unwrap();
        desk.run(command).unwrap();
        assert_eq!(desk.room(), want);
    }
}

#[test]
fn liv_05_the_longest_time_is_2_seconds() {
    let mut desk = Desk::sunday();
    desk.run(Command::SetGoGuard(2000)).unwrap();
    assert_eq!(desk.refused(Command::SetGoGuard(2001)), CoreError::GoGuard);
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
fn eng_08_after_a_start_the_place_is_there_and_the_screens_are_black() {
    for (item, index, next) in [("hello", 0, "hello 2"), ("a", 3, "b V1")] {
        let before = Desk::at(item, index);
        let mut desk = started_again(&before);
        assert_eq!(desk.show.live().slide, before.show.live().slide);
        assert!(desk.show.live().after_start());
        assert_eq!(desk.show.next(), before.show.next());
        for scene in desk.scenes() {
            assert_eq!(scene, Ok(Scene::default()));
        }
        // Go brings the next slide as it would have (LIV-06), on every screen.
        assert_eq!(desk.go(), next);
        assert!(!desk.show.live().after_start());
        let mut without = before;
        without.go();
        assert_eq!(desk.scenes(), without.scenes());
    }
}

#[test]
fn eng_08_any_live_command_takes_the_black_away_and_a_refused_one_does_not() {
    let mut desk = started_again(&Desk::at("a", 2));
    assert_eq!(desk.refused(to_part("B4")), {
        CoreError::NoPart("B4".parse().unwrap())
    });
    for edit in not_live() {
        let _ = desk.run(edit);
        assert_eq!(desk.room(), "-");
    }
    let mut desk = started_again(&Desk::at("a", 2));
    assert_eq!(desk.back(), "a C");
    let mut desk = started_again(&Desk::at("a", 2));
    assert_eq!(desk.part("V2"), "a V2");
    let mut desk = started_again(&Desk::at("b", 1));
    assert_eq!(desk.refused(Command::Go), CoreError::LastSlide);
    // The slide that was on comes back with a click.
    desk.run(to_slide("b", 1)).unwrap();
    assert_eq!(desk.room(), "b C");
    // And a start while it is still black leaves the place alone.
    let desk = started_again(&started_again(&Desk::at("a", 2)));
    assert_eq!(
        desk.show.live(),
        started_again(&Desk::at("a", 2)).show.live()
    );
}

#[test]
fn eng_08_before_the_first_go_there_is_nothing_to_cover() {
    let mut desk = started_again(&Desk::sunday());
    assert!(!desk.show.live().after_start());
    assert_eq!(desk.go(), "hello 1");
}

#[test]
fn eng_08_the_copy_the_screens_draw_from_is_saved_too() {
    // The live song is gone from the library after the start: it is sung to its end.
    let air = Desk::at("a", 1).show.air().clone();
    let mut gone = library();
    gone.songs.remove("a");
    let mut desk = Desk {
        show: Show::restore(gone, sunday(), air).unwrap(),
        now: 0,
    };
    assert_eq!(desk.go(), "a V2");
}

#[test]
fn eng_08_a_saved_place_that_cannot_be_is_an_error() {
    let saved = serde_json::to_value(Desk::at("a", 1).show.air()).unwrap();
    for (key, value) in [("item", json!("nowhere")), ("index", json!(99))] {
        let mut air = saved.clone();
        air["live"]["slide"][key] = value;
        let air = from_value(air).unwrap();
        assert!(Show::restore(library(), sunday(), air).is_err(), "{key}");
    }
    let twice = json!([{"id": "x", "kind": "heading", "title": ""}, {"id": "x", "kind": "heading", "title": ""}]);
    let air = from_value(saved).unwrap();
    assert!(Show::restore(library(), service("sunday", twice), air).is_err());
}

#[test]
fn eng_04_what_comes_is_what_go_brings_on_every_screen() {
    let mut desk = Desk::sunday();
    let mut changed = library();
    changed
        .songs
        .insert("a".into(), song("a", "V1 V3", "V1 V3"));
    for (n, text) in ORDER.iter().enumerate() {
        if n == 3 {
            // An edit is in what comes, not in what is on.
            let before = desk.scenes();
            desk.run(Command::SetSong(changed.songs["a"].clone()))
                .unwrap();
            assert_eq!(desk.scenes(), before);
            assert_eq!(ahead(&desk)[0], Ok("a V3".into()));
            desk.run(Command::SetSong(library().songs["a"].clone()))
                .unwrap();
        }
        let coming = desk.show.ahead().unwrap();
        assert_eq!(coming.screens().collect::<Vec<_>>(), ["room", "stream"]);
        assert_eq!(ahead(&desk)[0], Ok(text.to_string()));
        let scenes = ["room", "stream", "stage"].map(|s| coming.scene(s));
        desk.go();
        assert_eq!(desk.scenes(), scenes);
    }
    assert_eq!(desk.show.ahead(), Err(CoreError::LastSlide));
}

#[test]
fn eng_04_a_go_that_would_be_refused_has_nothing_to_prepare() {
    let mut desk = Desk::at("a", 0);
    desk.run(Command::RemoveLook("look".into())).unwrap();
    assert_eq!(desk.show.ahead(), Err(CoreError::NoLook("look".into())));
    // A layout that is gone is the trouble of its own screen.
    let mut desk = Desk::at("a", 0);
    desk.run(Command::RemoveLayout("lower".into())).unwrap();
    let texts = ahead(&desk);
    assert_eq!(texts[0], Ok("a C".into()));
    assert!(matches!(texts[1], Err(CoreError::NoLayout { .. })));
}

/// The first text of each screen after the next Go.
fn ahead(desk: &Desk) -> Vec<Result<String, CoreError>> {
    let coming = desk.show.ahead().unwrap();
    coming
        .screens()
        .map(|s| Ok(coming.scene(s)?.slide.unwrap().boxes[0].text.clone()))
        .collect()
}

/// What the app needs to show every part a key can reach, also one the arrangement leaves out.
#[test]
fn liv_02_the_parts_beside_the_arrangement_are_known_with_their_text() {
    let mut library = library();
    library
        .songs
        .insert("twice".into(), song("twice", "V1 B B T", "V1 V1 T Q"));
    let show = Show::new(library, sunday()).unwrap();
    let aside = |content: Value| -> Vec<(String, String)> {
        let item: Item = from_value(content).unwrap();
        let slides = show.aside(&item).into_iter();
        slides
            .map(|s| (s.label.unwrap().to_string(), s.text.to_string()))
            .collect()
    };
    let b = |song: &str| [("B".to_string(), format!("{song} B"))];
    assert_eq!(
        aside(json!({"id": "x", "kind": "song", "song": "a"})),
        b("a")
    );
    // A label is one part, the first of that name: the one its key brings.
    let twice = json!({"id": "x", "kind": "song", "song": "twice"});
    assert_eq!(aside(twice), b("twice"));
    for nothing in [
        json!({"id": "x", "kind": "song", "song": "b"}), // no arrangement: every part is sung
        json!({"id": "x", "kind": "song", "song": "not in the library"}),
        json!({"id": "x", "kind": "slides", "title": "Hello", "slides": ["hello"]}),
        json!({"id": "x", "kind": "heading", "title": "Start"}),
    ] {
        assert_eq!(aside(nothing), []);
    }
}

#[test]
fn ui_07_a_song_has_its_key_and_one_without_says_so() {
    let mut library = library();
    library.songs.get_mut("a").unwrap().key = Some("E♭".into());
    let show = Show::new(library, sunday()).unwrap();
    let keys: Vec<_> = show.service().items.iter().map(|i| show.key(i)).collect();
    let a = keys.iter().flatten().collect::<Vec<_>>();
    assert_eq!(a, [&"E♭"], "{keys:?}");
}

/// SNG-06 calls it the leading screen, normally the room.
#[test]
fn ui_05_one_screen_of_the_live_look_leads() {
    let leads = |leading: Option<&str>, screens: Value| {
        let mut library = library();
        let look = json!({"id": "look", "name": "", "leading": leading, "screens": screens});
        library
            .looks
            .insert("look".into(), from_value(look).unwrap());
        let mut desk = Desk::new(library, sunday());
        assert_eq!(desk.show.leading(), None, "no screens before the first Go");
        desk.run(Command::Go).unwrap();
        desk.show.leading().map(String::from)
    };
    let two = json!({"altar": "full", "room": "full"});
    assert_eq!(leads(Some("room"), two.clone()).as_deref(), Some("room"));
    // Not said, or gone since: the first by name, so that there is always one.
    assert_eq!(leads(None, two.clone()).as_deref(), Some("altar"));
    assert_eq!(leads(Some("gone"), two).as_deref(), Some("altar"));
    assert_eq!(leads(Some("room"), json!({})), None);
}

/// An update of CMVERSE may not lose the library: files from before these keys still open.
#[test]
fn eng_08_a_song_and_a_look_from_before_the_key_and_the_leading_screen_still_open() {
    assert_eq!(library().songs["a"].key, None);
    assert_eq!(library().looks["look"].leading, None);
}

// SVC-01: the kinds of items, SVC-03: editing while live, SVC-13, 14: adding, moving and removing.

fn item(value: Value) -> Item {
    from_value(value).unwrap()
}

fn ids(desk: &Desk) -> Vec<String> {
    desk.show
        .service()
        .items
        .iter()
        .map(|i| i.id.clone())
        .collect()
}

fn add(value: Value, after: Option<&str>) -> Command {
    Command::AddItem {
        item: item(value),
        after: after.map(String::from),
    }
}

fn move_to(id: &str, after: Option<&str>) -> Command {
    Command::MoveItem {
        item: id.into(),
        after: after.map(String::from),
    }
}

/// Every kind of SVC-01. Media and countdown have no slides until MED and LIV-13 are built, so Go passes them by.
fn every_kind() -> Service {
    service(
        "every",
        json!([
            {"id": "h", "kind": "heading", "title": "Start"},
            {"id": "song", "kind": "song", "song": "b", "arrangement": null, "key": "A"},
            {"id": "pile", "kind": "slides", "title": "Pile", "slides": ["pile 1"]},
            {"id": "video", "kind": "media", "title": "Testimony", "file": "testimony.mp4"},
            {"id": "clock", "kind": "countdown", "title": "Countdown", "to": "10:00"},
            {"id": "wait", "kind": "countdown", "title": "Five minutes", "seconds": 300},
            {"id": "blank", "kind": "blank", "title": "Blessing"},
            {"id": "end", "kind": "slides", "title": "End", "slides": ["end 1"]}
        ]),
    )
}

#[test]
fn svc_01_a_service_holds_every_kind() {
    let desk = Desk::new(library(), every_kind());
    let show = &desk.show;
    let titles: Vec<&str> = show.service().items.iter().map(|i| show.title(i)).collect();
    assert_eq!(
        titles,
        [
            "Start",
            "b",
            "Pile",
            "Testimony",
            "Countdown",
            "Five minutes",
            "Blessing",
            "End"
        ]
    );
    let counts: Vec<usize> = show
        .service()
        .items
        .iter()
        .map(|i| show.slides(i).len())
        .collect();
    assert_eq!(counts, [0, 2, 1, 0, 0, 0, 1, 1]);
}

#[test]
fn svc_01_a_blank_shows_the_background_alone_and_go_passes_media_and_countdown_by() {
    let mut desk = Desk::new(library(), every_kind());
    for want in ["b V1", "b C", "pile 1"] {
        assert_eq!(desk.go(), want);
    }
    desk.run(Command::Go).unwrap();
    assert_eq!(desk.show.live().slide.as_ref().unwrap().item, "blank");
    // Nothing of the layout either, not even the title: the background alone.
    for screen in ["room", "stream"] {
        assert_eq!(
            desk.show.scene(screen).unwrap(),
            Scene::default(),
            "{screen}"
        );
    }
    let blank = &desk.show.service().items[6];
    assert_eq!(desk.show.slides(blank)[0].text, "");
    assert_eq!(desk.go(), "end 1");
    assert_eq!(desk.back(), "-");
    assert_eq!(desk.back(), "pile 1");
}

#[test]
fn svc_01_the_key_of_a_song_item_goes_before_the_songs_own() {
    let mut library = library();
    library.songs.get_mut("a").unwrap().key = Some("G".into());
    let desk = Desk::new(
        library,
        service(
            "s",
            json!([
                {"id": "one", "kind": "song", "song": "a", "key": "Bb"},
                {"id": "two", "kind": "song", "song": "a"}
            ]),
        ),
    );
    let items = &desk.show.service().items;
    assert_eq!(desk.show.key(&items[0]), Some("Bb"));
    assert_eq!(desk.show.key(&items[1]), Some("G"));
}

#[test]
fn svc_03_items_are_added_moved_and_removed_while_live_and_the_screens_stay() {
    let mut desk = Desk::at("a", 3);
    let screens = desk.scenes();
    let live = desk.show.live().clone();
    let check = |desk: &Desk| {
        assert_eq!(desk.scenes(), screens);
        assert_eq!(desk.show.live(), &live);
        // The live index still counts in the slides of the item as the app sees it.
        let a = desk
            .show
            .service()
            .items
            .iter()
            .find(|i| i.id == "a")
            .unwrap();
        assert_eq!(desk.show.slides(a)[3].text, "a C");
    };
    let next = |desk: &Desk| desk.show.next().unwrap().item;
    assert_eq!(next(&desk), "b");

    desk.run(add(
        json!({"id": "x", "kind": "slides", "title": "X", "slides": ["x 1"]}),
        Some("a"),
    ))
    .unwrap();
    check(&desk);
    assert_eq!(
        next(&desk),
        "x",
        "what comes next follows the new order at once"
    );

    desk.run(Command::RemoveItem("x".into())).unwrap();
    check(&desk);
    assert_eq!(next(&desk), "b");

    // Moving the live item changes nothing on screen; Go goes on from its new place.
    desk.run(move_to("a", None)).unwrap();
    check(&desk);
    assert_eq!(ids(&desk)[0], "a");
    assert_eq!(desk.go(), "hello 1");
    assert_eq!(desk.back(), "a C");
}

#[test]
fn svc_03_the_live_item_is_not_removed_by_remove() {
    let mut desk = Desk::at("a", 1);
    assert_eq!(
        desk.refused(Command::RemoveItem("a".into())),
        CoreError::LiveItem
    );
    assert!(ids(&desk).contains(&"a".to_string()));
}

#[test]
fn svc_03_an_edit_is_no_live_command_and_takes_no_black_away() {
    let mut desk = started_again(&Desk::at("a", 1));
    desk.run(add(json!({"id": "x", "kind": "blank"}), None))
        .unwrap();
    desk.run(move_to("x", Some("b"))).unwrap();
    desk.run(Command::RemoveItem("x".into())).unwrap();
    assert!(desk.show.live().after_start());
    assert_eq!(desk.room(), "-");
}

#[test]
fn svc_13_an_item_lands_after_the_one_named_or_first() {
    let mut desk = Desk::sunday();
    desk.run(add(
        json!({"id": "x", "kind": "heading", "title": "X"}),
        Some("hello"),
    ))
    .unwrap();
    desk.run(add(json!({"id": "y", "kind": "blank"}), None))
        .unwrap();
    desk.run(add(
        json!({"id": "z", "kind": "song", "song": "b"}),
        Some("h3"),
    ))
    .unwrap();
    assert_eq!(
        ids(&desk),
        ["y", "h1", "hello", "x", "h2", "gone", "none", "a", "b", "h3", "z"]
    );
    assert_eq!(
        desk.refused(add(json!({"id": "w", "kind": "blank"}), Some("nowhere"))),
        CoreError::NoItem
    );
    assert_eq!(
        desk.refused(add(json!({"id": "a", "kind": "blank"}), None)),
        CoreError::DoubleItem("a".into())
    );
    assert_eq!(ids(&desk).len(), 11);
}

#[test]
fn svc_14_an_item_moves_after_the_one_named_or_first() {
    let mut desk = Desk::sunday();
    desk.run(move_to("b", Some("h1"))).unwrap();
    desk.run(move_to("h3", None)).unwrap();
    desk.run(move_to("hello", Some("hello"))).unwrap(); // after itself: where it is
    assert_eq!(
        ids(&desk),
        ["h3", "h1", "b", "hello", "h2", "gone", "none", "a"]
    );
    assert_eq!(desk.refused(move_to("nowhere", None)), CoreError::NoItem);
    assert_eq!(
        desk.refused(move_to("a", Some("nowhere"))),
        CoreError::NoItem
    );
    assert_eq!(
        desk.refused(Command::RemoveItem("nowhere".into())),
        CoreError::NoItem
    );
    desk.run(Command::RemoveItem("h3".into())).unwrap();
    assert_eq!(ids(&desk)[0], "h1");
}
