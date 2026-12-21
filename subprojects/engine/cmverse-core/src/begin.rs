//! What CMVERSE begins with (LAY-09): five layouts and two looks.

use std::collections::BTreeMap;

use crate::model::{
    Align, BoxContent, Color, Kind, Languages, Layout, LayoutBox, Library, Look, Plate, ScreenLook,
    TextStyle, VerticalAlign,
};

fn layout(id: &str, name: &str, boxes: Vec<LayoutBox>) -> Layout {
    Layout {
        id: id.to_string(),
        name: name.to_string(),
        width: 1920.0,
        height: 1080.0,
        safe: 0.05,
        boxes,
        zones: vec![],
        stage: id == "stage",
    }
}

fn text_box(
    (x, y, w, h): (f32, f32, f32, f32),
    content: BoxContent,
    style: TextStyle,
) -> LayoutBox {
    LayoutBox {
        x,
        y,
        w,
        h,
        content,
        opacity: 1.0,
        radius: 0.0,
        style,
        languages: Languages::First,
        second: None,
        chords: None,
        zone: None,
    }
}

/// The whole safe area: 5 % of the width and the height at every edge.
const SAFE: (f32, f32, f32, f32) = (96.0, 54.0, 1728.0, 972.0);

/// The stage's slide and next slide never shrink below 4 % of the height (LAY-06).
const STAGE_SMALLEST: f32 = 1080.0 * 0.04;

/// A slide box that shows the song's chords: bold, yellow, 60 % of the text's size.
fn with_chords(mut b: LayoutBox) -> LayoutBox {
    b.chords = Some(TextStyle {
        weight: 700,
        size: b.style.size * 0.6,
        color: [255, 214, 0, 255],
        ..TextStyle::default()
    });
    b
}

fn full_text(languages: Languages, size: f32, second: Option<TextStyle>) -> Vec<LayoutBox> {
    let style = TextStyle {
        size,
        ..TextStyle::default()
    };
    vec![LayoutBox {
        languages,
        second,
        ..text_box(SAFE, BoxContent::Slide, style)
    }]
}

fn screens(room: &str, stream: &str, stage: &str) -> BTreeMap<String, ScreenLook> {
    let both: BTreeMap<String, String> = [("Room", room), ("Stream", stream), ("Stage", stage)]
        .map(|(s, l)| (s.to_string(), l.to_string()))
        .into();
    both.into_iter()
        .map(|(screen, layout)| {
            let look = ScreenLook {
                kinds: [(Kind::Media, "title"), (Kind::Countdown, "title")]
                    .map(|(k, l)| (k, l.to_string()))
                    .into(),
                ..ScreenLook::from(layout)
            };
            (screen, look)
        })
        .collect()
}

fn look(id: &str, name: &str, room: &str) -> Look {
    Look {
        id: id.to_string(),
        name: name.to_string(),
        leading: Some("Room".to_string()),
        second_language: String::new(),
        screens: screens(room, "lower-third", "stage"),
    }
}

impl Library {
    /// Adds the five layouts and two looks to begin with where the library lacks their ids; what is there stays.
    pub fn begin(&mut self) {
        let grey: Color = [170, 170, 170, 255];
        let layouts = [
            layout(
                "full-text",
                "Full text",
                full_text(Languages::First, 80.0, None),
            ),
            layout(
                "lower-third",
                "Lower third",
                vec![text_box(
                    (96.0, 800.0, 1728.0, 220.0),
                    BoxContent::Slide,
                    TextStyle {
                        size: 56.0,
                        vertical: VerticalAlign::Bottom,
                        plate: Some(Plate {
                            per_line: false,
                            margin: 0.3,
                            color: [0, 0, 0, 160],
                        }),
                        ..TextStyle::default()
                    },
                )],
            ),
            layout(
                "title",
                "Title",
                vec![text_box(
                    SAFE,
                    BoxContent::Title,
                    TextStyle {
                        size: 100.0,
                        ..TextStyle::default()
                    },
                )],
            ),
            layout(
                "two-languages",
                "Two languages",
                full_text(
                    Languages::UnderEachOther,
                    72.0,
                    Some(TextStyle {
                        weight: 400,
                        size: 56.0,
                        color: [255, 225, 140, 255],
                        ..TextStyle::default()
                    }),
                ),
            ),
            layout(
                "stage",
                "Stage",
                vec![
                    text_box(
                        (96.0, 54.0, 1200.0, 70.0),
                        BoxContent::Title,
                        TextStyle {
                            size: 40.0,
                            color: grey,
                            align: Align::Left,
                            ..TextStyle::default()
                        },
                    ),
                    text_box(
                        (1320.0, 54.0, 504.0, 70.0),
                        BoxContent::Part,
                        TextStyle {
                            size: 48.0,
                            align: Align::Right,
                            ..TextStyle::default()
                        },
                    ),
                    with_chords(text_box(
                        (96.0, 140.0, 1728.0, 480.0),
                        BoxContent::Slide,
                        TextStyle {
                            size: 90.0,
                            smallest: STAGE_SMALLEST,
                            align: Align::Left,
                            vertical: VerticalAlign::Top,
                            ..TextStyle::default()
                        },
                    )),
                    text_box(
                        (96.0, 636.0, 1728.0, 50.0),
                        BoxContent::NextTitle,
                        TextStyle {
                            size: 32.0,
                            color: grey,
                            align: Align::Left,
                            ..TextStyle::default()
                        },
                    ),
                    with_chords(text_box(
                        (96.0, 696.0, 1728.0, 240.0),
                        BoxContent::NextSlide,
                        TextStyle {
                            size: 60.0,
                            smallest: STAGE_SMALLEST,
                            color: grey,
                            align: Align::Left,
                            vertical: VerticalAlign::Top,
                            ..TextStyle::default()
                        },
                    )),
                    text_box(
                        (96.0, 950.0, 1100.0, 76.0),
                        BoxContent::Arrangement,
                        TextStyle {
                            size: 40.0,
                            color: grey,
                            align: Align::Left,
                            ..TextStyle::default()
                        },
                    ),
                    text_box(
                        (1220.0, 950.0, 604.0, 76.0),
                        BoxContent::Note,
                        TextStyle {
                            size: 32.0,
                            color: [255, 190, 90, 255],
                            align: Align::Right,
                            ..TextStyle::default()
                        },
                    ),
                ],
            ),
        ];
        for l in layouts.into_iter().filter(|l| !self.gone.contains(&l.id)) {
            self.layouts.entry(l.id.clone()).or_insert(l);
        }
        for l in [
            look("service", "Service", "full-text"),
            look("two-languages", "Two languages", "two-languages"),
        ]
        .into_iter()
        .filter(|l| !self.gone.contains(&l.id))
        {
            self.looks.entry(l.id.clone()).or_insert(l);
        }
    }
}
