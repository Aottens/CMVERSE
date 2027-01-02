//! The messages of `INTERFACE.md`: the state out, commands in.

use std::path::PathBuf;

use cmverse_core::{
    without_chords, Air, Command, Content, CoreError, Item, Known, Layout, LiveSlide, Monitor,
    Output, Part, PartLabel, Place, Show, Song, Typed,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::import;
use crate::slides::What;

pub const VERSION: u64 = 1;

/// An item as the state says it.
fn item_of(show: &Show, item: &Item) -> Value {
    let kind = match item.content {
        Content::Song { .. } => "song",
        Content::Slides { .. } => "slides",
        Content::Heading { .. } => "heading",
        Content::Media { .. } => "media",
        Content::Countdown { .. } => "countdown",
        Content::Blank { .. } => "blank",
    };
    let shown = |slides: Vec<cmverse_core::Slide>| -> Vec<Value> {
        slides
            .iter()
            .map(|s| json!({"label": s.label, "text": show.shown(item, s.text)}))
            .collect()
    };
    json!({"id": item.id, "kind": kind, "title": show.title(item), "key": show.key(item),
           "slides": shown(show.slides(item)), "aside": shown(show.aside(item))})
}

/// A place as `live` says it, with `gone` when the slide is not there any more (LIV-09).
fn place_of(place: Place) -> Value {
    let mut live = json!(place.slide);
    if let (true, Some(live)) = (place.gone, live.as_object_mut()) {
        live.insert("gone".into(), true.into());
    }
    live
}

/// The whole state as one JSON text. `lines` are those of the daemon itself (the file, the saved state,
/// saving), `failed` those of the outputs, `refused` that of the last refused command. `output` is whether
/// what is on and what is ready are in step, or `None` while no output has answered.
pub fn state(
    show: &Show,
    lines: &[String],
    failed: &[String],
    output: Option<(bool, bool)>,
    refused: Option<&str>,
    (saved, locked, search): (bool, bool, &str),
    (displays, outputs, routes): (&[Monitor], Vec<Value>, &[Output]),
) -> String {
    let items: Vec<Value> = (show.service().items.iter())
        .map(|i| item_of(show, i))
        .collect();
    let service = show.service();
    // The songs are every song by title; `found` is what the search finds, in its order (SNG-04).
    let songs: Vec<Value> = show.search("").into_iter().map(listed).collect();
    let found: Vec<Value> = show
        .search(search)
        .into_iter()
        .map(|s| json!(s.id))
        .collect();
    // Before the first live command only the look that Go would bring has screens, each empty, and a leading one.
    let ahead = show.ahead().ok();
    let screens: Value = if show.screens().next().is_none() {
        ahead
            .iter()
            .flat_map(Air::screens)
            .map(|name| (name.to_string(), Value::Null))
            .collect::<serde_json::Map<_, _>>()
    } else {
        show.screens()
            .map(|name| (name.to_string(), json!(show.scene(name).ok())))
            .collect()
    }
    .into();
    let leading = show
        .leading()
        .or_else(|| ahead.as_ref().and_then(Air::leading));
    // Screens are asked again each time, so their line goes by itself when they can be drawn.
    let mut messages: Vec<String> = Vec::new();
    let place = show.place();
    // LIV-09: an edit took the slide that is on away. After a start the screens are black, so nothing is on.
    let kept = !show.live().after_start() && !show.live().cleared();
    let gone = (place.as_ref().is_some_and(|p| p.gone) && kept)
        .then(|| show.live_item())
        .flatten()
        .map(|item| {
            format!(
                "The slide that is on is not in “{}” any more: the screens keep it until the next one.",
                show.title(item)
            )
        });
    let live = place.map(place_of);
    let off_list = show.off_list().map(|i| item_of(show, i));
    let service_place = off_list
        .as_ref()
        .and_then(|_| show.service_place())
        .map(place_of);
    // Before the first live command the screens are those Go would bring.
    let covered = if show.screens().next().is_none() {
        ahead.as_ref().map(Air::covered).unwrap_or_default()
    } else {
        show.air().covered()
    };
    let screen_errors = show.screens().filter_map(|name| show.scene(name).err());
    for line in lines
        .iter()
        .cloned()
        .chain(screen_errors.map(|e| e.to_string()))
        .chain(failed.iter().cloned())
        .chain(gone)
        .chain(refused.map(str::to_string))
    {
        if !messages.contains(&line) {
            messages.push(line);
        }
    }
    let messages: Vec<Value> = messages
        .into_iter()
        .map(|text| json!({"text": text}))
        .collect();
    json!({
        "v": VERSION, "type": "state",
        "look": show.look(),
        "looks": show.looks().map(|l| json!({"id": l.id, "name": l.name})).collect::<Vec<_>>(),
        "service": {"id": service.id, "name": service.name, "look": service.look, "items": items},
        "songs": songs,
        "found": found,
        "search": search,
        "layouts": show.layouts().collect::<Vec<_>>(),
        "saved": saved,
        "locked": locked,
        "live": live,
        "words": show.words().map(|(label, text)| json!({"label": label, "text": text})),
        "black": show.live().after_start(),
        "black_on": show.live().black(),
        "covered": covered,
        "cleared": show.live().cleared(),
        "restore": show.can_restore(),
        "changed": show.changed(),
        "off_list": off_list,
        "service_place": service_place,
        "next": show.next().ok(),
        "why": show.next().err().map(|e| e.to_string()),
        "screens": screens,
        "leading": leading,
        "screen_names": show.screen_names(),
        "output": output.map(|(on, ready)| json!({"on": on, "ready": ready})),
        "messages": messages,
        "displays": displays,
        "outputs": outputs,
        "routes": routes,
    })
    .to_string()
}

pub fn error(message: &str) -> String {
    json!({"v": VERSION, "type": "error", "message": message}).to_string()
}

/// A song as a list of songs says it.
fn listed(song: &Song) -> Value {
    json!({"id": song.id, "title": song.title, "key": song.key})
}

/// The songs `text` finds, at most 50 from place `from`, and how many there are (SVC-02).
pub fn songs_found(show: &Show, text: &str, from: usize) -> String {
    let found = show.search(text);
    let total = found.len();
    let songs: Vec<Value> = found.into_iter().skip(from).take(50).map(listed).collect();
    json!({"v": VERSION, "type": "songs_found", "text": text, "from": from, "total": total,
           "songs": songs})
    .to_string()
}

/// The song for its editor (SNG-05).
pub fn song(song: &Song) -> String {
    json!({"v": VERSION, "type": "song", "song": song.typed()}).to_string()
}

/// The slides of a song being typed, without chord marks, and why it cannot be saved (SNG-05); its parts and what is
/// wrong with its title (SNG-15), its arrangements (SNG-03) and its languages (SNG-02).
pub fn broken(
    song: &Song,
    wrong: &[(String, CoreError)],
    known: &Known,
    parts: Vec<Vec<Part>>,
    refused: Option<String>,
    there: Option<&str>,
) -> String {
    let slides: Vec<Value> = parts
        .iter()
        .flatten()
        .map(|p| {
            let translations: serde_json::Map<String, Value> = p
                .translations
                .iter()
                .map(|(language, text)| (language.clone(), json!(without_chords(text))))
                .collect();
            let mut slide = json!({"label": p.label, "text": without_chords(&p.text)});
            if let (Some(slide), false) = (slide.as_object_mut(), translations.is_empty()) {
                slide.insert("translations".into(), translations.into());
            }
            slide
        })
        .collect();
    let order: Vec<_> = song.parts.iter().map(|part| part.label).collect();
    let mut labels = Vec::new();
    for part in &song.parts {
        if !labels.contains(&part.label) {
            labels.push(part.label);
        }
    }
    let mut notes: Vec<Value> = there
        .map(|title| json!({"text": format!("The library already has “{title}”."), "field": "title"}))
        .into_iter()
        .collect();
    notes.extend(song.arrangements.iter().flat_map(|(name, line)| {
        let found = song.check_arrangement(line).into_iter();
        found.map(move |e| json!({"text": e.to_string(), "arrangement": name}))
    }));
    notes.extend(wrong.iter().map(|(language, e)| {
        let text = match e {
            CoreError::NoPart(label) if song.parts.iter().any(|p| p.label == *label) => {
                format!("Some of {label} in {language} belongs to no {label} of this song: it is kept, and no screen shows it.")
            }
            CoreError::NoPart(label) => {
                format!("{label} in {language} has no part in this song: it is kept, and no screen shows it.")
            }
            e => e.to_string(),
        };
        json!({"text": text, "language": language})
    }));
    json!({"v": VERSION, "type": "broken", "song": song.id, "slides": slides, "refused": refused,
        "labels": labels, "order": order, "notes": notes, "headings": song.translation_text(""), "known": known})
    .to_string()
}

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Cmd {
    Go,
    Back,
    Slide {
        item: String,
        index: usize,
    },
    Part {
        part: PartLabel,
    },
    ShowSong {
        song: String,
    },
    Clear {
        layer: Option<Clear>,
    },
    Restore,
    Black {
        on: bool,
    },
    UpdateLive,
    Look {
        look: String,
    },
    Add {
        item: Item,
        after: Option<String>,
    },
    Move {
        item: String,
        after: Option<String>,
    },
    Remove {
        item: String,
    },
    Routes {
        outputs: Vec<Output>,
    },
    Layout {
        layout: Layout,
    },
    RemoveLayout {
        layout: String,
    },
    Lock {
        on: bool,
    },
    Search {
        text: String,
    },
    FindSongs {
        text: String,
        #[serde(default)]
        from: usize,
    },
    Test {
        output: String,
        on: bool,
    },
    Identify {
        display: String,
    },
    DrawLayout(Drawn),
    WatchSlides(Watch),
    DrawSlides {
        ids: Vec<String>,
    },
    OpenSong {
        song: String,
    },
    BreakSong {
        song: Typed,
    },
    Song {
        song: Typed,
    },
    Import {
        import: String,
        paths: Option<Vec<PathBuf>>,
        text: Option<String>,
    },
    ImportRow {
        import: String,
        row: usize,
    },
    ImportSave {
        import: String,
        leave: Vec<usize>,
        both: Vec<usize>,
    },
    ImportCancel {
        import: String,
    },
    Quit,
}

/// The one layer that can be cleared alone, so far (LIV-06).
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Clear {
    Slide,
}

/// The slides in sight (UI-08): of an item, or of the song being typed.
#[derive(Deserialize)]
struct Watch {
    item: Option<String>,
    song: Option<String>,
    slides: Vec<usize>,
}

/// A layout being edited and the slide to draw it with (LAY-08).
#[derive(Deserialize)]
struct Drawn {
    layout: Layout,
    slide: Option<LiveSlide>,
}

/// What an app asks for.
pub enum Asked {
    Live(Command),
    /// An edit of the service: it never changes what is on the screens.
    Edit(Command),
    /// All the routes of this computer (OUT-13): no slide and nothing live changes.
    Routes(Vec<Output>),
    /// A layout saved in the editor (LAY-08): what is on the screens changes at the next live command.
    Layout(Layout),
    RemoveLayout(String),
    /// *Lock screens* on or off (OUT-09).
    Lock(bool),
    /// What the library is searched for (SNG-04): only the list of songs in the state changes.
    Search(String),
    /// A page of the songs that match, for the field that adds to the service (SVC-02): no state changes.
    FindSongs {
        text: String,
        from: usize,
    },
    /// The test picture on or off for an output (OUT-08).
    Test {
        output: String,
        on: bool,
    },
    /// Show the number on a display (OUT-02).
    Identify(String),
    /// A layout being edited, for the output to draw (LAY-08): nothing live or saved changes.
    DrawLayout(Layout, Option<LiveSlide>),
    /// The slides an app has in sight, to hear which scenes they are (UI-08).
    WatchSlides(What, Vec<usize>),
    /// Those of them it wants drawn.
    DrawSlides(Vec<String>),
    /// A song of the library for its editor (SNG-05).
    OpenSong(String),
    /// A song being typed, to break into slides (SNG-05): nothing live or saved changes.
    BreakSong(Typed),
    /// A song saved in the editor (SNG-01): what is on waits (LIV-09).
    Song(Typed),
    /// Importing songs (SNG-10).
    Import(import::Ask),
    /// Stop the outputs and the daemon (ENG-05).
    Quit,
}

/// The JSON of a message from an app or an output, when it is JSON of our version.
pub fn checked(text: &str) -> Result<Value, String> {
    let value: Value = serde_json::from_str(text).map_err(|e| format!("That is not JSON: {e}."))?;
    match value.get("v").and_then(Value::as_u64) {
        Some(VERSION) => {}
        Some(v) => {
            return Err(format!(
                "This daemon speaks version {VERSION}; the message is version {v}."
            ))
        }
        None => return Err(format!("The message has no version: add \"v\": {VERSION}.")),
    }
    Ok(value)
}

/// A command from the app, or the words for what is wrong with the message.
pub fn command(text: &str) -> Result<Asked, String> {
    let cmd: Cmd = serde_json::from_value(checked(text)?)
        .map_err(|e| format!("That is no command of this daemon: {e}."))?;
    Ok(Asked::Live(match cmd {
        Cmd::Add { item, after } => return Ok(Asked::Edit(Command::AddItem { item, after })),
        Cmd::Move { item, after } => return Ok(Asked::Edit(Command::MoveItem { item, after })),
        Cmd::Remove { item } => return Ok(Asked::Edit(Command::RemoveItem(item))),
        Cmd::Routes { outputs } => {
            let mut names = std::collections::HashSet::new();
            let mut displays = std::collections::HashSet::new();
            for o in &outputs {
                if o.name.is_empty() {
                    return Err("An output needs a name.".into());
                }
                if !names.insert(&o.name) {
                    return Err(format!("Two outputs are called “{}”.", o.name));
                }
                if o.display.as_ref().is_some_and(|d| !displays.insert(d)) {
                    return Err("Two outputs are on one display.".into());
                }
            }
            return Ok(Asked::Routes(outputs));
        }
        Cmd::Layout { layout } => return Ok(Asked::Layout(layout)),
        Cmd::RemoveLayout { layout } => return Ok(Asked::RemoveLayout(layout)),
        Cmd::Lock { on } => return Ok(Asked::Lock(on)),
        Cmd::Search { text } => return Ok(Asked::Search(text)),
        Cmd::FindSongs { text, from } => return Ok(Asked::FindSongs { text, from }),
        Cmd::Test { output, on } => return Ok(Asked::Test { output, on }),
        Cmd::Identify { display } => return Ok(Asked::Identify(display)),
        Cmd::DrawLayout(d) => return Ok(Asked::DrawLayout(d.layout, d.slide)),
        Cmd::WatchSlides(Watch {
            item,
            song,
            mut slides,
        }) => {
            let what = match (item, song) {
                (Some(item), None) => What::Item(item),
                (None, Some(song)) => What::Song(song),
                _ => {
                    return Err(
                        "That is no command of this daemon: name an \"item\" or a \"song\".".into(),
                    )
                }
            };
            slides.truncate(200);
            return Ok(Asked::WatchSlides(what, slides));
        }
        Cmd::DrawSlides { mut ids } => {
            ids.truncate(16);
            return Ok(Asked::DrawSlides(ids));
        }
        Cmd::OpenSong { song } => return Ok(Asked::OpenSong(song)),
        Cmd::BreakSong { song } => return Ok(Asked::BreakSong(song)),
        Cmd::Song { song } => return Ok(Asked::Song(song)),
        Cmd::Import {
            import,
            paths,
            text,
        } => {
            let paths = paths.unwrap_or_default();
            return Ok(Asked::Import(import::Ask::Read {
                import,
                paths,
                text,
            }));
        }
        Cmd::ImportRow { import, row } => {
            return Ok(Asked::Import(import::Ask::Row { import, row }))
        }
        Cmd::ImportSave {
            import,
            leave,
            both,
        } => {
            return Ok(Asked::Import(import::Ask::Save {
                import,
                leave,
                both,
            }))
        }
        Cmd::ImportCancel { import } => return Ok(Asked::Import(import::Ask::Cancel { import })),
        Cmd::Go => Command::Go,
        Cmd::Back => Command::Back,
        Cmd::Slide { item, index } => Command::ToSlide { item, index },
        Cmd::Part { part } => Command::ToPart(part),
        Cmd::ShowSong { song } => Command::ShowSong(song),
        Cmd::Clear { layer: None } => Command::ClearAll,
        Cmd::Clear {
            layer: Some(Clear::Slide),
        } => Command::ClearSlide,
        Cmd::Restore => Command::Restore,
        Cmd::Black { on } => Command::Black(on),
        Cmd::UpdateLive => Command::UpdateLive,
        Cmd::Look { look } => Command::ChooseLook(look),
        Cmd::Quit => return Ok(Asked::Quit),
    }))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use cmverse_core::{Layout, Library, Service};

    fn messages(show: &Show) -> Value {
        let all = (&[] as &[Monitor], Vec::new(), &[] as &[Output]);
        let text = state(show, &[], &[], None, None, (true, false, ""), all);
        let state: Value = serde_json::from_str(&text).unwrap();
        state["messages"].clone()
    }

    /// The app cannot edit a layout yet (VSA-05), so this is not in `tests/messages.rs`.
    #[test]
    fn eng_12_a_screens_line_goes_when_the_screen_can_be_drawn_again() {
        let file: Value = serde_json::from_str(include_str!("../tests/service.json")).unwrap();
        let mut library: Library = serde_json::from_value(file["library"].clone()).unwrap();
        let service: Service = serde_json::from_value(file["service"].clone()).unwrap();
        let screens = &mut library.looks.get_mut("service").unwrap().screens;
        screens.insert("stage".into(), "notes".into());
        let notes = Layout {
            id: "notes".into(),
            ..library.layouts["full"].clone()
        };
        let mut show = Show::new(library, service).unwrap();
        let line = "The screen stage has no layout: “notes” does not exist any more.";

        show.apply(0, Command::Go).unwrap();
        assert_eq!(messages(&show), json!([{"text": line}]));
        // The layout is back, but the screen shows it from the next live command on (ENG-02).
        show.apply(1000, Command::SetLayout(notes)).unwrap();
        assert_eq!(messages(&show), json!([{"text": line}]));
        show.apply(2000, Command::Go).unwrap();
        assert_eq!(messages(&show), json!([]));
    }
    /// After a start the screens are black (ENG-08): they keep nothing, so nothing is said of it.
    #[test]
    fn liv_09_a_slide_that_is_gone_is_said_only_while_it_is_on() {
        let file: Value = serde_json::from_str(include_str!("../tests/service.json")).unwrap();
        let library: Library = serde_json::from_value(file["library"].clone()).unwrap();
        let mut service: Service = serde_json::from_value(file["service"].clone()).unwrap();
        let mut show = Show::new(library.clone(), service.clone()).unwrap();
        let last = Command::ToSlide {
            item: "welcome".into(),
            index: 1,
        };
        show.apply(0, last).unwrap();
        assert_eq!(messages(&show), json!([]));
        let welcome = service.items.iter_mut().find(|i| i.id == "welcome");
        if let Content::Slides { slides, .. } = &mut welcome.unwrap().content {
            slides.truncate(1);
        }
        let mut show = Show::restore(library, service, show.air().clone()).unwrap();
        assert_eq!(messages(&show), json!([]));
        show.keep();
        assert_eq!(messages(&show).as_array().unwrap().len(), 1);
    }
}
