//! The pictures of slides that are not on (UI-08, SNG-05, LAY-10), on the real program with the small fake output:
//! `watch_slides` and `draw_slides` of the app, `slide_ids`, and `draw_slides` and `slide_picture` with the output.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use std::time::Duration;

use common::{changed, fixture, on, App, Daemon, Output};
use serde_json::{json, Value};

const SECOND: Duration = Duration::from_secs(1);

/// The next message, which is a `slide_ids`.
fn ids(app: &mut App) -> Value {
    let message = app.next();
    assert_eq!(message["type"], "slide_ids", "{message}");
    message
}

fn watch(app: &mut App, item: &str, slides: &[usize]) -> Value {
    app.send(json!({"cmd": "watch_slides", "item": item, "slides": slides}));
    ids(app)
}

/// The ids of its slides, in its order.
fn id(message: &Value) -> Vec<String> {
    let all = message["slides"].as_array().unwrap();
    all.iter()
        .map(|s| s["id"].as_str().unwrap().to_string())
        .collect()
}

fn text(message: &Value) -> Vec<&str> {
    let all = message["slides"].as_array().unwrap();
    all.iter().map(|s| s["text"].as_str().unwrap()).collect()
}

fn draw(app: &mut App, ids: &[String]) {
    app.send(json!({"cmd": "draw_slides", "ids": ids}));
}

/// The ids the output is asked to draw.
fn asked(output: &mut Output) -> Vec<String> {
    let message = output.link.next();
    assert_eq!(message["type"], "draw_slides", "{message}");
    id(&message)
}

/// An output that said what is on and is in step with it; the app has heard that.
fn output(daemon: &Daemon, app: &mut App) -> Output {
    let mut output = daemon.output();
    output.say();
    output.follow();
    app.until(SECOND, |s| {
        s["output"] == json!({"on": true, "ready": true})
    });
    output
}

fn picture(output: &mut Output, id: &str, png: Value) -> Value {
    output
        .link
        .send(json!({"type": "slide_picture", "id": id, "png": png}));
    json!({"v": 1, "type": "slide_picture", "id": id, "png": png})
}

#[test]
fn ui_08_an_app_hears_which_scenes_its_slides_are_and_gets_their_pictures_alone() {
    let daemon = Daemon::start(&fixture());
    let (mut app, mut other) = (daemon.app(), daemon.app());
    app.state();
    other.state();
    let mut output = output(&daemon, &mut app);
    other.until(SECOND, |s| {
        s["output"] == json!({"on": true, "ready": true})
    });

    let answer = watch(&mut app, "song1", &[3, 0, 1, 9]);
    assert_eq!(
        (&answer["item"], &answer["song"]),
        (&json!("song1"), &Value::Null)
    );
    let index: Vec<&Value> = answer["slides"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| &s["index"])
        .collect();
    assert_eq!(index, [3, 0, 1]);
    assert_eq!(
        text(&answer)[1],
        "The morning comes over the water\nand every window is gold"
    );
    let all = id(&answer);
    // The chorus sung twice is one picture.
    assert_eq!(all[0], all[2]);
    assert_ne!(all[0], all[1]);
    output.silent(Duration::from_millis(100));

    draw(
        &mut app,
        &[
            all[1].clone(),
            "nobody's".into(),
            all[0].clone(),
            all[0].clone(),
        ],
    );
    let message = output.link.next();
    assert_eq!(message["type"], "draw_slides");
    assert_eq!(
        id(&message),
        [all[1].clone(), all[0].clone()],
        "in the order asked, each once"
    );
    // The scene is the one a click brings, under the same id.
    let state = app.after(json!({"cmd": "slide", "item": "song1", "index": 0}));
    let scenes = output.follow();
    assert_eq!(scenes["screens"]["room"]["now"], message["slides"][0]);
    assert_eq!(state["screens"]["room"], message["slides"][0]["scene"]);
    app.until(SECOND, |s| {
        s["output"] == json!({"on": true, "ready": true})
    });
    other.until(SECOND, |s| {
        s["output"] == json!({"on": true, "ready": true}) && s["live"]["item"] == "song1"
    });

    let sent = picture(&mut output, &all[1], json!("iVBORw0KGgoAAAA"));
    assert_eq!(app.next(), sent);
    // Once: a second copy is nobody's any more. One that could not be drawn is said too.
    picture(&mut output, &all[1], json!("iVBORw0KGgoAAAA"));
    let sent = picture(&mut output, &all[0], Value::Null);
    assert_eq!(app.next(), sent);
    app.nothing_said();
    other.nothing_said();
    output.silent(Duration::from_millis(100));
}

/// ENG-03: what is live is no part of a slide's picture, so Go asks nothing anew.
#[test]
fn ui_08_go_and_what_changes_no_picture_say_nothing_of_the_slides() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    watch(&mut app, "song1", &[0, 1, 2, 3]);
    for command in [
        json!({"cmd": "slide", "item": "song1", "index": 0}),
        json!({"cmd": "back"}),
        json!({"cmd": "lock", "on": false}),
        json!({"cmd": "search", "text": "harbour"}),
        json!({"cmd": "add", "item": {"id": "b", "kind": "blank"}, "after": null}),
    ] {
        app.after(command);
    }
    app.nothing_said();
    // Another item is another picture; `[]` ends it.
    assert_eq!(text(&watch(&mut app, "welcome", &[0])), ["Good morning"]);
    assert_eq!(watch(&mut app, "nobody", &[0])["slides"], json!([]));
    assert_eq!(watch(&mut app, "h1", &[0])["slides"], json!([]));
    assert_eq!(
        watch(&mut app, "b", &[0])["slides"],
        json!([{"index": 0, "text": "", "id": null}])
    );
    assert_eq!(watch(&mut app, "song1", &[])["slides"], json!([]));
}

#[test]
fn ui_08_an_edit_another_look_or_layout_says_the_new_scenes_after_the_state() {
    let file = changed("two.json", |f| {
        f["library"]["looks"]["low"] =
            json!({"id": "low", "name": "Low", "leading": "room", "screens": {"room": "lower"}});
        f["library"]["layouts"]["full"]["boxes"][0]["languages"] = json!("under_each_other");
    });
    let daemon = Daemon::start(&file);
    let mut app = daemon.app();
    app.state();
    // Live and locked: neither stops it.
    app.after(json!({"cmd": "slide", "item": "song1", "index": 0}));
    let first = id(&watch(&mut app, "song1", &[0, 1, 2]));

    // Other words in the live slide: the screen keeps the old ones (LIV-09), the slide has the new ones.
    app.send(json!({"cmd": "open_song", "song": "morning"}));
    let mut song = app.next()["song"].clone();
    song["text"] = json!(song["text"]
        .as_str()
        .unwrap()
        .replace("every window is gold", "every window is red"));
    app.send(json!({"cmd": "song", "song": song}));
    assert_eq!(app.next()["type"], "song");
    let state = app.state();
    assert!(on(&state, "room").ends_with("is gold"));
    assert!(state["service"]["items"][2]["slides"][0]["text"]
        .as_str()
        .unwrap()
        .ends_with("is red"));
    let edited = ids(&mut app);
    assert!(text(&edited)[0].ends_with("is red"));
    let edited = id(&edited);
    assert_ne!(edited[0], first[0]);
    assert_eq!(edited[1..], first[1..]);

    // A translation changes no state, but it does the picture.
    song["translations"] = json!({"Dutch": "[Chorus]\nZing, want de nacht"});
    app.send(json!({"cmd": "song", "song": song}));
    assert_eq!(app.next()["type"], "song");
    let translated = id(&ids(&mut app));
    assert_eq!((&translated[0], &translated[2]), (&edited[0], &edited[2]));
    assert_ne!(translated[1], edited[1]);

    app.after(json!({"cmd": "look", "look": "low"}));
    let low = id(&ids(&mut app));
    assert!(low.iter().all(|id| !translated.contains(id)));
    app.after(json!({"cmd": "look", "look": "service"}));
    assert_eq!(
        id(&ids(&mut app)),
        translated,
        "the same scene has the same id"
    );

    app.after(json!({"cmd": "lock", "on": false}));
    app.after(json!({"cmd": "layout", "layout": {"id": "full", "name": "Full text", "width": 1920, "height": 1080,
        "boxes": [{"x": 0, "y": 140, "w": 1900, "h": 800, "content": "slide"}]}}));
    let moved = id(&ids(&mut app));
    assert!(moved.iter().all(|id| !translated.contains(id)));
    app.nothing_said();
}

#[test]
fn ui_08_the_newest_request_wins_and_what_is_not_wanted_any_more_is_dropped() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let mut output = output(&daemon, &mut app);
    let song = id(&watch(&mut app, "song1", &[0, 1, 2]));
    draw(&mut app, &song);
    assert_eq!(asked(&mut output), song);
    draw(&mut app, &song[2..]);
    assert_eq!(asked(&mut output), song[2..]);
    picture(&mut output, &song[0], json!("iVBORw0KGgoAAAA"));
    app.nothing_said();
    // Other slides in sight: those that wait are not wanted any more.
    let welcome = id(&watch(&mut app, "welcome", &[0, 1]));
    assert!(asked(&mut output).is_empty());
    draw(&mut app, &welcome);
    assert_eq!(asked(&mut output), welcome);

    // Two apps: the one does not push the other's away.
    let mut other = daemon.app();
    other.state();
    let more = id(&watch(&mut other, "song1", &[0]));
    draw(&mut other, &more);
    let mut both = asked(&mut output);
    both.sort();
    let mut wanted = [welcome.clone(), more.clone()].concat();
    wanted.sort();
    assert_eq!(both, wanted);
    let sent = picture(&mut output, &more[0], json!("iVBORw0KGgoAAAA"));
    assert_eq!(other.next(), sent);
    app.nothing_said();
}

/// ENG-07: an output that comes later, or again, draws what is still asked, after its scenes.
#[test]
fn eng_07_slides_asked_without_an_output_are_drawn_by_the_one_that_comes() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let song = id(&watch(&mut app, "song1", &[0, 1, 2]));
    draw(&mut app, &song);
    app.nothing_said();
    let mut first = daemon.output();
    first.silent(Duration::from_millis(100));
    first.say();
    first.scenes();
    assert_eq!(asked(&mut first), song);
    app.until(SECOND, |s| s["output"].is_object());
    let sent = picture(&mut first, &song[0], json!("iVBORw0KGgoAAAA"));
    assert_eq!(app.next(), sent);
    drop(first);
    app.until(SECOND, |s| s["output"].is_null());
    let mut again = daemon.output();
    again.say();
    again.scenes();
    assert_eq!(asked(&mut again), song[1..]);
}

#[test]
fn ui_08_a_request_has_a_limit() {
    let file = changed("many.json", |f| {
        let slides: Vec<String> = (0..300).map(|n| format!("Slide {n}")).collect();
        f["service"]["items"][1]["slides"] = json!(slides);
    });
    let daemon = Daemon::start(&file);
    let mut app = daemon.app();
    app.state();
    let mut output = output(&daemon, &mut app);
    let all = id(&watch(&mut app, "welcome", &(0..300).collect::<Vec<_>>()));
    assert_eq!(all.len(), 200);
    draw(&mut app, &all);
    assert_eq!(asked(&mut output), all[..16]);
}

#[test]
fn sng_05_the_slides_of_a_typed_song_are_watched_as_it_is_typed() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let mut output = output(&daemon, &mut app);
    let watched = json!({"cmd": "watch_slides", "song": "new", "slides": [0, 1]});
    app.send(watched.clone());
    assert_eq!(ids(&mut app)["slides"], json!([]), "nothing typed yet");
    // A song that no library has (SNG-15): the text first, then its scenes.
    let typed =
        |text: &str| json!({"cmd": "break_song", "song": {"id": "new", "title": "", "text": text}});
    app.send(typed("V1:\nThe first\n\nThe second\n\nThe third"));
    assert_eq!(app.next()["type"], "broken");
    let first = ids(&mut app);
    assert_eq!(
        (&first["item"], &first["song"]),
        (&Value::Null, &json!("new"))
    );
    assert_eq!(text(&first), ["The first", "The second"]);
    let first = id(&first);
    draw(&mut app, &first);
    assert_eq!(asked(&mut output), first);
    // The next key: only the slide that changed is another, and the old one is not drawn any more.
    app.send(typed("V1:\nThe first\n\nThe second one\n\nThe third"));
    assert_eq!(app.next()["type"], "broken");
    let second = id(&ids(&mut app));
    assert_eq!(asked(&mut output), first[..1]);
    assert_eq!(second[0], first[0]);
    assert_ne!(second[1], first[1]);
    // One that changes no slide in sight says nothing of them.
    app.send(typed("V1:\nThe first\n\nThe second one\n\nThe last"));
    assert_eq!(app.next()["type"], "broken");
    app.nothing_said();
    // Another song typed is not the one that is watched.
    app.send(
        json!({"cmd": "break_song", "song": {"id": "morning", "title": "M", "text": "V1:\nOther"}}),
    );
    assert_eq!(app.next()["type"], "broken");
    assert_eq!(ids(&mut app)["slides"], json!([]));
}

#[test]
fn ui_08_what_is_no_request_or_picture_is_a_fault_of_its_sender() {
    let daemon = Daemon::start(&fixture());
    let mut app = daemon.app();
    app.state();
    let mut output = output(&daemon, &mut app);
    for wrong in [
        json!({"cmd": "watch_slides", "slides": [0]}),
        json!({"cmd": "watch_slides", "item": "a", "song": "b", "slides": [0]}),
        json!({"cmd": "watch_slides", "item": "song1", "slides": [-1]}),
        json!({"cmd": "draw_slides", "ids": [3]}),
    ] {
        app.send(wrong);
        assert!(!app.error().is_empty());
    }
    for wrong in [
        json!({"type": "slide_picture", "png": "iVBORw0KGgo"}),
        json!({"type": "slide_picture", "id": "a"}),
        json!({"type": "slide_picture", "id": "a", "png": 3}),
    ] {
        output.link.send(wrong);
        assert!(!output.link.error().is_empty());
    }
    app.nothing_said();
}
