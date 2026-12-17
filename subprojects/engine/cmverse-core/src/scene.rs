use serde::{Deserialize, Serialize};

use crate::model::{BoxContent, Library, Look, PartLabel, Service};
use crate::CoreError;

/// What is live. Later commands change it; nothing else does.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LiveState {
    pub slide: Option<LiveSlide>,
    /// Every screen is black although `slide` is live: set after a start (ENG-08), taken away by any live command.
    #[serde(default)]
    pub black: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveSlide {
    pub item: String,
    /// The place in the arrangement, also while a part from aside is shown.
    pub index: usize,
    /// A part of the song that is shown although its arrangement does not have it.
    #[serde(default)]
    pub aside: Option<PartLabel>,
}

impl LiveSlide {
    pub(crate) fn at(item: &str, index: usize) -> LiveSlide {
        LiveSlide {
            item: item.to_string(),
            index,
            aside: None,
        }
    }
}

/// One field per layer of live.md; this build has only the slide.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Scene {
    pub slide: Option<Layer>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub width: f32,
    pub height: f32,
    pub boxes: Vec<TextBox>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub text: String,
}

/// What `screen` shows now. Order of checks: nothing live, item and slide, then look and layout.
pub fn scene(
    library: &Library,
    service: &Service,
    look: &Look,
    live: &LiveState,
    screen: &str,
) -> Result<Scene, CoreError> {
    if live.black {
        return Ok(Scene::default());
    }
    let Some(live) = &live.slide else {
        return Ok(Scene::default());
    };
    let item = service.item(&live.item).ok_or(CoreError::NoItem)?;
    let song = item.song(library);
    let title = item.title(song);
    let slides = item.slides(song);
    let mut text = slides.get(live.index).ok_or(CoreError::NoSlide)?.text;
    if let Some(label) = live.aside {
        let part = song.and_then(|s| s.parts.iter().find(|p| p.label == label));
        text = &part.ok_or(CoreError::NoPart(label))?.text;
    }

    let Some(layout_id) = look.screens.get(screen) else {
        return Ok(Scene::default());
    };
    let layout = library
        .layouts
        .get(layout_id)
        .ok_or_else(|| CoreError::NoLayout {
            screen: screen.to_string(),
            layout: layout_id.clone(),
        })?;
    let boxes = layout
        .boxes
        .iter()
        .map(|b| TextBox {
            x: b.x,
            y: b.y,
            w: b.w,
            h: b.h,
            text: match b.content {
                BoxContent::Slide => text.to_string(),
                BoxContent::Title => title.to_string(),
            },
        })
        .collect();
    Ok(Scene {
        slide: Some(Layer {
            width: layout.width,
            height: layout.height,
            boxes,
        }),
    })
}
