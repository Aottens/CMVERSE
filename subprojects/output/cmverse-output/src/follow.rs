//! What the output does with the scenes it is told, as pure decisions: which picture is drawn, which one goes to the
//! display and what is said back (ENG-04, ENG-06, ENG-12). A picture `P` is whatever the caller draws.

use std::collections::HashMap;

use cmverse_core::{Answer, Failed, Ready, Scene, Scenes};

pub enum Do<P> {
    Draw(Ready),
    Show(String, P),
}

pub struct Follow<P> {
    told: Option<String>,
    name: String,
    now: Option<Ready>,
    next: Option<Ready>,
    pictures: HashMap<String, P>,
    /// A drawing is going on; there is only one at a time.
    drawing: bool,
    /// The last picture handed to the display, and the last one the display said it had.
    given: Option<String>,
    on: Option<String>,
    /// The screen that picture was on, when it was the one that was wanted.
    on_name: String,
    /// Ids that could not be drawn; true when it was as the `now`, which is tried no more until the next Go.
    failed: HashMap<String, bool>,
    lines: HashMap<String, Vec<String>>,
    trouble: Option<(f64, String)>,
    garbled: bool,
}

impl<P: Clone> Follow<P> {
    /// `told`: the screen this output was told to show; without it, the one that leads.
    pub fn new(told: Option<String>) -> Follow<P> {
        Follow {
            told,
            name: String::new(),
            now: None,
            next: None,
            pictures: HashMap::new(),
            drawing: false,
            given: None,
            on: None,
            on_name: String::new(),
            failed: HashMap::new(),
            lines: HashMap::new(),
            trouble: None,
            garbled: false,
        }
    }

    pub fn scenes(&mut self, scenes: Scenes) -> Vec<Do<P>> {
        self.garbled = false;
        let name = self.told.clone().or(scenes.leading);
        let coming = name.as_ref().and_then(|n| scenes.screens.get(n));
        // A screen that is not named any more shows nothing: an empty scene, under an id no daemon has.
        let nothing = Ready {
            id: String::new(),
            scene: Scene::default(),
        };
        self.name = name.unwrap_or_default();
        match coming {
            Some(c) => (self.now, self.next) = (c.now.clone(), c.next.clone()),
            None => (self.now, self.next) = (Some(nothing), None),
        }
        if self.on == self.now.as_ref().map(|r| r.id.clone()) {
            self.on_name = self.name.clone();
        }
        self.plan()
    }

    /// A drawing is done: `None` when it could not be made, with the lines it said either way.
    pub fn drawn(&mut self, id: &str, picture: Option<P>, lines: Vec<String>) -> Vec<Do<P>> {
        self.drawing = false;
        self.lines.insert(id.into(), lines);
        match picture {
            Some(p) => {
                self.pictures.insert(id.into(), p);
                self.failed.remove(id);
            }
            None => {
                let as_now = self.now.as_ref().is_some_and(|r| r.id == id);
                self.failed.insert(id.into(), as_now);
            }
        }
        self.plan()
    }

    /// The display took a picture at `time`; `scene` is the one that came with it, when one did.
    pub fn handed(&mut self, time: f64, scene: Option<&str>) {
        if let Some(id) = scene {
            self.on = Some(id.into());
            self.on_name = self.name.clone();
        }
        if self.trouble.as_ref().is_some_and(|t| time > t.0) {
            self.trouble = None;
        }
    }

    /// The display refuses; said until it takes a picture again.
    pub fn trouble(&mut self, time: f64, line: String) {
        self.trouble = Some((time, line));
    }

    /// A message that could not be read: nothing changes but the word of it, until the next one that can.
    pub fn garbled(&mut self) {
        self.garbled = true;
    }

    pub fn answer(&self) -> Answer {
        let on = match &self.on {
            Some(id) if !id.is_empty() => [(self.on_name.clone(), id.clone())].into(),
            _ => Default::default(),
        };
        let ready = self
            .next
            .iter()
            .filter(|r| self.pictures.contains_key(&r.id))
            .map(|r| r.id.clone())
            .collect();
        let mut said: Vec<String> = vec![];
        for r in [&self.now, &self.next].into_iter().flatten() {
            for line in self.lines.get(&r.id).into_iter().flatten() {
                let line = format!("Screen {}: {line}", self.name);
                if !said.contains(&line) {
                    said.push(line);
                }
            }
        }
        said.extend(self.trouble.iter().map(|t| t.1.clone()));
        if self.garbled {
            said.push(
                "A message from the engine could not be read. The screens keep what they show."
                    .into(),
            );
        }
        let failed = said.into_iter().map(|text| Failed { text }).collect();
        Answer { on, ready, failed }
    }

    /// What is to be done now: the `now` to the display when it is drawn, and one drawing when nobody is drawing.
    fn plan(&mut self) -> Vec<Do<P>> {
        let wanted: Vec<String> = [&self.now, &self.next]
            .into_iter()
            .flatten()
            .map(|r| r.id.clone())
            .collect();
        let mut todo = vec![];
        if let Some(now) = &self.now {
            if self.given.as_ref() != Some(&now.id) {
                if let Some(p) = self.pictures.get(&now.id) {
                    todo.push(Do::Show(now.id.clone(), p.clone()));
                    self.given = Some(now.id.clone());
                }
            }
        }
        let keep = |id: &String| wanted.contains(id) || self.given.as_ref() == Some(id);
        self.pictures.retain(|id, _| keep(id));
        self.lines.retain(|id, _| wanted.contains(id));
        self.failed.retain(|id, _| wanted.contains(id));
        if !self.drawing {
            let new = |r: &&Ready| !self.pictures.contains_key(&r.id);
            let now = self
                .now
                .iter()
                .filter(new)
                .find(|r| self.failed.get(&r.id) != Some(&true));
            let next = self
                .next
                .iter()
                .filter(new)
                .find(|r| !self.failed.contains_key(&r.id));
            if let Some(r) = now.or(next) {
                todo.push(Do::Draw(r.clone()));
                self.drawing = true;
            }
        }
        todo
    }
}
