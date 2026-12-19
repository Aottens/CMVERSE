use serde::{Deserialize, Serialize};

use crate::model::{
    default_safe, one, BoxContent, Color, Content, LayerKind, Library, Look, PartLabel, Service,
    TextStyle,
};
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
    /// The part of the width and of the height that text keeps free at every edge.
    #[serde(default = "default_safe")]
    pub safe: f32,
    pub boxes: Vec<TextBox>,
}

/// A box with its text, or a shape when `fill` is set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub text: String,
    #[serde(default = "one")]
    pub opacity: f32,
    #[serde(default)]
    pub radius: f32,
    #[serde(default)]
    pub style: TextStyle,
    #[serde(default)]
    pub fill: Option<Color>,
    /// The texts of all the slides of the item, each once, in order: the size they share. Only for a slide box whose
    /// style has `same_size`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub same_size_as: Vec<String>,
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
    if matches!(item.content, Content::Blank { .. }) {
        return Ok(Scene::default());
    }
    let song = item.song(library);
    let title = item.title(song);
    let slides = item.slides(song);
    let mut text = slides.get(live.index).ok_or(CoreError::NoSlide)?.text;
    if let Some(label) = live.aside {
        let part = song.and_then(|s| s.parts.iter().find(|p| p.label == label));
        text = &part.ok_or(CoreError::NoPart(label))?.text;
    }

    let Some(screen_look) = look.screens.get(screen) else {
        return Ok(Scene::default());
    };
    // Only the slide layer exists yet.
    if !screen_look.layers.contains(&LayerKind::Slide) {
        return Ok(Scene::default());
    }
    let layout_id = screen_look.layout_for(item.content.kind());
    let layout = library
        .layouts
        .get(layout_id)
        .ok_or_else(|| CoreError::NoLayout {
            screen: screen.to_string(),
            layout: layout_id.to_string(),
        })?;
    // Each text once, in order: the slides of the item, not a part from aside that its arrangement leaves out.
    let every_text = || {
        let mut all: Vec<String> = Vec::new();
        for slide in &slides {
            if !all.iter().any(|t| t == slide.text) {
                all.push(slide.text.to_string());
            }
        }
        all
    };
    let boxes = layout
        .boxes
        .iter()
        .map(|b| {
            let (text, fill) = match &b.content {
                BoxContent::Slide => (text.to_string(), None),
                BoxContent::Title => (title.to_string(), None),
                BoxContent::Text(t) => (t.clone(), None),
                BoxContent::Shape(c) => (String::new(), Some(*c)),
            };
            let same = b.style.same_size && b.content == BoxContent::Slide;
            TextBox {
                x: b.x,
                y: b.y,
                w: b.w,
                h: b.h,
                text,
                opacity: b.opacity,
                radius: b.radius,
                style: b.style.clone(),
                fill,
                same_size_as: if same { every_text() } else { Vec::new() },
            }
        })
        .collect();
    Ok(Scene {
        slide: Some(Layer {
            width: layout.width,
            height: layout.height,
            safe: layout.safe,
            boxes,
        }),
    })
}
