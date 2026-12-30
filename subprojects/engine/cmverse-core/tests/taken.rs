//! What takes the picture away and brings it back: the clears (LIV-06), *Restore* (LIV-07), *Black* (LIV-08), and
//! what is left of them after a start (ENG-08).

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Air, Command, CoreError, Library, Scene, Service, Show};
use serde_json::{from_value, json, Value};

fn library() -> Library {
    let box_of =
        |content: &str, y: i32| json!({"x": 0, "y": y, "w": 100, "h": 10, "content": content});
    from_value(json!({
        "songs": {"a": {"id": "a", "title": "A", "arrangements": {"Standard": "V1 C V2"}, "parts": [
            {"label": "V1", "text": "a V1"}, {"label": "C", "text": "a C"}, {"label": "V2", "text": "a V2"}]}},
        "layouts": {
            "full": {"id": "full", "name": "Full", "width": 100, "height": 50, "boxes": [box_of("slide", 0)],
                     "zones": [{"name": "Left", "x": 0, "y": 0, "w": 50, "h": 50}]},
            "titles": {"id": "titles", "name": "Titles", "width": 100, "height": 50, "boxes": [box_of("title", 0)]},
            "stage": {"id": "stage", "name": "Stage", "width": 100, "height": 50, "stage": true, "boxes": [
                box_of("slide", 0), box_of("part", 10), box_of("next_slide", 20), box_of("title", 30), box_of("arrangement", 40)]}
        },
        "looks": {
            "service": {"id": "service", "name": "Service", "leading": "room", "screens": {
                "room": "full", "stream": "full",
                "stage": {"layout": "stage", "kinds": {"slides": "titles"}},
                "left": {"zone": {"screen": "room", "zone": "Left"}}}},
            "ticked": {"id": "ticked", "name": "Ticked", "leading": "room", "screens": {
                "room": {"layout": "full", "black": false},
                "stage": {"layout": "stage", "black": true},
                "left": {"zone": {"screen": "room", "zone": "Left"}},
                "right": {"zone": {"screen": "room", "zone": "Left"}, "black": true}}}
        }
    }))
    .unwrap()
}

fn service() -> Service {
    from_value(
        json!({"id": "sunday", "name": "Sunday", "look": "service", "items": [
        {"id": "hello", "kind": "slides", "title": "Hello", "slides": ["hello 1", "hello 2"]},
        {"id": "a", "kind": "song", "song": "a"}]}),
    )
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
    /// The first verse of the song is on.
    fn live() -> Desk {
        let mut desk = Desk::new();
        desk.to("a", 0);
        desk
    }
    /// A second after the one before, so that only the test of LIV-07's time meets it.
    fn run(&mut self, command: Command) -> &mut Desk {
        self.after(1000, command)
    }
    fn after(&mut self, ms: u64, command: Command) -> &mut Desk {
        self.now += ms;
        self.show.apply(self.now, command).unwrap();
        self
    }
    fn to(&mut self, item: &str, index: usize) -> &mut Desk {
        self.run(Command::ToSlide {
            item: item.into(),
            index,
        })
    }
    /// The texts of a screen, `-` when it shows nothing.
    fn on(&self, screen: &str) -> String {
        texts(self.show.scene(screen).unwrap())
    }
    fn covered(&self) -> Vec<&str> {
        self.show.air().covered()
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

fn texts(scene: Scene) -> String {
    scene.slide.map_or_else(
        || "-".into(),
        |l| {
            let all: Vec<_> = l.boxes.into_iter().map(|b| b.text).collect();
            all.join("|")
        },
    )
}

const STAGE: &str = "a V1|V1|a C|A|V1 C V2";
const STAGE_CLEARED: &str = "||a C|A|V1 C V2";

// LIV-06

#[test]
fn liv_06_a_clear_takes_the_slide_away_and_go_brings_the_next_one() {
    for clear in [Command::ClearSlide, Command::ClearAll] {
        let mut desk = Desk::live();
        assert_eq!(desk.on("stage"), STAGE);
        desk.run(clear.clone());
        assert!(desk.show.live().cleared());
        for screen in ["room", "stream", "left"] {
            assert_eq!(desk.on(screen), "-", "{screen}");
        }
        // The stage keeps what comes.
        assert_eq!(desk.on("stage"), STAGE_CLEARED);
        assert_eq!(desk.show.next().unwrap().index, 1);
        desk.run(Command::Go);
        assert_eq!(desk.on("room"), "a C");
        assert!(!desk.show.live().cleared());
    }
}

#[test]
fn liv_06_any_slide_that_is_brought_ends_the_clear_and_another_look_does_not() {
    let bring = [
        (Command::Back, "hello 2"),
        (Command::ToPart("V2".parse().unwrap()), "a V2"),
        (
            Command::ToSlide {
                item: "a".into(),
                index: 0,
            },
            "a V1",
        ),
    ];
    for (command, on) in bring {
        let mut desk = Desk::live();
        desk.run(Command::ClearAll).run(command);
        assert_eq!(desk.on("room"), on);
    }
    let mut desk = Desk::live();
    desk.run(Command::ClearSlide)
        .run(Command::ChooseLook("ticked".into()));
    assert_eq!(desk.on("room"), "-");
    desk.run(Command::Restore);
    assert_eq!(desk.on("room"), "a V1");
}

#[test]
fn liv_06_with_nothing_on_or_already_cleared_a_clear_changes_nothing() {
    for clear in [Command::ClearSlide, Command::ClearAll] {
        let mut desk = Desk::new();
        let before = desk.show.air().clone();
        desk.run(clear.clone());
        assert_eq!(*desk.show.air(), before);
        assert!(!desk.show.can_restore());
        // Black after a start: nothing is on.
        let mut desk = Desk::live().started_again();
        let before = desk.show.air().clone();
        desk.run(clear.clone());
        assert_eq!(*desk.show.air(), before);
    }
    let mut desk = Desk::live();
    desk.run(Command::ClearSlide).run(Command::ClearSlide);
    assert_eq!(desk.on("room"), "-");
    desk.run(Command::Restore);
    assert_eq!(desk.on("room"), "a V1");
}

#[test]
fn liv_06_a_picture_of_a_slide_that_is_not_on_is_not_cleared_or_covered() {
    let mut desk = Desk::live();
    let shown = desk.show.item_scenes("a", &[0, 1]);
    desk.run(Command::ClearAll).run(Command::Black(true));
    assert_eq!(desk.show.item_scenes("a", &[0, 1]), shown);
}

// LIV-07

#[test]
fn liv_07_restore_brings_back_the_last_one_only_then_the_one_before() {
    let mut desk = Desk::live();
    desk.run(Command::ClearSlide).run(Command::Black(true));
    assert_eq!(desk.on("room"), "-");
    desk.run(Command::Restore);
    assert_eq!(desk.covered(), [""; 0]);
    assert_eq!(desk.on("room"), "-", "still cleared");
    assert!(desk.show.can_restore());
    desk.run(Command::Restore);
    assert_eq!(desk.on("room"), "a V1");
    assert!(!desk.show.can_restore());
    // Nothing to bring back: nothing changes.
    let before = desk.show.air().clone();
    desk.run(Command::Restore);
    assert_eq!(*desk.show.air(), before);
}

#[test]
fn liv_07_what_came_back_in_another_way_is_not_restored_again() {
    let mut desk = Desk::live();
    desk.run(Command::Black(true)).run(Command::Black(false));
    assert!(!desk.show.can_restore());
    desk.run(Command::ClearAll).run(Command::Go);
    assert!(!desk.show.can_restore());
    desk.run(Command::Restore);
    assert_eq!(desk.on("room"), "a C");
}

#[test]
fn liv_07_a_second_f1_restores_only_when_f1_was_the_last() {
    let mut desk = Desk::live();
    desk.run(Command::ClearAll).run(Command::ClearAll);
    assert_eq!(desk.on("room"), "a V1");
    // After F2 the first F1 clears, however sure the operator wants to be.
    desk.run(Command::ClearSlide).run(Command::ClearAll);
    assert_eq!(desk.on("room"), "-");
    desk.run(Command::ClearAll);
    assert_eq!(desk.on("room"), "a V1");
    assert!(!desk.show.can_restore(), "F2 and F1 were one clear");
    // Black came after it: F1 changes nothing.
    desk.run(Command::ClearAll).run(Command::Black(true));
    let before = desk.show.air().clone();
    desk.run(Command::ClearAll);
    assert_eq!(*desk.show.air(), before);
    // With Black gone F1 is the last again.
    desk.run(Command::Black(false)).run(Command::ClearAll);
    assert_eq!(desk.on("room"), "a V1");
}

#[test]
fn liv_07_a_nervous_second_press_does_not_undo_the_first() {
    let mut desk = Desk::live();
    desk.run(Command::ClearAll).after(499, Command::ClearAll);
    assert_eq!(desk.on("room"), "-");
    // Counted from the first, not from the ignored one.
    desk.after(2, Command::ClearAll);
    assert_eq!(desk.on("room"), "a V1");
    desk.after(400, Command::ClearAll);
    assert_eq!(desk.on("room"), "a V1");

    desk.run(Command::Black(true))
        .after(400, Command::Black(false));
    assert_eq!(desk.on("room"), "-");
    desk.run(Command::Black(false))
        .after(400, Command::Black(true));
    assert_eq!(desk.on("room"), "a V1");
    // Another key is no second press. The time is its own, not Go's setting (LIV-05).
    desk.run(Command::ClearAll).after(1, Command::Restore);
    assert_eq!(desk.on("room"), "a V1");
    desk.run(Command::SetGoGuard(0));
    desk.run(Command::ClearAll).after(1, Command::ClearAll);
    assert_eq!(desk.on("room"), "-");
}

// LIV-08

#[test]
fn liv_08_black_covers_the_audience_and_not_the_stage_and_go_goes_on_under_it() {
    let mut desk = Desk::live();
    desk.run(Command::Black(true));
    assert!(desk.show.live().black());
    assert_eq!(desk.covered(), ["left", "room", "stream"]);
    for (command, stage) in [
        (Command::Go, "a C|C|a V2|A|V1 C V2"),
        (Command::Back, STAGE),
        (
            Command::ToPart("C".parse().unwrap()),
            "a C|C|a V2|A|V1 C V2",
        ),
    ] {
        desk.run(command);
        for screen in ["room", "stream", "left"] {
            assert_eq!(desk.on(screen), "-", "{screen}");
        }
        assert_eq!(desk.on("stage"), stage);
    }
    desk.run(Command::Black(false));
    assert_eq!(desk.on("room"), "a C");
    assert_eq!(desk.on("left"), "a C");
    assert_eq!(desk.covered(), [""; 0]);
}

/// The stage has another layout for this kind of item, one that is no stage layout: it is still the stage.
#[test]
fn liv_08_the_stage_stays_on_for_every_kind_of_item() {
    let mut desk = Desk::new();
    desk.run(Command::Black(true)).to("hello", 0);
    assert_eq!(desk.on("stage"), "Hello");
    assert_eq!(desk.on("room"), "-");
}

#[test]
fn liv_08_a_screens_own_tick_goes_first() {
    let mut desk = Desk::live();
    desk.run(Command::ChooseLook("ticked".into()))
        .run(Command::Black(true));
    assert_eq!(desk.covered(), ["right", "stage"]);
    assert_eq!(desk.on("room"), "a V1");
    // A zone is what its screen is, unless it has a tick of its own.
    assert_eq!(desk.on("left"), "a V1");
    assert_eq!(desk.on("right"), "-");
    assert_eq!(desk.on("stage"), "-");
    // Another look has its own ticks, and Black stays.
    desk.run(Command::ChooseLook("service".into()));
    assert_eq!(desk.covered(), ["left", "room", "stream"]);
    assert_eq!(desk.on("stage"), STAGE);
}

#[test]
fn liv_08_black_before_the_first_go_stays_on() {
    let mut desk = Desk::new();
    desk.run(Command::Black(true));
    assert_eq!(
        desk.show.ahead().unwrap().covered(),
        ["left", "room", "stream"]
    );
    desk.run(Command::Go);
    assert_eq!(desk.on("room"), "-");
    desk.run(Command::Restore);
    assert_eq!(desk.on("room"), "hello 1");
}

#[test]
fn liv_08_a_clear_under_black_leaves_both() {
    let mut desk = Desk::live();
    desk.run(Command::Black(true)).run(Command::ClearSlide);
    assert_eq!(desk.on("stage"), STAGE_CLEARED);
    desk.run(Command::Black(false));
    assert_eq!(desk.on("room"), "-");
    assert_eq!(desk.on("stage"), STAGE_CLEARED);
}

/// The tick is written with the look, and a look without one is written as before.
#[test]
fn liv_08_the_tick_is_kept_with_the_look() {
    let looks = library().looks;
    let ticked: Value = json!(looks["ticked"]);
    assert_eq!(ticked["screens"]["stage"]["black"], true);
    assert_eq!(ticked["screens"]["room"]["black"], false);
    assert_eq!(ticked["screens"]["right"]["black"], true);
    assert!(!json!(looks["service"]).to_string().contains("black"));
    assert_eq!(
        from_value::<cmverse_core::Look>(ticked).unwrap(),
        looks["ticked"]
    );
}

// ENG-08, with these

#[test]
fn eng_08_restore_after_a_start_brings_the_slide_that_was_on() {
    let mut desk = Desk::live().started_again();
    assert!(desk.show.live().after_start());
    assert_eq!(
        desk.on("stage"),
        "-",
        "the black of a start is on every screen"
    );
    assert!(desk.show.can_restore());
    desk.run(Command::Restore);
    assert_eq!(desk.on("room"), "a V1");
    assert_eq!(desk.on("stage"), STAGE);
    assert!(!desk.show.live().after_start());
    assert!(!desk.show.can_restore());
}

#[test]
fn eng_08_a_black_that_was_on_is_still_on_after_a_start() {
    let mut desk = Desk::live();
    desk.run(Command::Black(true));
    for back in [Command::Restore, Command::Go] {
        let mut desk = desk.started_again();
        assert!(desk.show.live().black() && desk.show.live().after_start());
        desk.run(back);
        assert_eq!(desk.on("room"), "-");
        assert_ne!(desk.on("stage"), "-");
        desk.run(Command::Restore);
        assert_ne!(desk.on("room"), "-");
    }
}

#[test]
fn eng_08_a_clear_is_still_there_after_a_start() {
    let mut desk = Desk::live();
    desk.run(Command::ClearAll);
    let mut desk = desk.started_again();
    desk.run(Command::Restore);
    assert_eq!(desk.on("room"), "-");
    assert_eq!(desk.on("stage"), STAGE_CLEARED);
    desk.run(Command::Restore);
    assert_eq!(desk.on("room"), "a V1");
}

/// Black pressed while the start's black is there: it lies over it, and one *Restore* brings the picture back.
#[test]
fn eng_08_the_black_of_a_start_goes_with_the_first_restore() {
    let mut desk = Desk::live().started_again();
    desk.run(Command::Black(true));
    assert_eq!(desk.on("stage"), "-");
    desk.run(Command::Restore);
    assert_eq!(desk.on("room"), "a V1");
    let mut desk = Desk::live().started_again();
    desk.run(Command::Black(true)).run(Command::Go);
    assert_eq!(desk.on("room"), "-");
    assert_eq!(desk.on("stage"), "a C|C|a V2|A|V1 C V2");
    // Before the first Go there is no slide, and Black is there all the same.
    let mut desk = Desk::new();
    desk.run(Command::Black(true));
    let desk = desk.started_again();
    assert!(desk.show.live().black() && !desk.show.live().after_start());
}

/// ENG-06: an output that still shows the place takes the start's black away and nothing else.
#[test]
fn eng_06_what_was_taken_away_stays_when_the_output_kept_its_picture() {
    let mut desk = Desk::live();
    desk.run(Command::ClearSlide).run(Command::Black(true));
    let before = desk.show.air().clone();
    let mut again = desk.started_again();
    again.show.keep();
    assert_eq!(*again.show.air(), before);
}

#[test]
fn liv_08_a_missing_layout_never_stops_black() {
    let mut library = library();
    library.layouts.remove("full");
    let mut show = Show::new(library, service()).unwrap();
    show.apply(0, Command::Go).unwrap();
    assert!(matches!(
        show.scene("room"),
        Err(CoreError::NoLayout { .. })
    ));
    show.apply(1000, Command::Black(true)).unwrap();
    assert_eq!(show.scene("room"), Ok(Scene::default()));
}
