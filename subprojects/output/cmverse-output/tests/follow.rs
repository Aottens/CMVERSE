//! What the output does with the scenes it is told, without a socket, a display or a drawing: ENG-04, ENG-06, ENG-12,
//! and the routes of OUT-01 and OUT-12. A picture is here a word.

#![allow(clippy::panic, clippy::unwrap_used, clippy::indexing_slicing)]

use cmverse_core::{Answer, Coming, Output, Ready, Rect, Route, Scene, Scenes};
use cmverse_output::follow::{wanted, Do, Follow};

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
        outputs: vec![],
        test: vec![],
    }
}

/// An output whose routes take these screens whole, side by side.
fn output(name: &str, screens: &[&str]) -> Output {
    let place = |i: usize| Rect {
        x: 1920.0 * i as f32,
        y: 0.0,
        w: 1920.0,
        h: 1080.0,
    };
    Output {
        name: name.into(),
        display: None,
        width: 1920 * screens.len() as u32,
        height: 1080,
        routes: screens
            .iter()
            .enumerate()
            .map(|(i, s)| Route {
                screen: s.to_string(),
                part: None,
                place: Some(place(i)),
            })
            .collect(),
    }
}

/// The scenes with these routes.
fn routed(all: &[(&str, &str, &str)], outputs: Vec<Output>) -> Scenes {
    Scenes {
        outputs,
        ..screens("room", all)
    }
}

/// What has to be done, in short: `draw a`, `show a`, and for an output with a name `Wall: show a p`. The key of a
/// picture is the ids on its routes, in their order; an empty id is a route that shows nothing.
fn short(all: Vec<Do<String>>) -> Vec<String> {
    all.into_iter()
        .map(|d| match d {
            Do::Draw(ready) => format!("draw {}", ready.id),
            Do::Show(output, key, pictures) => {
                let ids: Vec<&str> = key.split(' ').collect();
                assert_eq!(pictures.len(), ids.len(), "{key}");
                for (picture, id) in pictures.iter().zip(&ids) {
                    if !id.is_empty() {
                        assert_eq!(
                            picture.as_deref(),
                            Some(format!("picture of {id}").as_str())
                        );
                    }
                }
                match output.as_str() {
                    "" => format!("show {key}"),
                    name => format!("{name}: show {key}"),
                }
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
        self.0.handed("", 1.0, Some(id));
    }
    /// An output with a name had the picture of this key.
    fn shown_on(&mut self, output: &str, key: &str) {
        self.0.handed(output, 1.0, Some(key));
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
    d.0.handed("", 0.9, None); // a refresh with nothing new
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
    d.0.handed("", 4.9, None);
    assert_eq!(d.failed(), ["The display keeps what it shows."]);
    d.0.handed("", 5.1, None);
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

#[test]
fn out_01_until_a_route_is_set_the_leading_screen_goes_whole_to_one_output() {
    let both = |leading| screens(leading, &[("room", "a", "b"), ("stream", "p", "q")]);
    let whole = |screen: &str| Output {
        name: String::new(),
        display: None,
        width: 0,
        height: 0,
        routes: vec![Route {
            screen: screen.into(),
            part: None,
            place: None,
        }],
    };
    assert_eq!(wanted(&both("room"), None), [whole("room")]);
    assert_eq!(wanted(&both("stream"), None), [whole("stream")]);
    assert_eq!(wanted(&both("room"), Some("stream")), [whole("stream")]);
    // Once routes are set they are all there is, also for an output that was told a screen.
    let set = vec![output("Wall", &["stream", "room"])];
    let scenes = routed(&[("room", "a", "b"), ("stream", "p", "q")], set.clone());
    assert_eq!(wanted(&scenes, None), set);
    assert_eq!(wanted(&scenes, Some("room")), set);
}

#[test]
fn out_01_the_routes_of_one_output_change_in_one_picture() {
    let wall = || vec![output("Wall", &["room", "stream"])];
    let mut d = Desk::new();
    // What is on is drawn first, every screen's, then what Go will bring; the output waits for all its routes.
    assert_eq!(
        d.told(routed(&[("room", "a", "b"), ("stream", "p", "q")], wall())),
        ["draw a"]
    );
    assert_eq!(d.drawn("a"), ["draw p"]);
    assert_eq!(d.drawn("p"), ["Wall: show a p", "draw b"]);
    assert!(d.on().is_empty());
    d.shown_on("Wall", "a p");
    assert_eq!(d.on(), [pair("room", "a"), pair("stream", "p")]);
    assert_eq!(d.drawn("b"), ["draw q"]);
    assert_eq!(d.drawn("q"), [""; 0]);
    assert_eq!(d.answer().ready, ["b", "q"]);
    // Go: both halves at once.
    let go = routed(&[("room", "b", "c"), ("stream", "q", "r")], wall());
    assert_eq!(d.told(go), ["Wall: show b q", "draw c"]);
}

#[test]
fn out_01_a_screen_goes_to_every_output_that_has_a_route_for_it() {
    let both = || vec![output("Left", &["room"]), output("Right", &["room"])];
    let mut d = Desk::new();
    assert_eq!(d.told(routed(&[("room", "a", "b")], both())), ["draw a"]);
    assert_eq!(d.drawn("a"), ["Left: show a", "Right: show a", "draw b"]);
    // On when every output that carries it has it (OUT-12).
    d.shown_on("Left", "a");
    assert!(d.on().is_empty());
    d.shown_on("Right", "a");
    assert_eq!(d.on(), [pair("room", "a")]);
}

#[test]
fn out_01_a_route_whose_screen_cannot_be_drawn_keeps_its_picture() {
    let wall = || vec![output("Wall", &["room", "stream"])];
    let mut d = Desk::new();
    d.told(routed(&[("room", "a", "b"), ("stream", "p", "q")], wall()));
    d.drawn("a");
    d.drawn("p");
    d.shown_on("Wall", "a p");
    d.drawn("b");
    d.drawn("q");
    // The room cannot be drawn: its half stays, the stream's goes on.
    assert_eq!(
        d.told(routed(&[("room", "", ""), ("stream", "q", "")], wall())),
        ["Wall: show a q"]
    );
    d.shown_on("Wall", "a q");
    assert_eq!(d.on(), [pair("room", "a"), pair("stream", "q")]);
    // A drawing that fails as what is on does the same.
    assert_eq!(
        d.told(routed(&[("room", "x", ""), ("stream", "r", "")], wall())),
        ["draw x"]
    );
    assert_eq!(
        short(d.0.drawn("x", None, vec!["Not drawn.".into()])),
        ["draw r"]
    );
    assert_eq!(d.drawn("r"), ["Wall: show a r"]);
}

#[test]
fn out_01_a_route_to_a_screen_that_is_not_in_the_look_shows_nothing() {
    let mut d = Desk::new();
    let todo = d.0.scenes(routed(
        &[("room", "a", "")],
        vec![output("Wall", &["room", "stage"])],
    ));
    assert_eq!(short(todo), ["draw a"]);
    let todo = d.0.drawn("a", Some("picture of a".into()), vec![]);
    let [Do::Draw(nothing)] = &todo[..] else {
        panic!("one empty picture to draw");
    };
    assert_eq!(nothing.scene, Scene::default());
    let id = nothing.id.clone();
    assert_eq!(d.drawn(&id), [format!("Wall: show a {id}")]);
}

#[test]
fn out_12_a_screen_without_a_route_is_not_drawn_and_not_waited_for() {
    let mut d = Desk::new();
    let only_stream = routed(
        &[("room", "a", "b"), ("stream", "p", "q")],
        vec![output("Wall", &["stream"])],
    );
    assert_eq!(d.told(only_stream), ["draw p"]);
    assert_eq!(d.drawn("p"), ["Wall: show p", "draw q"]);
    assert_eq!(d.drawn("q"), [""; 0]);
    d.shown_on("Wall", "p");
    assert_eq!(d.on(), [pair("stream", "p")]);
    assert_eq!(d.answer().ready, ["q"]);
}

#[test]
fn out_12_what_a_drawing_names_is_said_for_the_screens_with_a_route() {
    let mut d = Desk::new();
    d.told(routed(
        &[("room", "a", ""), ("stream", "p", "")],
        vec![output("Wall", &["stream"])],
    ));
    d.drawn_with("p", "Too small.");
    assert_eq!(d.failed(), ["Screen stream: Too small."]);
}

#[test]
fn out_12_an_output_made_again_on_another_display_is_not_on_until_it_shows() {
    let on = |display: &str| {
        let mut o = output("Left", &["room"]);
        o.display = Some(display.into());
        vec![o]
    };
    let mut d = Desk::new();
    d.told(routed(&[("room", "a", "")], on("one")));
    d.drawn("a");
    d.shown_on("Left", "a");
    assert_eq!(d.on(), [pair("room", "a")]);
    // Another display: a new window, which has shown nothing yet; the old one's picture says nothing about it.
    assert_eq!(
        d.told(routed(&[("room", "a", "")], on("two"))),
        ["Left: show a"]
    );
    assert!(d.on().is_empty());
    d.shown_on("Left", "a");
    assert_eq!(d.on(), [pair("room", "a")]);
}

/// FIX-77: with the cable out, or as a mirror, the window is off and its feed goes on handing pictures over.
#[test]
fn out_12_a_screen_whose_display_is_gone_is_on_again_once_that_display_is_back_and_took_its_picture(
) {
    let mut d = Desk::running();
    assert!(!d.0.away("", true, 2.0));
    assert_eq!(d.on(), []);
    assert!(!d.0.took(""));
    // Go is prepared and given as ever; only what is said of it is another thing.
    assert_eq!(d.answer().ready, ["b"]);
    assert_eq!(d.told(scenes("b", "c")), ["show b", "draw c"]);
    d.0.handed("", 3.0, Some("b"));
    assert_eq!(d.on(), []);
    assert_eq!(d.answer().ready, ["c"; 0]);
    d.drawn("c");
    assert_eq!(d.answer().ready, ["c"]);
    // Back: said once, so that its picture is given again. A row of before that comes late does not count.
    assert!(d.0.away("", false, 4.0));
    assert!(!d.0.away("", false, 4.1));
    d.0.handed("", 3.9, Some("b"));
    assert_eq!(d.on(), []);
    d.0.handed("", 4.2, Some("b"));
    assert_eq!(d.on(), [pair("room", "b")]);
    assert!(d.0.took(""));
}

#[test]
fn out_12_a_screen_on_two_outputs_is_not_on_while_the_display_of_one_is_gone() {
    let mut d = Desk::new();
    d.told(routed(
        &[("room", "a", ""), ("stage", "s", "")],
        vec![
            output("Left", &["room"]),
            output("Right", &["room"]),
            output("Stage", &["stage"]),
        ],
    ));
    d.drawn("a");
    d.drawn("s");
    for (name, key) in [("Left", "a"), ("Right", "a"), ("Stage", "s")] {
        d.shown_on(name, key);
    }
    let all = [pair("room", "a"), pair("stage", "s")];
    assert_eq!(d.on(), all);
    d.0.away("Right", true, 2.0);
    assert_eq!(d.on(), [pair("stage", "s")]);
    // What the outputs hold is as it was (ENG-06, UI-11).
    assert_eq!(d.0.kept().into_iter().collect::<Vec<_>>(), all);
}

/// FIX-86: an empty first answer makes a daemon that starts again black on the display that works.
#[test]
fn eng_06_an_output_that_never_had_a_picture_takes_nothing_from_what_the_others_hold() {
    let mut d = Desk::new();
    d.told(routed(
        &[("room", "a", ""), ("stage", "s", "")],
        vec![
            output("Left", &["room"]),
            output("Waits", &["room", "stage"]),
        ],
    ));
    d.drawn("a");
    d.drawn("s");
    d.shown_on("Left", "a");
    let kept: Vec<_> = d.0.kept().into_iter().collect();
    // The stage is nowhere but on the output that waits, so nothing is known of it.
    assert_eq!(kept, [pair("room", "a")]);
    // The room still counts on both (OUT-12, FIX-77).
    assert_eq!(d.on(), []);
}
