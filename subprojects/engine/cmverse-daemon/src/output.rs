//! The messages of the contract with the output (`INTERFACE.md`): the scenes out, what is on in.

use std::collections::{BTreeMap, BTreeSet};

pub use cmverse_core::Answer;
use cmverse_core::{Air, Coming, Ready, Scene, Scenes as Message, Show};
use serde_json::{json, Value};

use crate::state::{self, VERSION};

/// The scenes message, and which ids an answer must hold to be in step with it.
pub struct Scenes {
    pub text: String,
    /// Screen to the id of its `now`, for the screens that can be drawn.
    now: BTreeMap<String, String>,
    next: Vec<String>,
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
fn picture(scene: Scene) -> Ready {
    let id = id(&json!(scene).to_string());
    Ready { id, scene }
}

/// What every screen shows and what Go will bring, as one message. `now` and `next` are null where a
/// scene cannot be drawn.
pub fn scenes(show: &Show) -> Scenes {
    let ahead = show.ahead().ok();
    let mut names: BTreeSet<&str> = show.screens().collect();
    names.extend(ahead.iter().flat_map(Air::screens));
    // Before the first live command only the look that Go would bring has screens, and a leading one.
    let leading = show
        .leading()
        .or_else(|| ahead.as_ref().and_then(Air::leading));
    let mut message = Message {
        leading: leading.map(str::to_string),
        screens: BTreeMap::new(),
    };
    let (mut now, mut next) = (BTreeMap::new(), Vec::new());
    for name in names {
        let live = show.scene(name).ok().map(picture);
        let coming = ahead.as_ref().and_then(|a| a.scene(name).ok()).map(picture);
        if let Some(r) = &live {
            now.insert(name.to_string(), r.id.clone());
        }
        next.extend(coming.iter().map(|r| r.id.clone()));
        message.screens.insert(
            name.to_string(),
            Coming {
                now: live,
                next: coming,
            },
        );
    }
    let mut value = json!({"v": VERSION, "type": "scenes"});
    if let (Some(envelope), Value::Object(body)) = (value.as_object_mut(), json!(message)) {
        envelope.extend(body);
    }
    Scenes {
        text: value.to_string(),
        now,
        next,
    }
}

impl Scenes {
    /// Every screen that can be drawn shows the scene that is `now`.
    pub fn is_on(&self, answer: &Answer) -> bool {
        self.now.iter().all(|(s, id)| answer.on.get(s) == Some(id))
    }

    /// The answer names something and every screen in it shows what is `now` here (ENG-06).
    pub fn shows(&self, answer: &Answer) -> bool {
        !answer.on.is_empty() && answer.on.iter().all(|(s, id)| self.now.get(s) == Some(id))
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

/// The screen of a picture message (UI-11), `None` for any other message of an output; a picture needs a string
/// `screen` and a string `png`.
pub fn seen(text: &str) -> Result<Option<String>, String> {
    let value = state::checked(text)?;
    if value.get("type").and_then(Value::as_str) != Some("picture") {
        return Ok(None);
    }
    let text = |key| value.get(key).and_then(Value::as_str);
    match (text("screen"), text("png")) {
        (Some(screen), Some(_)) => Ok(Some(screen.to_string())),
        _ => Err("That is no picture: \"screen\" and \"png\" must be text.".to_string()),
    }
}
