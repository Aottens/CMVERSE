//! A song off the list over the contract (LIV-03), with a daemon that starts again (ENG-06, ENG-08).

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod common;

use common::{changed, folder, lines, on, on_disk, Daemon};
use serde_json::{json, Value};

/// The fixture with a song that is not in the service; its text needs more than one slide, so its breaks count (SNG-06).
fn file() -> std::path::PathBuf {
    changed("harbour.json", |f| {
        let long = "The harbour is waking in silence\n".repeat(12);
        f["library"]["songs"]["harbour"] = json!({"id": "harbour", "title": "Harbour Light", "key": "D", "parts": [
            {"label": "V1", "text": long.trim_end()}, {"label": "C", "text": "Light on the water"}]});
    })
}

#[test]
fn liv_03_a_song_off_the_list_over_the_contract() {
    let daemon = Daemon::start(&file());
    let mut app = daemon.app();
    let first = app.state();
    assert_eq!(
        (&first["off_list"], &first["service_place"]),
        (&Value::Null, &Value::Null)
    );
    let before = app.after(json!({"cmd": "slide", "item": "song1", "index": 0}));
    let state = app.after(json!({"cmd": "show_song", "song": "harbour"}));
    assert_eq!(
        state["service"], before["service"],
        "it is not in the service"
    );
    let item = &state["off_list"];
    assert_eq!(
        (&item["id"], &item["kind"], &item["title"], &item["key"]),
        (
            &json!("off-list:harbour"),
            &json!("song"),
            &json!("Harbour Light"),
            &json!("D")
        )
    );
    let slides = item["slides"].as_array().unwrap().len();
    assert!(
        slides > 2,
        "its slides are broken before it is shown: {slides}"
    );
    assert_eq!(
        state["live"],
        json!({"item": "off-list:harbour", "index": 0, "aside": null})
    );
    assert_eq!(state["next"]["item"], "off-list:harbour");
    assert_eq!(
        state["service_place"],
        json!({"item": "song1", "index": 0, "aside": null})
    );
    assert_eq!(
        on(&state, "room"),
        item["slides"][0]["text"].as_str().unwrap()
    );
    // From its last slide Go goes back to the service.
    let state = app.after(json!({"cmd": "slide", "item": "off-list:harbour", "index": slides - 1}));
    assert_eq!(on(&state, "room"), "Light on the water");
    assert_eq!(
        state["next"],
        json!({"item": "song1", "index": 1, "aside": null})
    );
    let state = app.after(json!({"cmd": "go"}));
    assert_eq!(state["live"]["item"], "song1");
    assert_eq!(
        (&state["off_list"], &state["service_place"]),
        (&Value::Null, &Value::Null)
    );
    // A song that is not there is a line, and the screens stay.
    let refused = app.after(json!({"cmd": "show_song", "song": "none"}));
    assert_eq!(refused["screens"], state["screens"]);
    assert_eq!(lines(&refused).len(), 1);
}

/// It is live when the daemon is killed: the output keeps its picture and the daemon finds it again (ENG-06).
#[test]
fn eng_06_a_song_off_the_list_is_still_on_when_the_daemon_comes_back() {
    let data = folder();
    let shown;
    {
        let daemon = Daemon::start_in(&data, Some(&file()));
        let (mut app, mut output) = (daemon.app(), daemon.output());
        app.state();
        app.after(json!({"cmd": "slide", "item": "song1", "index": 0}));
        output.say();
        output.follow();
        app.send(json!({"cmd": "show_song", "song": "harbour"}));
        output.follow();
        shown = output.on.clone();
        on_disk("the save", || {
            let saved = std::fs::read_to_string(data.join("live.json"))?;
            (saved.contains("off-list:harbour"))
                .then_some(())
                .ok_or_else(|| std::io::Error::other("not yet"))
        });
    }
    let daemon = Daemon::start_in(&data, Some(&file()));
    let (mut app, mut output) = (daemon.app(), daemon.output());
    app.state();
    output.on = shown.clone();
    output.say();
    output.follow();
    assert_eq!(output.on, shown, "no screen changes");
    let state = app.until(std::time::Duration::from_secs(2), |s| s["black"] == false);
    assert_eq!(state["live"]["item"], "off-list:harbour");
    assert_eq!(state["service_place"]["item"], "song1");
}
