//! The pictures of slides that are not on (UI-08, SNG-05, LAY-10): what each app has in sight and waits for, and what
//! all of them together have the output draw.

use cmverse_core::{Part, Ready, Show, Song};
use serde_json::{json, Value};

use crate::output;
use crate::state::VERSION;

/// Whose slides an app has in sight.
pub enum What {
    Item(String),
    /// The song this app last sent with `break_song`.
    Song(String),
}

/// A slide as it was last told: its index, its text and its scene.
type Slide = (usize, String, Option<Ready>);

#[derive(Default)]
pub struct Watched {
    watching: Option<(What, Vec<usize>)>,
    /// The song last sent with `break_song`, with its broken parts.
    typed: Option<(Song, Vec<Vec<Part>>)>,
    told: Vec<Slide>,
    /// The ids asked with `draw_slides` that have not come, in their order.
    waiting: Vec<String>,
}

fn id(slide: &Slide) -> Option<&str> {
    slide.2.as_ref().map(|r| r.id.as_str())
}

impl Watched {
    /// `watch_slides`: in place of what was watched before, and always answered.
    pub fn watch(&mut self, show: &Show, what: &What, slides: &[usize]) -> String {
        let what = match what {
            What::Item(item) => What::Item(item.clone()),
            What::Song(song) => What::Song(song.clone()),
        };
        self.told = self.slides(show, &what, slides);
        let answer = self.message(&what);
        self.watching = (!slides.is_empty()).then(|| (what, slides.to_vec()));
        answer
    }

    pub fn typed(&mut self, song: Song, parts: Vec<Vec<Part>>) {
        self.typed = Some((song, parts));
    }

    /// The new `slide_ids` when what is watched is not what was told last.
    pub fn say(&mut self, show: &Show) -> Option<String> {
        let (what, asked) = self.watching.take()?;
        let now = self.slides(show, &what, &asked);
        let same = now.len() == self.told.len()
            && (now.iter().zip(&self.told)).all(|(a, b)| (a.0, &a.1, id(a)) == (b.0, &b.1, id(b)));
        let message = (!same).then(|| {
            self.told = now;
            self.message(&what)
        });
        self.watching = Some((what, asked));
        message
    }

    /// `draw_slides`: in place of what was asked before and has not come.
    pub fn want(&mut self, ids: &[String]) {
        let mut waiting: Vec<String> = Vec::new();
        for wanted in ids {
            if !waiting.contains(wanted) && self.told.iter().any(|s| id(s) == Some(wanted)) {
                waiting.push(wanted.clone());
            }
        }
        self.waiting = waiting;
    }

    /// Whether this picture was waited for; it is not any more.
    pub fn drawn(&mut self, id: &str) -> bool {
        let before = self.waiting.len();
        self.waiting.retain(|w| w != id);
        self.waiting.len() != before
    }

    fn slides(&self, show: &Show, what: &What, asked: &[usize]) -> Vec<Slide> {
        let shown = match (what, &self.typed) {
            (What::Item(item), _) => show.item_scenes(item, asked),
            (What::Song(id), Some((song, parts))) if song.id == *id => {
                show.typed_scenes(song, parts, asked)
            }
            (What::Song(_), _) => Vec::new(),
        };
        shown
            .into_iter()
            .map(|s| (s.index, s.text, s.scene.map(output::picture)))
            .collect()
    }

    /// The `slide_ids` of what was told; what waits and is not in it is not wanted any more.
    fn message(&mut self, what: &What) -> String {
        let told = &self.told;
        self.waiting
            .retain(|w| told.iter().any(|s| id(s) == Some(w)));
        let (item, song) = match what {
            What::Item(item) => (Some(item), None),
            What::Song(song) => (None, Some(song)),
        };
        let slides: Vec<Value> = told
            .iter()
            .map(|s| json!({"index": s.0, "text": s.1, "id": id(s)}))
            .collect();
        json!({"v": VERSION, "type": "slide_ids", "item": item, "song": song, "slides": slides})
            .to_string()
    }
}

/// The ids all apps wait for, each once, and the `draw_slides` that has the output draw them.
pub fn asked<'a>(apps: impl Iterator<Item = &'a Watched>) -> (Vec<String>, String) {
    let mut ids: Vec<String> = Vec::new();
    let mut slides: Vec<&Ready> = Vec::new();
    for app in apps {
        for wanted in &app.waiting {
            let scene = app
                .told
                .iter()
                .find_map(|s| s.2.as_ref().filter(|r| r.id == *wanted));
            if let (false, Some(scene)) = (ids.contains(wanted), scene) {
                ids.push(wanted.clone());
                slides.push(scene);
            }
        }
    }
    let message = json!({"v": VERSION, "type": "draw_slides", "slides": slides}).to_string();
    (ids, message)
}
