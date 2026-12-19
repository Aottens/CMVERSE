use serde::{Deserialize, Serialize};

use crate::model::{
    default_safe, one, BoxContent, Color, Content, Languages, LayerKind, Library, Look, Part,
    PartLabel, Service, TextStyle,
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
    /// The second language in the same box; left out when the box shows one language (LAY-04).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second: Option<Second>,
}

/// The second language of a box: its text and type, and how it sits with the first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Second {
    pub text: String,
    pub style: TextStyle,
    /// Line by line with the first; false: a block under it.
    pub line_by_line: bool,
    /// The translations at the places of the box's `same_size_as`, empty where a slide has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub same_size_as: Vec<String>,
}

/// The translation a look asks of a part: the named language, else the first by name; blank is none.
fn translation<'a>(part: Option<&'a Part>, look: &Look) -> Option<&'a str> {
    let t = &part?.translations;
    let found = if look.second_language.is_empty() {
        t.values().next()
    } else {
        t.get(&look.second_language)
    };
    found.map(String::as_str).filter(|s| !s.trim().is_empty())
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
    let slide = slides.get(live.index).ok_or(CoreError::NoSlide)?;
    let mut text = slide.text;
    let part_of = |label: Option<PartLabel>| {
        let label = label?;
        song.and_then(|s| s.parts.iter().find(|p| p.label == label))
    };
    let mut live_part = part_of(slide.label);
    if let Some(label) = live.aside {
        live_part = part_of(Some(label));
        text = &live_part.ok_or(CoreError::NoPart(label))?.text;
    }
    let live_second = translation(live_part, look);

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
    // The pairs of the item (first, translation), each once, in order.
    let every_pair = || {
        let mut all: Vec<(String, String)> = Vec::new();
        for slide in &slides {
            let t = translation(part_of(slide.label), look).unwrap_or_default();
            if !all.iter().any(|(f, s)| f == slide.text && s == t) {
                all.push((slide.text.to_string(), t.to_string()));
            }
        }
        all
    };
    let boxes = layout
        .boxes
        .iter()
        .map(|b| {
            let slide_box = b.content == BoxContent::Slide;
            let languages = if slide_box {
                b.languages
            } else {
                Languages::First
            };
            let (text, fill) = match &b.content {
                BoxContent::Slide if languages == Languages::Second => {
                    (live_second.unwrap_or(text).to_string(), None)
                }
                BoxContent::Slide => (text.to_string(), None),
                BoxContent::Title => (title.to_string(), None),
                BoxContent::Text(t) => (t.clone(), None),
                BoxContent::Shape(c) => (String::new(), Some(*c)),
            };
            let both = matches!(languages, Languages::LineByLine | Languages::UnderEachOther);
            let same = b.style.same_size && slide_box;
            let pairs = if same && both {
                every_pair()
            } else {
                Vec::new()
            };
            let second_text = live_second.or(same.then_some(""));
            let second = second_text.filter(|_| both).map(|t| Second {
                text: t.to_string(),
                style: b.second.clone().unwrap_or_else(|| b.style.clone()),
                line_by_line: languages == Languages::LineByLine,
                same_size_as: pairs.iter().map(|(_, s)| s.clone()).collect(),
            });
            let same_size_as = if !same {
                Vec::new()
            } else if both {
                pairs.into_iter().map(|(f, _)| f).collect()
            } else if languages == Languages::Second {
                let mut all: Vec<String> = Vec::new();
                for sl in &slides {
                    let t = translation(part_of(sl.label), look).unwrap_or(sl.text);
                    if !all.iter().any(|a| a == t) {
                        all.push(t.to_string());
                    }
                }
                all
            } else {
                every_text()
            };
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
                same_size_as,
                second,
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
