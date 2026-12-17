//! The messages of `INTERFACE.md`: the state out, commands in.

use cmverse_core::{Command, Content, PartLabel, Show};
use serde::Deserialize;
use serde_json::{json, Value};

const VERSION: u64 = 1;

/// The whole state as one JSON text.
pub fn state(show: &Show) -> String {
    let items: Vec<Value> = show
        .service()
        .items
        .iter()
        .map(|item| {
            let kind = match item.content {
                Content::Song { .. } => "song",
                Content::Slides { .. } => "slides",
                Content::Heading { .. } => "heading",
            };
            json!({"id": item.id, "kind": kind, "title": show.title(item), "slides": show.slides(item)})
        })
        .collect();
    let service = show.service();
    let screens: Value = show
        .screens()
        .map(|name| (name.to_string(), json!(show.scene(name).ok())))
        .collect::<serde_json::Map<_, _>>()
        .into();
    json!({
        "v": VERSION, "type": "state",
        "service": {"id": service.id, "name": service.name, "look": service.look, "items": items},
        "live": show.live().slide,
        "next": show.next().ok(),
        "why": show.next().err().map(|e| e.to_string()),
        "screens": screens,
    })
    .to_string()
}

pub fn error(message: &str) -> String {
    json!({"v": VERSION, "type": "error", "message": message}).to_string()
}

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Cmd {
    Go,
    Back,
    Slide { item: String, index: usize },
    Part { part: PartLabel },
}

/// A command from the app, or the words for what is wrong with the message.
pub fn command(text: &str) -> Result<Command, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|e| format!("That is not JSON, so no command: {e}."))?;
    match value.get("v").and_then(Value::as_u64) {
        Some(VERSION) => {}
        Some(v) => {
            return Err(format!(
                "This daemon speaks version {VERSION}; the message is version {v}."
            ))
        }
        None => return Err(format!("The message has no version: add \"v\": {VERSION}.")),
    }
    let cmd: Cmd = serde_json::from_value(value)
        .map_err(|e| format!("That is no command of this daemon: {e}."))?;
    Ok(match cmd {
        Cmd::Go => Command::Go,
        Cmd::Back => Command::Back,
        Cmd::Slide { item, index } => Command::ToSlide { item, index },
        Cmd::Part { part } => Command::ToPart(part),
    })
}
