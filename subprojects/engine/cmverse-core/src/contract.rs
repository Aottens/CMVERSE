//! The messages of the contract with the output (`INTERFACE.md`), as the daemon and the output both read and write
//! them. The envelope (`v`, `type`) is not part of these types.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Scene;

/// What every screen shows and what Go will bring.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Scenes {
    /// The screen an output shows that was not told another; an older daemon does not say.
    #[serde(default)]
    pub leading: Option<String>,
    pub screens: BTreeMap<String, Coming>,
    /// The routes of this computer (OUT-01); none until one is set, then the output shows the leading screen whole.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<Output>,
    /// The outputs, by name, that show the test picture in place of their routes (OUT-08).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub test: Vec<String>,
}

/// One output of this computer and what goes to it. A route names a screen and an output, never the output's kind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Output {
    pub name: String,
    /// A display's identity, as `cmverse-output displays` prints it: the one kind of output there is today.
    pub display: Option<String>,
    /// Size of the output in pixels.
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    pub routes: Vec<Route>,
}

/// A screen, or a part of it, placed on an output.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Route {
    pub screen: String,
    /// The part of the screen, in fractions of it (0 to 1); `null` is the whole screen.
    pub part: Option<Rect>,
    /// Where it goes on the output, in the output's pixels; `null` is the whole output.
    pub place: Option<Rect>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// `null` where the scene cannot be drawn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coming {
    pub now: Option<Ready>,
    pub next: Option<Ready>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ready {
    pub id: String,
    pub scene: Scene,
}

/// What an output says it has on, what is ready and what it cannot do. Every key is always there.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Answer {
    pub on: BTreeMap<String, String>,
    pub ready: Vec<String>,
    pub failed: Vec<Failed>,
    /// Every display of this computer; an older output does not say.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub displays: Vec<Monitor>,
    /// The state of each output asked for, by its name; an older output does not say.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub outputs: BTreeMap<String, OutputState>,
}

/// A display of this computer, as the Screens page shows it (OUT-02).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Monitor {
    /// The identity, as `cmverse-output displays` prints it.
    pub display: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub rate: f64,
    pub main: bool,
    /// The name of the display whose picture this one shows as well.
    pub mirrors: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    On,
    Waiting,
    Gone,
}

/// One output: its state, its display's identity and, unless it is on, why in words (OUT-09).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputState {
    pub state: State,
    pub display: Option<String>,
    pub why: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Failed {
    pub text: String,
}
