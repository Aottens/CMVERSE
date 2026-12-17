//! What only one system has (ADR-004): the displays, the windows on them, the pictures handed to the glass. The names
//! are the same on every system; nothing outside this folder names an operating system.

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::*;

#[cfg(not(target_os = "macos"))]
mod none;
#[cfg(not(target_os = "macos"))]
pub use none::*;

/// How much of a display a window covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cover {
    All,
    /// The middle third in both directions, for the numbers: the operator keeps the rest of the picture.
    Middle,
    /// An ordinary window beside the app, for trying only: it keeps its own place and size.
    Window,
}
