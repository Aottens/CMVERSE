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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Failed {
    pub text: String,
}
