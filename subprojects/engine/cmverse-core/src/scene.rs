use serde::{Deserialize, Serialize};

use crate::chords::{moved, without_chords};
use crate::model::{
    default_safe, one, BoxContent, Color, Content, Item, Languages, LayerKind, Layout, LayoutBox,
    Library, Look, Part, PartLabel, Service, Song, TextStyle,
};
use crate::{CoreError, Rect};

/// What is live. Later commands change it; nothing else does.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LiveState {
    pub slide: Option<LiveSlide>,
    /// What was taken away and not brought back (LIV-07), the last one at the end.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub taken: Vec<Taken>,
    /// What follows the last slide of the live item when that is not simply the next item: where a song off the
    /// list returns to (LIV-03).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<LiveSlide>,
}

/// One thing that takes a picture away: the black of a start (ENG-08), *Black* (LIV-08) and the clears (LIV-06).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Taken {
    Start,
    Black,
    /// F2: the slide.
    Slide,
    /// F1: all layers.
    All,
}

impl LiveState {
    /// Every screen is black although a slide is live, since a start.
    pub fn after_start(&self) -> bool {
        self.taken.contains(&Taken::Start)
    }

    /// *Black* is on.
    pub fn black(&self) -> bool {
        self.taken.contains(&Taken::Black)
    }

    /// The slide layer is cleared.
    pub fn cleared(&self) -> bool {
        self.taken.contains(&Taken::Slide) || self.taken.contains(&Taken::All)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveSlide {
    pub item: String,
    /// The place in the arrangement, also while a part from aside is shown.
    pub index: usize,
    /// A part of the song that is shown although its arrangement does not have it.
    #[serde(default)]
    pub aside: Option<PartLabel>,
    /// Which slide of the part from aside is shown; 0 otherwise (SNG-06).
    #[serde(default, skip_serializing_if = "first_piece")]
    pub piece: usize,
}

fn first_piece(piece: &usize) -> bool {
    *piece == 0
}

impl LiveSlide {
    pub(crate) fn at(item: &str, index: usize) -> LiveSlide {
        LiveSlide {
            item: item.to_string(),
            index,
            aside: None,
            piece: 0,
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
    /// The part of the canvas that is shown, in canvas units; none: all of it (LAY-07).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<Rect>,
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
    /// A piece of the text drawn in its own type; only in an arrangement box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<Mark>,
    /// The type of the chords: set when the text keeps its chord marks `[G]` for the drawing to put over their letters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chords: Option<TextStyle>,
}

/// A piece of the text, in bytes, drawn in its own type: the live place in an arrangement (LAY-06).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub start: usize,
    pub end: usize,
    pub style: TextStyle,
}

/// The mark's colour when the box has no second type.
const MARK_COLOR: Color = [255, 214, 0, 255];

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

/// A slide a box can show, with what its translations and its one size are drawn from.
struct Target<'a> {
    song: Option<&'a Song>,
    slides: Vec<crate::model::Slide<'a>>,
    text: &'a str,
    part: Option<&'a Part>,
    /// The key of the service item, to which the chords move (SNG-13).
    key: Option<&'a str>,
}

fn key_of(item: &Item) -> Option<&str> {
    match &item.content {
        Content::Song { key, .. } => key.as_deref(),
        _ => None,
    }
}

impl Target<'_> {
    /// The chord type of a box that asks for it, when this slide is a song's and the box shows the first language.
    fn asks(&self, b: &LayoutBox) -> Option<TextStyle> {
        b.chords
            .clone()
            .filter(|_| self.song.is_some() && b.languages != Languages::Second)
    }

    /// What a slide box shows of this slide: text, second language, and the texts that share one size (LAY-03, LAY-04).
    fn show(&self, b: &LayoutBox, look: &Look) -> (String, Option<Second>, Vec<String>) {
        let languages = b.languages;
        let second_of = translation(self.part, look);
        // A song's text keeps its chord marks only for a box that asks; a translation never has them.
        let song = self.song.is_some();
        let asks = self.asks(b).is_some();
        let keys = self.song.and_then(|s| s.key.as_deref()).zip(self.key);
        let first = |t: &str| match (song && !asks, keys) {
            (true, _) => without_chords(t),
            (false, Some((from, to))) => moved(t, from, to),
            (false, None) => t.to_string(),
        };
        let plain = |t: &str| match song {
            true => without_chords(t),
            false => t.to_string(),
        };
        let text = match languages {
            Languages::Second => plain(second_of.unwrap_or(self.text)),
            _ => first(self.text),
        };
        let both = matches!(languages, Languages::LineByLine | Languages::UnderEachOther);
        let same = b.style.same_size;
        // The pairs of the item (first, translation), each once, in order.
        let pairs = || {
            let mut all: Vec<(String, String)> = Vec::new();
            for slide in &self.slides {
                let t = translation(slide.part, look).unwrap_or_default();
                if !all.iter().any(|(f, s)| f == slide.text && s == t) {
                    all.push((slide.text.to_string(), t.to_string()));
                }
            }
            all
        };
        let pairs = if same && both { pairs() } else { Vec::new() };
        let second = second_of
            .or(same.then_some(""))
            .filter(|_| both)
            .map(|t| Second {
                text: plain(t),
                style: b.second.clone().unwrap_or_else(|| b.style.clone()),
                line_by_line: languages == Languages::LineByLine,
                same_size_as: pairs.iter().map(|(_, s)| plain(s)).collect(),
            });
        // Each text once, in order: the slides of the item, not a part from aside that its arrangement leaves out.
        let each_once = |text_of: &dyn Fn(&crate::model::Slide) -> String| {
            let mut all: Vec<String> = Vec::new();
            for slide in &self.slides {
                let t = text_of(slide);
                if !all.contains(&t) {
                    all.push(t);
                }
            }
            all
        };
        let same_size_as = if !same {
            Vec::new()
        } else if both {
            pairs.into_iter().map(|(f, _)| first(&f)).collect()
        } else if languages == Languages::Second {
            each_once(&|sl| plain(translation(sl.part, look).unwrap_or(sl.text)))
        } else {
            each_once(&|sl| first(sl.text))
        };
        (text, second, same_size_as)
    }
}

/// The slide Go brings after `index` of the live item `pos`: the next of the item, else the first of the next item
/// with slides (LIV-01, on the air); `after` in place of the latter (LIV-03).
fn next_target<'a>(
    library: &'a Library,
    service: &'a Service,
    pos: usize,
    index: usize,
    after: Option<&LiveSlide>,
) -> Option<(&'a Item, Target<'a>)> {
    let pick = |item: &'a Item, at: usize| {
        let song = item.song(library);
        let slides = item.slides(library);
        let slide = slides.get(at)?;
        let (text, part) = (slide.text, slide.part);
        Some((
            item,
            Target {
                song,
                slides,
                text,
                part,
                key: key_of(item),
            },
        ))
    };
    let here = service.items.get(pos)?;
    pick(here, index.saturating_add(1)).or_else(|| {
        if let Some(after) = after {
            let item = service.item(&after.item)?;
            let (item, mut target) = pick(item, after.index)?;
            if let Some(label) = after.aside {
                let song = target.song?;
                let (at, p) = (song.parts.iter().enumerate()).find(|(_, p)| p.label == label)?;
                let slide = library.part_slides(song, at, p).nth(after.piece)?;
                (target.text, target.part) = (slide.text, slide.part);
            }
            return Some((item, target));
        }
        let mut rest = service.items.iter().skip(pos.saturating_add(1));
        rest.find_map(|i| pick(i, 0))
    })
}

/// The labels of an arrangement in Go order, once for all the slides of a part, and where the one with the slide at
/// `index` sits in them, in bytes.
fn arrangement(slides: &[crate::model::Slide], index: usize) -> (String, Option<(usize, usize)>) {
    let mut text = String::new();
    let (mut last, mut mark) = (None, None);
    for (i, slide) in slides.iter().enumerate() {
        let Some(label) = slide.label else {
            continue;
        };
        if slide.piece == 0 {
            if !text.is_empty() {
                text.push(' ');
            }
            let start = text.len();
            text.push_str(&label.to_string());
            last = Some((start, text.len()));
        }
        if i == index {
            mark = last;
        }
    }
    (text, mark)
}

/// A box of a layout as a box of a scene, its place counted from its zone.
fn text_box(layout: &Layout, b: &LayoutBox, text: String) -> TextBox {
    // Counted from the zone's corner when the layout has the zone (the first by that name).
    let (zx, zy) = b
        .zone
        .as_ref()
        .and_then(|n| layout.zones.iter().find(|z| &z.name == n))
        .map_or((0.0, 0.0), |z| (z.x, z.y));
    TextBox {
        x: b.x + zx,
        y: b.y + zy,
        w: b.w,
        h: b.h,
        text,
        opacity: b.opacity,
        radius: b.radius,
        style: b.style.clone(),
        fill: None,
        same_size_as: Vec::new(),
        second: None,
        mark: None,
        chords: None,
    }
}

fn layer(layout: &Layout, boxes: Vec<TextBox>) -> Layer {
    Layer {
        width: layout.width,
        height: layout.height,
        safe: layout.safe,
        view: None,
        boxes,
    }
}

/// A layer with only the slide box `b`, showing this piece of a song at its own size: what is measured (SNG-06).
pub(crate) fn measured(
    layout: &Layout,
    b: &LayoutBox,
    look: &Look,
    song: &Song,
    piece: &Part,
) -> Layer {
    let mut b = b.clone();
    b.style.same_size = false;
    let target = Target {
        song: Some(song),
        slides: Vec::new(),
        text: &piece.text,
        part: Some(piece),
        key: None,
    };
    let (text, second, _) = target.show(&b, look);
    let shown = TextBox {
        second,
        chords: target.asks(&b),
        ..text_box(layout, &b, text)
    };
    layer(layout, vec![shown])
}

/// What `screen` shows now. Order of checks: the black of a start and *Black*, then what `uncovered` checks.
pub fn scene(
    library: &Library,
    service: &Service,
    look: &Look,
    live: &LiveState,
    screen: &str,
) -> Result<Scene, CoreError> {
    // Decided for the screen asked, not again for the one a zone shows, and before anything can fail.
    if live.after_start() || (live.black() && look.covered(screen, library)) {
        return Ok(Scene::default());
    }
    uncovered(library, service, look, live, screen)
}

/// The scene of a screen that nothing covers. Order of checks: nothing live, item and slide, then look and layout.
fn uncovered(
    library: &Library,
    service: &Service,
    look: &Look,
    live: &LiveState,
    screen: &str,
) -> Result<Scene, CoreError> {
    if let Some(zone) = look.screens.get(screen).and_then(|s| s.zone.as_ref()) {
        // Only this screen fails for a zone of a screen the look lacks or that shows a zone itself.
        look.check_zone(screen, zone)?;
        return seen_through(library, service, look, live, &zone.screen, &zone.zone);
    }
    let cleared = live.cleared();
    let after = live.after.as_ref();
    let Some(live) = &live.slide else {
        return Ok(Scene::default());
    };
    let item = service.item(&live.item).ok_or(CoreError::NoItem)?;
    if matches!(item.content, Content::Blank { .. }) {
        return Ok(Scene::default());
    }
    let song = item.song(library);
    let title = item.title(song);
    let slides = item.slides(library);
    let slide = slides.get(live.index).ok_or(CoreError::NoSlide)?;
    let mut text = slide.text;
    let mut live_part = slide.part;
    let mut part_label = slide.label;
    // The slide of the same part from aside that Go brings next.
    let mut aside_next = None;
    if let Some(label) = live.aside {
        let mut of_part = song
            .and_then(|s| {
                let (at, p) = s.parts.iter().enumerate().find(|(_, p)| p.label == label)?;
                Some(library.part_slides(s, at, p).skip(live.piece))
            })
            .ok_or(CoreError::NoPart(label))?;
        let shown = of_part.next().ok_or(CoreError::NoPart(label))?;
        (text, live_part, part_label) = (shown.text, shown.part, Some(label));
        aside_next = of_part.next();
    }
    let (arranged, place) = arrangement(&slides, live.index);
    let next_piece = aside_next.map(|s| {
        let target = Target {
            song,
            slides: slides.clone(),
            text: s.text,
            part: s.part,
            key: key_of(item),
        };
        (item, target)
    });
    let current = Target {
        song,
        slides,
        text,
        part: live_part,
        key: key_of(item),
    };
    let pos = service.items.iter().position(|i| i.id == item.id);
    let next = next_piece
        .or_else(|| pos.and_then(|pos| next_target(library, service, pos, live.index, after)));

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
    // A clear takes the slide away; a stage keeps what comes (LIV-06).
    if cleared && !layout.stage {
        return Ok(Scene::default());
    }
    let boxes = layout
        .boxes
        .iter()
        .map(|b| {
            let mut second = None;
            let mut same_size_as = Vec::new();
            let mut mark = None;
            let mut fill = None;
            let mut chords = None;
            let text = match &b.content {
                BoxContent::Slide if cleared => String::new(),
                BoxContent::Slide => {
                    let shown = current.show(b, look);
                    chords = current.asks(b);
                    (second, same_size_as) = (shown.1, shown.2);
                    shown.0
                }
                BoxContent::NextSlide => match &next {
                    Some((_, target)) => {
                        let shown = target.show(b, look);
                        chords = target.asks(b);
                        (second, same_size_as) = (shown.1, shown.2);
                        shown.0
                    }
                    None => String::new(),
                },
                BoxContent::NextTitle => match &next {
                    Some((next_item, _)) if next_item.id != item.id => {
                        next_item.title(next_item.song(library)).to_string()
                    }
                    _ => String::new(),
                },
                BoxContent::Part if cleared => String::new(),
                BoxContent::Part => part_label.map(|l| l.to_string()).unwrap_or_default(),
                BoxContent::Arrangement => {
                    mark = place.map(|(start, end)| {
                        let mut style = b.second.clone().unwrap_or_else(|| b.style.clone());
                        if b.second.is_none() {
                            style.color = MARK_COLOR;
                        }
                        Mark { start, end, style }
                    });
                    arranged.clone()
                }
                BoxContent::Note => item.note.clone(),
                BoxContent::Title => title.to_string(),
                BoxContent::Text(t) => t.clone(),
                BoxContent::Shape(c) => {
                    fill = Some(*c);
                    String::new()
                }
            };
            TextBox {
                fill,
                same_size_as,
                second,
                mark,
                chords,
                ..text_box(layout, b, text)
            }
        })
        .collect();
    Ok(Scene {
        slide: Some(layer(layout, boxes)),
    })
}

/// The scene of `screen`, seen through its zone `zone` when its layout of the moment has one (LAY-07).
fn seen_through(
    library: &Library,
    service: &Service,
    look: &Look,
    live: &LiveState,
    screen: &str,
    zone: &str,
) -> Result<Scene, CoreError> {
    let mut scene = uncovered(library, service, look, live, screen)?;
    let kind = live
        .slide
        .as_ref()
        .and_then(|l| service.item(&l.item))
        .and_then(|i| i.content.kind());
    let layout = look
        .screens
        .get(screen)
        .and_then(|s| library.layouts.get(s.layout_for(kind)));
    let rect = layout
        .and_then(|l| l.zones.iter().find(|z| z.name == zone))
        .map(|z| Rect {
            x: z.x,
            y: z.y,
            w: z.w,
            h: z.h,
        });
    if let Some(layer) = scene.slide.as_mut() {
        layer.view = rect;
    }
    Ok(scene)
}
