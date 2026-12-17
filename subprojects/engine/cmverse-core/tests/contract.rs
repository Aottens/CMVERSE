//! The contract with the output (`INTERFACE.md`), as both programs read and write it.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use cmverse_core::{Answer, Failed, Ready, Scenes};
use serde_json::{json, Value};

#[test]
fn eng_04_the_scenes_are_read_as_they_are_written() {
    let written = json!({
        "leading": "room",
        "screens": {
            "room": {"now": {"id": "a", "scene": {"slide": null}}, "next": null},
            "stage": {"now": null, "next": {"id": "b", "scene": {"slide": null}}}
        }
    });
    let scenes: Scenes = serde_json::from_value(written.clone()).unwrap();
    assert_eq!(scenes.leading.as_deref(), Some("room"));
    let stage = &scenes.screens["stage"];
    assert!(stage.now.is_none());
    let next: &Ready = stage.next.as_ref().unwrap();
    assert_eq!(next.id, "b");
    assert_eq!(serde_json::to_value(&scenes).unwrap(), written);
}

#[test]
fn eng_04_what_the_reader_does_not_know_is_skipped() {
    let scenes: Scenes = serde_json::from_value(json!({
        "v": 1, "type": "scenes", "later": 1,
        "screens": {"room": {"now": {"id": "a", "scene": {"slide": null, "video": 1}}, "next": null, "later": 2}}
    }))
    .unwrap();
    // `leading` came later than the rest of the message.
    assert_eq!(scenes.leading, None);
    assert_eq!(scenes.screens["room"].now.as_ref().unwrap().id, "a");
}

#[test]
fn eng_04_an_answer_is_always_whole() {
    let mut answer = Answer::default();
    let empty = json!({"on": {}, "ready": [], "failed": []});
    assert_eq!(serde_json::to_value(&answer).unwrap(), empty);
    answer.on.insert("room".into(), "a".into());
    answer.ready.push("b".into());
    answer.failed.push(Failed { text: "No.".into() });
    let value = serde_json::to_value(&answer).unwrap();
    let full = json!({"on": {"room": "a"}, "ready": ["b"], "failed": [{"text": "No."}]});
    assert_eq!(value, full);
    assert_eq!(serde_json::from_value::<Answer>(value).unwrap(), answer);
    for key in ["on", "ready", "failed"] {
        let mut part: Value = full.clone();
        part.as_object_mut().unwrap().remove(key);
        assert!(serde_json::from_value::<Answer>(part).is_err(), "{key}");
    }
}
