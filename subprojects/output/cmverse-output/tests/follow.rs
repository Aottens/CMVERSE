//! What the output does with the scenes it is told, without a socket, a display or a drawing: ENG-04, ENG-06, ENG-12.
//! A picture is here a word.

#![allow(clippy::panic, clippy::unwrap_used, clippy::indexing_slicing)]

use cmverse_core::{Answer, Coming, Ready, Scene, Scenes};
use cmverse_output::follow::{Do, Follow};

fn ready(id: &str) -> Option<Ready> {
    (!id.is_empty()).then(|| Ready {
        id: id.into(),
        scene: Scene::default(),
    })
}

/// The scenes of one screen, the room, which leads. An empty id is null.
fn scenes(now: &str, next: &str) -> Scenes {
    screens("room", &[("room", now, next)])
}

fn screens(leading: &str, all: &[(&str, &str, &str)]) -> Scenes {
    let coming = |now, next| Coming {
        now: ready(now),
        next: ready(next),
    };
    Scenes {
        leading: (!leading.is_empty()).then(|| leading.into()),
        screens: all
            .iter()
            .map(|(name, now, next)| (name.to_string(), coming(now, next)))
            .collect(),
    }
}

/// What has to be done, in short: `draw a`, `show a`.
fn short(all: Vec<Do<String>>) -> Vec<String> {
    all.into_iter()
        .map(|d| match d {
            Do::Draw(ready) => format!("draw {}", ready.id),
            Do::Show(id, picture) => {
                assert_eq!(picture, format!("picture of {id}"));
                format!("show {id}")
            }
        })
        .collect()
}

struct Desk(Follow<String>);

impl Desk {
    fn new() -> Desk {
        Desk(Follow::new(None))
    }
    fn told(&mut self, scenes: Scenes) -> Vec<String> {
        short(self.0.scenes(scenes))
    }
    fn drawn(&mut self, id: &str) -> Vec<String> {
        short(self.0.drawn(id, Some(format!("picture of {id}")), vec![]))
    }
    fn drawn_with(&mut self, id: &str, line: &str) -> Vec<String> {
        let picture = Some(format!("picture of {id}"));
        short(self.0.drawn(id, picture, vec![line.into()]))
    }
    fn shown(&mut self, id: &str) {
        self.0.handed(1.0, Some(id));
    }
    fn answer(&self) -> Answer {
        self.0.answer()
    }
    fn on(&self) -> Vec<(String, String)> {
        self.answer().on.into_iter().collect()
    }
    fn failed(&self) -> Vec<String> {
        self.answer().failed.into_iter().map(|f| f.text).collect()
    }
    /// A slide that is on, and the next one ready.
    fn running() -> Desk {
        let mut d = Desk::new();
        assert_eq!(d.told(scenes("a", "b")), ["draw a"]);
        assert_eq!(d.drawn("a"), ["show a", "draw b"]);
        d.shown("a");
        assert_eq!(d.drawn("b"), [""; 0]);
        d
    }
}

fn pair(screen: &str, id: &str) -> (String, String) {
    (screen.into(), id.into())
}

#[test]
fn eng_04_go_shows_the_picture_that_was_drawn_ahead() {
    let mut d = Desk::running();
    assert_eq!(d.answer().ready, ["b"]);
    assert_eq!(d.told(scenes("b", "c")), ["show b", "draw c"]);
    assert_eq!(d.answer().ready, [""; 0]);
    assert_eq!(d.drawn("c"), [""; 0]);
    assert_eq!(d.answer().ready, ["c"]);
    assert_eq!(d.told(scenes("c", "d")), ["show c", "draw d"]);
    // Back, while d is still being drawn.
    assert_eq!(d.told(scenes("b", "c")), [""; 0]);
    assert_eq!(d.drawn("d"), ["draw b"]);
    assert_eq!(d.drawn("b"), ["show b"]);
    assert_eq!(d.answer().ready, ["c"]);
}

#[test]
fn eng_04_a_jump_goes_before_everything_that_was_to_be_prepared() {
    let mut d = Desk::new();
    d.told(scenes("a", "b"));
    assert_eq!(d.drawn("a"), ["show a", "draw b"]);
    // Only one drawing at a time; what is not wanted any more is never begun.
    assert_eq!(d.told(scenes("m", "n")), [""; 0]);
    assert_eq!(d.told(scenes("x", "y")), [""; 0]);
    assert_eq!(d.drawn("b"), ["draw x"]);
    assert_eq!(d.answer().ready, [""; 0]);
    assert_eq!(d.drawn("x"), ["show x", "draw y"]);
}

#[test]
fn eng_04_a_drawing_that_is_wanted_meanwhile_is_not_made_twice() {
    let mut d = Desk::new();
    d.told(scenes("a", "b"));
    assert_eq!(d.drawn("a"), ["show a", "draw b"]);
    // Go while the next one is still being drawn.
    assert_eq!(d.told(scenes("b", "c")), [""; 0]);
    assert_eq!(d.drawn("b"), ["show b", "draw c"]);
}

#[test]
fn eng_04_a_scene_that_is_on_already_asks_for_nothing() {
    let mut d = Desk::running();
    // A chorus after itself, and then the same message as before.
    assert_eq!(d.told(scenes("a", "a")), [""; 0]);
    assert_eq!(d.answer().ready, ["a"]);
    assert_eq!(d.told(scenes("a", "b")), ["draw b"]);
    assert_eq!(d.on(), [pair("room", "a")]);
}

#[test]
fn eng_04_a_screen_that_cannot_be_drawn_keeps_its_picture() {
    let mut d = Desk::running();
    assert_eq!(d.told(scenes("", "")), [""; 0]);
    assert_eq!(d.on(), [pair("room", "a")]);
    assert_eq!(d.answer().ready, [""; 0]);
    // Also when the one before it was still being drawn.
    assert_eq!(d.told(scenes("x", "")), ["draw x"]);
    assert_eq!(d.told(scenes("", "")), [""; 0]);
    assert_eq!(d.drawn("x"), [""; 0]);
    assert_eq!(d.on(), [pair("room", "a")]);
}

#[test]
fn eng_04_a_scene_is_on_when_the_display_had_it_and_not_before() {
    let mut d = Desk::new();
    d.told(scenes("a", "b"));
    d.drawn("a");
    assert!(d.on().is_empty());
    d.0.handed(0.9, None); // a refresh with nothing new
    assert!(d.on().is_empty());
    d.shown("a");
    assert_eq!(d.on(), [pair("room", "a")]);
    d.drawn("b");
    d.told(scenes("b", "c"));
    assert_eq!(d.on(), [pair("room", "a")]);
    d.shown("b");
    assert_eq!(d.on(), [pair("room", "b")]);
}

#[test]
fn eng_04_a_quick_there_and_back_ends_on_the_last_one() {
    let mut d = Desk::running();
    // b is given to the display, which did not say yet that it has it.
    assert_eq!(d.told(scenes("b", "a")), ["show b"]);
    assert_eq!(d.told(scenes("a", "b")), ["show a"]);
    d.shown("b");
    d.shown("a");
    assert_eq!(d.on(), [pair("room", "a")]);
}

#[test]
fn eng_04_the_screen_that_leads_is_shown_unless_another_was_asked_for() {
    let both = |leading| screens(leading, &[("room", "a", "b"), ("stream", "p", "q")]);
    let mut d = Desk::new();
    assert_eq!(d.told(both("room")), ["draw a"]);
    d.drawn("a");
    d.shown("a");
    d.drawn("b");
    // Another look, in which another screen leads.
    assert_eq!(d.told(both("stream")), ["draw p"]);
    d.drawn("p");
    assert_eq!(d.on(), [pair("room", "a")]);
    d.shown("p");
    assert_eq!(d.on(), [pair("stream", "p")]);

    let mut d = Desk(Follow::new(Some("stream".into())));
    assert_eq!(d.told(both("room")), ["draw p"]);
    // The same picture on a screen of another name: nothing to do, and it is on there.
    let mut d = Desk::running();
    let moved = screens("hall", &[("hall", "a", "b")]);
    assert_eq!(d.told(moved), [""; 0]);
    assert_eq!(d.on(), [pair("hall", "a")]);
}

#[test]
fn eng_04_a_screen_that_is_not_named_any_more_shows_nothing() {
    for gone in [screens("", &[]), screens("room", &[])] {
        let mut d = Desk::running();
        let todo = d.0.scenes(gone);
        let [Do::Draw(nothing)] = &todo[..] else {
            panic!("one empty picture to draw");
        };
        assert_eq!(nothing.scene, Scene::default());
        let id = nothing.id.clone();
        assert_eq!(d.drawn(&id), [format!("show {id}")]);
        d.shown(&id);
        assert_eq!(d.answer(), Answer::default());
    }
}

#[test]
fn eng_12_what_a_drawing_names_is_said_once_until_it_is_solved() {
    let mut d = Desk::new();
    d.told(scenes("a", "b"));
    d.drawn_with("a", "Too small.");
    assert_eq!(d.failed(), ["Screen room: Too small."]);
    // The next one has the same and one of its own: said before it is on.
    d.drawn_with("b", "Too small.");
    assert_eq!(d.failed(), ["Screen room: Too small."]);
    d.told(scenes("b", "c"));
    d.drawn_with("c", "No such font.");
    assert_eq!(
        d.failed(),
        ["Screen room: Too small.", "Screen room: No such font."]
    );
    d.told(scenes("c", "d"));
    d.drawn("d");
    assert_eq!(d.failed(), ["Screen room: No such font."]);
    d.told(scenes("d", "e"));
    assert_eq!(d.failed(), [""; 0]);
}

#[test]
fn eng_12_a_slide_that_cannot_be_drawn_leaves_the_one_before_it_and_is_tried_again() {
    let mut d = Desk::running();
    let fails = |d: &mut Desk, id: &str| short(d.0.drawn(id, None, vec!["Not drawn.".into()]));
    d.told(scenes("a", "x"));
    // Ahead of time it costs nothing but the line.
    assert_eq!(fails(&mut d, "x"), [""; 0]);
    assert_eq!(d.answer().ready, [""; 0]);
    assert_eq!(d.failed(), ["Screen room: Not drawn."]);
    // Go tries once more, and then the rest goes on.
    assert_eq!(d.told(scenes("x", "y")), ["draw x"]);
    assert_eq!(fails(&mut d, "x"), ["draw y"]);
    assert_eq!(d.on(), [pair("room", "a")]);
    assert_eq!(d.drawn("y"), [""; 0]);
    assert_eq!(d.told(scenes("y", "z")), ["show y", "draw z"]);
    assert_eq!(d.failed(), [""; 0]);
}

#[test]
fn eng_12_what_the_display_refuses_is_said_until_it_takes_a_picture_again() {
    let mut d = Desk::running();
    d.0.trouble(5.0, "The display keeps what it shows.".into());
    // News of a picture from before it.
    d.0.handed(4.9, None);
    assert_eq!(d.failed(), ["The display keeps what it shows."]);
    d.0.handed(5.1, None);
    assert_eq!(d.failed(), [""; 0]);
}

#[test]
fn eng_12_a_message_that_cannot_be_read_changes_nothing_and_is_said() {
    let mut d = Desk::running();
    d.0.garbled();
    assert_eq!(d.on(), [pair("room", "a")]);
    assert_eq!(d.answer().ready, ["b"]);
    assert_eq!(d.failed().len(), 1);
    d.told(scenes("a", "b"));
    assert_eq!(d.failed(), [""; 0]);
}
