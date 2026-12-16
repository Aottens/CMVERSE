//! The core of CMVERSE: the data model and the scene a screen shows. Pure: no I/O, no clock; time and
//! everything else comes in as a parameter. Errors are values, worded for the operator.

mod model;
mod scene;

pub use model::{
    BoxContent, Content, Item, Layout, LayoutBox, Library, Look, Part, PartLabel, Service, Song,
};
pub use scene::{scene, Layer, LiveSlide, LiveState, Scene, TextBox};

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum CoreError {
    #[error("“{0}” is not a part of a song: a letter and a number, such as V2.")]
    NotALabel(String),
    #[error("That item is not in the service.")]
    NoItem,
    #[error("That slide does not exist.")]
    NoSlide,
    #[error("This song has no {0}.")]
    NoPart(PartLabel),
    #[error("The screen {screen} has no layout: “{layout}” does not exist any more.")]
    NoLayout { screen: String, layout: String },
}
