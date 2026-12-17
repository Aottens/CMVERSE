//! The messages of the contract with the output (`INTERFACE.md`): the scenes out, what is on in.

use std::collections::{BTreeMap, BTreeSet};

use cmverse_core::{Air, Scene, Show};
use serde::Deserialize;
use serde_json::{json, Map, Value};

use crate::state::{self, VERSION};

/// The scenes message, and which ids an answer must hold to be in step with it.
pub struct Scenes {
    pub text: String,
    /// Screen to the id of its `now`, for the screens that can be drawn.
    now: BTreeMap<String, String>,
    next: Vec<String>,
}

#[derive(Deserialize)]
pub struct Failed {
    pub text: String,
}

/// What an output says it has on, what is ready and what it cannot do.
#[derive(Deserialize)]
pub struct Answer {
    on: BTreeMap<String, String>,
    ready: Vec<String>,
    pub failed: Vec<Failed>,
}

/// FNV-1a over the text, as 16 hex digits. By hand because std's hasher promises nothing across versions,
/// and an id must be the same after the daemon started again (ENG-06).
fn id(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// A scene as the message holds it, with its id.
fn picture(scene: Scene) -> (String, Value) {
    let scene = json!(scene);
    let id = id(&scene.to_string());
    (id.clone(), json!({"id": id, "scene": scene}))
}

/// What every screen shows and what Go will bring, as one message. `now` and `next` are null where a
/// scene cannot be drawn.
pub fn scenes(show: &Show) -> Scenes {
    let ahead = show.ahead().ok();
    let mut names: BTreeSet<&str> = show.screens().collect();
    names.extend(ahead.iter().flat_map(Air::screens));
    let (mut screens, mut now, mut next) = (Map::new(), BTreeMap::new(), Vec::new());
    for name in names {
        let live = show.scene(name).ok().map(picture);
        let coming = ahead.as_ref().and_then(|a| a.scene(name).ok()).map(picture);
        if let Some((id, _)) = &live {
            now.insert(name.to_string(), id.clone());
        }
        next.extend(coming.iter().map(|(id, _)| id.clone()));
        screens.insert(
            name.to_string(),
            json!({"now": live.map(|p| p.1), "next": coming.map(|p| p.1)}),
        );
    }
    let text = json!({"v": VERSION, "type": "scenes", "screens": screens}).to_string();
    Scenes { text, now, next }
}

impl Scenes {
    /// Every screen that can be drawn shows the scene that is `now`.
    pub fn is_on(&self, answer: &Answer) -> bool {
        self.now.iter().all(|(s, id)| answer.on.get(s) == Some(id))
    }

    /// Every `next` can go on without waiting.
    pub fn is_ready(&self, answer: &Answer) -> bool {
        self.next.iter().all(|id| answer.ready.contains(id))
    }
}

/// An answer of the output, or the words for what is wrong with the message.
pub fn answer(text: &str) -> Result<Answer, String> {
    let value = state::checked(text)?;
    if value.get("type").and_then(Value::as_str) != Some("output") {
        return Err("That is no answer of an output: \"type\" must be \"output\".".to_string());
    }
    serde_json::from_value(value).map_err(|e| format!("That is no answer of an output: {e}."))
}
