// Written before the code (CLAUDE.md, the loop). What cmverse-core already tests (Go, Back, parts) is only touched here
// where the trial adds to it.
use crate::fake::{Cmd, Fake};
use serde_json::{json, Value};

fn fake() -> Fake {
    Fake::new().unwrap()
}

/// Each command 1 s after the one before, so Go's guard (LIV-05) is out of the way.
fn run(f: &mut Fake, cmds: &[Value]) {
    for (i, c) in cmds.iter().enumerate() {
        let cmd: Cmd = serde_json::from_value(c.clone()).unwrap();
        f.apply(10_000 * f.revision() + 1000 * (i as u64 + 1), cmd)
            .unwrap();
    }
}

fn view(f: &Fake) -> Value {
    serde_json::to_value(f.view()).unwrap()
}

fn item(v: &Value, title: &str) -> Value {
    let items = v["items"].as_array().unwrap();
    items.iter().find(|i| i["title"] == title).unwrap().clone()
}

#[test]
fn ui_07_items_have_kind_name_key_slides_and_signals() {
    let v = view(&fake());
    let i = item(&v, "Carry the Lantern");
    assert_eq!(
        (&i["kind"], &i["key"], &i["signals"]),
        (&json!("SNG"), &json!("G"), &json!(5))
    );
    let labels: Vec<_> = i["slides"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["label"].as_str().unwrap())
        .collect();
    assert_eq!(labels, ["V1", "C", "V2", "C", "B", "C2", "T"]);
    assert_eq!(i["parts"], json!(["V1", "C", "V2", "B", "C2", "T", "E"]));
    assert_eq!(item(&v, "Welcome")["kind"], "HEAD");
    assert_eq!(item(&v, "Announcements")["slides"][0]["label"], Value::Null);
    assert_eq!(v["live"], Value::Null);
}

#[test]
fn ui_10_next_says_what_go_brings_over_items_too() {
    let mut f = fake();
    let v = view(&f);
    assert_eq!(v["next"]["title"], "Announcements");
    let moi = item(&v, "Morgen over het water")["id"].clone();
    run(
        &mut f,
        &[json!({"cmd": "to_slide", "item": moi, "index": 5})],
    );
    let v = view(&f);
    assert_eq!(
        (&v["live"]["item"], &v["live"]["index"], &v["live"]["label"]),
        (&moi, &json!(5), &json!("C"))
    );
    assert_eq!(
        (&v["next"]["title"], &v["next"]["label"]),
        (&json!("Carry the Lantern"), &json!("V1"))
    );
    assert!(v["next"]["text"]
        .as_str()
        .unwrap()
        .starts_with("When the road"));
}

#[test]
fn ui_10_at_the_end_next_is_null_and_go_says_why() {
    let mut f = fake();
    let last = item(&view(&f), "See you next week")["id"].clone();
    run(
        &mut f,
        &[json!({"cmd": "to_slide", "item": last, "index": 0})],
    );
    assert_eq!(view(&f)["next"], Value::Null);
    let before = view(&f)["live"].clone();
    assert!(f
        .apply(99_999_999, Cmd::Go)
        .unwrap_err()
        .contains("last slide"));
    assert_eq!(view(&f)["live"], before);
}

#[test]
fn liv_02_a_part_outside_the_arrangement_is_shown() {
    let mut f = fake();
    let id = item(&view(&f), "Carry the Lantern")["id"].clone();
    run(
        &mut f,
        &[
            json!({"cmd": "to_slide", "item": id, "index": 1}),
            json!({"cmd": "to_part", "label": "E"}),
        ],
    );
    let v = view(&f);
    assert_eq!(
        (&v["live"]["index"], &v["live"]["aside"]),
        (&json!(1), &json!("E"))
    );
    assert!(v["live"]["text"]
        .as_str()
        .unwrap()
        .contains("only the band"));
}

#[test]
fn liv_06_07_a_clear_takes_one_layer_and_restore_brings_it_back() {
    let mut f = fake();
    run(
        &mut f,
        &[
            json!({"cmd": "go"}),
            json!({"cmd": "clear", "layer": "slide"}),
        ],
    );
    let v = view(&f);
    assert_eq!(
        (&v["cleared"], &v["can_restore"]),
        (&json!(["slide"]), &json!(true))
    );
    assert_eq!(v["live"]["index"], 0, "the place in the service stays");
    run(&mut f, &[json!({"cmd": "restore"})]);
    let v = view(&f);
    assert_eq!(
        (&v["cleared"], &v["can_restore"]),
        (&json!([]), &json!(false))
    );
}

#[test]
fn liv_07_f1_again_restores_and_go_fills_the_slide_layer() {
    let mut f = fake();
    run(
        &mut f,
        &[
            json!({"cmd": "go"}),
            json!({"cmd": "clear", "layer": "all"}),
        ],
    );
    assert_eq!(
        view(&f)["cleared"],
        json!(["slide", "background", "overlay", "message"])
    );
    run(&mut f, &[json!({"cmd": "clear", "layer": "all"})]);
    assert_eq!(view(&f)["cleared"], json!([]));
    run(
        &mut f,
        &[
            json!({"cmd": "clear", "layer": "slide"}),
            json!({"cmd": "go"}),
        ],
    );
    assert_eq!(
        view(&f)["cleared"],
        json!([]),
        "Go brings the next slide as it would have"
    );
}

#[test]
fn liv_07_restore_never_brings_back_a_cover_that_was_switched_off() {
    let black = json!({"cmd": "cover", "what": "black"});
    let all = json!({"cmd": "clear", "layer": "all"});
    let mut f = fake();
    run(&mut f, &[json!({"cmd": "go"}), all.clone()]);
    run(&mut f, &[black.clone(), black.clone(), all.clone()]);
    let v = view(&f);
    assert_eq!(
        (&v["cover"], &v["cleared"], &v["can_restore"]),
        (&Value::Null, &json!([]), &json!(false)),
        "F1 again brings back what F1 took away"
    );
    // A clear under Black, Black off, then Restore: the slide comes back, Black does not.
    let slide = json!({"cmd": "clear", "layer": "slide"});
    run(&mut f, &[black.clone(), slide, black.clone()]);
    run(&mut f, &[json!({"cmd": "restore"})]);
    let v = view(&f);
    assert_eq!((&v["cover"], &v["cleared"]), (&Value::Null, &json!([])));
    // Black last: Restore takes Black off and leaves the clear before it.
    run(&mut f, &[all, black, json!({"cmd": "restore"})]);
    let v = view(&f);
    assert_eq!(
        (&v["cover"], v["cleared"].as_array().map(Vec::len)),
        (&Value::Null, Some(4))
    );
    // Go fills the slide and the background; Restore still has the other two.
    f.apply(60_000, Cmd::Go).unwrap();
    assert_eq!(view(&f)["cleared"], json!(["overlay", "message"]));
    run(&mut f, &[json!({"cmd": "restore"})]);
    let v = view(&f);
    assert_eq!(
        (&v["cleared"], &v["can_restore"]),
        (&json!([]), &json!(false))
    );
}

#[test]
fn liv_08_black_covers_and_go_goes_on_under_it() {
    let mut f = fake();
    run(
        &mut f,
        &[
            json!({"cmd": "go"}),
            json!({"cmd": "cover", "what": "black"}),
            json!({"cmd": "go"}),
        ],
    );
    let v = view(&f);
    assert_eq!(
        (&v["cover"], &v["live"]["index"]),
        (&json!("black"), &json!(1))
    );
    run(&mut f, &[json!({"cmd": "cover", "what": "black"})]);
    assert_eq!(view(&f)["cover"], Value::Null);
}

#[test]
fn eng_02_adding_and_moving_items_changes_nothing_on_screen() {
    let mut f = fake();
    run(&mut f, &[json!({"cmd": "go"}), json!({"cmd": "go"})]);
    let (before, rev) = (view(&f), f.revision());
    let first = before["items"][1]["id"].clone();
    let song = f.search("")[0].id.clone();
    run(
        &mut f,
        &[
            json!({"cmd": "add_song", "song": song, "before": first}),
            json!({"cmd": "move_item", "item": first, "before": null}),
        ],
    );
    let v = view(&f);
    assert_eq!(
        (&v["live"], &v["cleared"]),
        (&before["live"], &before["cleared"])
    );
    assert!(f.revision() > rev);
    let items = v["items"].as_array().unwrap();
    assert_eq!(items.last().unwrap()["id"], first);
    assert_eq!(items.len(), before["items"].as_array().unwrap().len() + 1);
}

#[test]
fn sng_04_search_finds_any_word_in_title_and_text() {
    let f = fake();
    assert!(f.search("").len() >= 5000);
    assert_eq!(f.search("lantern carry")[0].title, "Carry the Lantern");
    assert_eq!(f.search("gulls WINGS")[0].title, "Quiet Harbour");
    assert!(f.search("xyzzyx").is_empty());
    let all = f.search("");
    let titles: std::collections::BTreeSet<_> = all.iter().map(|s| &s.title).collect();
    assert_eq!(titles.len(), all.len(), "no two songs have the same title");
}
