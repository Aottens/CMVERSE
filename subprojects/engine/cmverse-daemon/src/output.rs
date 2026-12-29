//! The messages of the contract with the output (`INTERFACE.md`): the scenes out, what is on in.

use std::collections::{BTreeMap, BTreeSet};

pub use cmverse_core::Answer;
use cmverse_core::{Air, Coming, Output, Ready, Route, Scene, Scenes as Message, Show, State};
use serde_json::{json, Value};

use crate::state::{self, VERSION};

/// The scenes message, and which ids an answer must hold to be in step with it.
pub struct Scenes {
    pub text: String,
    /// Screen to the id of its `now`, for the screens that can be drawn.
    now: BTreeMap<String, String>,
    /// Screen to the id of its `next`.
    next: BTreeMap<String, String>,
    /// The screens that count for `is_on` and `is_ready` (OUT-12): those with a route, else the leading one.
    counted: BTreeSet<String>,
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
pub fn picture(scene: Scene) -> Ready {
    let id = id(&json!(scene).to_string());
    Ready { id, scene }
}

/// What every screen shows and what Go will bring, as one message. `now` and `next` are null where a
/// scene cannot be drawn.
pub fn scenes(show: &Show, outputs: &[Output], test: &BTreeSet<String>) -> Scenes {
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
        outputs: outputs.to_vec(),
        test: test.iter().cloned().collect(),
    };
    let counted: BTreeSet<String> = if outputs.is_empty() {
        message.leading.iter().cloned().collect()
    } else {
        outputs
            .iter()
            .flat_map(|o| o.routes.iter().map(|r| r.screen.clone()))
            .collect()
    };
    let (mut now, mut next) = (BTreeMap::new(), BTreeMap::new());
    for name in names {
        let live = show.scene(name).ok().map(picture);
        let coming = ahead.as_ref().and_then(|a| a.scene(name).ok()).map(picture);
        if let Some(r) = &live {
            now.insert(name.to_string(), r.id.clone());
        }
        if let Some(r) = &coming {
            next.insert(name.to_string(), r.id.clone());
        }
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
        counted,
    }
}

/// The outputs of this computer for the Screens page (OUT-09): those of the routes, or until a route is set the one
/// named `""` that carries the leading screen. State, why and display come from the first answer that names it.
pub fn outputs(
    show: &Show,
    routes: &[Output],
    answers: &[&Answer],
    test: &BTreeSet<String>,
) -> Vec<Value> {
    let ahead = show.ahead().ok();
    let leading = show
        .leading()
        .or_else(|| ahead.as_ref().and_then(Air::leading));
    let one;
    let routed: &[Output] = if routes.is_empty() {
        one = [Output {
            name: String::new(),
            display: None,
            width: 0,
            height: 0,
            routes: leading
                .map(|screen| Route {
                    screen: screen.to_string(),
                    part: None,
                    place: None,
                })
                .into_iter()
                .collect(),
        }];
        &one
    } else {
        routes
    };
    routed
        .iter()
        .map(|o| {
            let mut screens: Vec<&str> = Vec::new();
            for r in &o.routes {
                if !screens.contains(&r.screen.as_str()) {
                    screens.push(&r.screen);
                }
            }
            let told = answers.iter().find_map(|a| a.outputs.get(&o.name));
            let display = told.and_then(|t| t.display.clone()).or(o.display.clone());
            json!({"name": o.name, "display": display, "screens": screens,
                   "state": told.map_or(State::Waiting, |t| t.state), "why": told.and_then(|t| t.why.clone()),
                   "test": test.contains(&o.name)})
        })
        .collect()
}

impl Scenes {
    /// Every counted screen that can be drawn shows the scene that is `now` (OUT-12).
    pub fn is_on(&self, answer: &Answer) -> bool {
        (self.now.iter())
            .filter(|(s, _)| self.counted.contains(*s))
            .all(|(s, id)| answer.on.get(s) == Some(id))
    }

    /// The answer names something and every screen in it shows what is `now` here (ENG-06).
    pub fn shows(&self, answer: &Answer) -> bool {
        !answer.on.is_empty() && answer.on.iter().all(|(s, id)| self.now.get(s) == Some(id))
    }

    /// Every counted `next` can go on without waiting (OUT-12).
    pub fn is_ready(&self, answer: &Answer) -> bool {
        (self.next.iter())
            .filter(|(s, _)| self.counted.contains(*s))
            .all(|(_, id)| answer.ready.contains(id))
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

/// A message of an output that is not an answer.
pub enum Seen {
    /// The picture of a screen (UI-11), by its screen.
    Picture(String),
    /// The picture of a layout being edited (LAY-08).
    LayoutPicture,
    /// The picture of a slide (UI-08), by the id of its scene.
    SlidePicture(String),
    /// Anything else: it is an answer.
    Other,
}

/// What kind of message an output sent. A picture needs a string `screen` and `png`; a layout picture a string
/// `layout`, `id` and `png`; a slide picture a string `id` and a `png` that is a string or null.
pub fn seen(text: &str) -> Result<Seen, String> {
    let value = state::checked(text)?;
    let text = |key| value.get(key).and_then(Value::as_str);
    match value.get("type").and_then(Value::as_str) {
        Some("picture") => match (text("screen"), text("png")) {
            (Some(screen), Some(_)) => Ok(Seen::Picture(screen.to_string())),
            _ => Err("That is no picture: \"screen\" and \"png\" must be text.".to_string()),
        },
        Some("layout_picture") => match (text("layout"), text("id"), text("png")) {
            (Some(_), Some(_), Some(_)) => Ok(Seen::LayoutPicture),
            _ => Err(
                "That is no picture of a layout: \"layout\", \"id\" and \"png\" must be text."
                    .to_string(),
            ),
        },
        Some("slide_picture") => match (text("id"), value.get("png")) {
            (Some(id), Some(Value::String(_) | Value::Null)) => {
                Ok(Seen::SlidePicture(id.to_string()))
            }
            _ => Err(
                "That is no picture of a slide: \"id\" must be text and \"png\" text or null."
                    .to_string(),
            ),
        },
        _ => Ok(Seen::Other),
    }
}

/// The message that has an output draw a layout being edited (LAY-08), with the id of its scene.
pub fn draw_layout(layout: &str, scene: Scene) -> String {
    let Ready { id, scene } = picture(scene);
    json!({"v": VERSION, "type": "draw_layout", "layout": layout, "id": id, "scene": scene})
        .to_string()
}
