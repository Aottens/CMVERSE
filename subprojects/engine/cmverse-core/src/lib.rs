//! The core of CMVERSE: the data model and the scene a screen shows. Pure: no I/O, no clock; time and
//! everything else comes in as a parameter. Errors are values, worded for the operator.

mod begin;
mod breaks;
mod chords;
mod contract;
mod model;
mod scene;
mod search;
mod show;
mod text;

pub use chords::{chords, is_chord, without_chords, Chord};
pub use contract::{
    Answer, Coming, Failed, Monitor, Output, OutputState, Ready, Rect, Route, Scenes, State,
};
pub use model::{
    Align, BoxContent, Color, Content, Item, Kind, Languages, LayerKind, Layout, LayoutBox,
    Library, Look, Outline, Part, PartLabel, Plate, ScreenLook, Service, Shadow, Slide, Song,
    TextStyle, VerticalAlign, Zone, ZoneOf,
};
pub use scene::{scene, Layer, LiveSlide, LiveState, Mark, Scene, Second, Taken, TextBox};
pub use search::phrase;
pub use show::{Air, Command, Place, Prepared, Show, Shown};
pub use text::{heading, Known, Typed};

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
    #[error("{0} is not sung in this arrangement.")]
    NeverSung(PartLabel),
    #[error("A later {label} with other words is not sung: give it its own label, such as {name}, sung with {free}.")]
    LaterPart {
        label: PartLabel,
        name: String,
        free: PartLabel,
    },
    #[error("The screen {screen} has no layout: “{layout}” does not exist any more.")]
    NoLayout { screen: String, layout: String },
    #[error("The screen {screen} shows a zone of {of}, which this look does not have.")]
    ZoneOfMissing { screen: String, of: String },
    #[error("The screen {screen} shows a zone of {of}, which shows a zone itself.")]
    ZoneOfZone { screen: String, of: String },
    #[error("The layout “{layout}” must be 16 to 16384 units on each side.")]
    LayoutSize { layout: String },
    #[error("A zone of the layout “{0}” has no name.")]
    NoZoneName(String),
    #[error("The layout “{layout}” has two zones named {zone}.")]
    DoubleZone { layout: String, zone: String },
    #[error("The zone {zone} does not lie inside the layout “{layout}”.")]
    ZoneOutside { layout: String, zone: String },
    #[error("Boxes {a} and {b} of the stage layout “{layout}” lie over each other.")]
    StageOverlap { layout: String, a: usize, b: usize },
    #[error("The layout “{layout}” is used by the look “{look}”, so it cannot be removed.")]
    LayoutInUse { layout: String, look: String },
    #[error("The slide that is on is not in the song any more, so there is nothing to update. Go brings the next one.")]
    LiveSlideGone,
    #[error("The service has no slides.")]
    NoSlides,
    #[error("This is the last slide of the service.")]
    LastSlide,
    #[error("There is no slide before this one.")]
    FirstSlide,
    #[error("No song is live.")]
    NoSong,
    #[error("The look “{0}” does not exist any more.")]
    NoLook(String),
    #[error("This item is live, so it cannot be removed.")]
    LiveItem,
    #[error("Two items in the service have the same id: {0}.")]
    DoubleItem(String),
    #[error("A song needs a title.")]
    NoTitle,
    #[error("That song is not in the library any more.")]
    SongGone,
    #[error("The id “{0}” was used before: a new song gets a new one.")]
    IdUsed(String),
    #[error("The time between two presses of Go is at most 2 seconds.")]
    GoGuard,
}
