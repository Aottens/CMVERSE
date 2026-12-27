//! What the output does with the scenes it is told, as pure decisions: which picture is drawn, which one goes to each
//! output and what is said back (ENG-04, ENG-06, ENG-12, OUT-01, OUT-12). A picture `P` is whatever the caller draws.

use std::collections::{BTreeMap, HashMap};

pub use cmverse_core::Output;
use cmverse_core::{Answer, Failed, Ready, Route, Scene, Scenes};

pub enum Do<P> {
    Draw(Ready),
    /// To the output of this name: the key of the picture, and one picture per route, in route order. `None` is a route
    /// that has never had a picture: black.
    Show(String, String, Vec<Option<P>>),
}

/// The outputs there are: the routes the scenes bring, or, until one is set, one output that shows the screen it was
/// told, else the leading one, whole (OUT-01).
pub fn wanted(scenes: &Scenes, told: Option<&str>) -> Vec<Output> {
    if !scenes.outputs.is_empty() {
        return scenes.outputs.clone();
    }
    let screen = told.or(scenes.leading.as_deref()).unwrap_or_default();
    vec![Output {
        name: String::new(),
        display: None,
        width: 0,
        height: 0,
        routes: vec![Route {
            screen: screen.into(),
            part: None,
            place: None,
        }],
    }]
}

/// What one output has had.
struct Held<P> {
    /// The key last given, and the picture each route got then.
    given: Option<String>,
    pictures: Vec<Option<(String, P)>>,
    /// The keys given lately, with the screens their routes were for.
    history: Vec<(String, Vec<String>)>,
    /// The key the display last took, with the screens its routes were for.
    taken: Option<(String, Vec<String>)>,
    /// The display is not there (infinity), or it came back at this time and has not taken a picture since.
    off: Option<f64>,
}

pub struct Follow<P> {
    told: Option<String>,
    outputs: Vec<Output>,
    /// The `now` and `next` of every screen that has a route, in the order of the routes.
    routed: Vec<(String, Option<Ready>, Option<Ready>)>,
    held: HashMap<String, Held<P>>,
    pictures: HashMap<String, P>,
    /// A drawing is going on; there is only one at a time.
    drawing: bool,
    /// Ids that could not be drawn; true when it was as a `now`, which is tried no more until the next Go.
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
            outputs: vec![],
            routed: vec![],
            held: HashMap::new(),
            pictures: HashMap::new(),
            drawing: false,
            failed: HashMap::new(),
            lines: HashMap::new(),
            trouble: None,
            garbled: false,
        }
    }

    pub fn scenes(&mut self, scenes: Scenes) -> Vec<Do<P>> {
        self.garbled = false;
        let outputs = wanted(&scenes, self.told.as_deref());
        // An output on another display or of another size is made again: what the old one took says nothing of it.
        let kind = |o: &Output| (o.display.clone(), o.width, o.height);
        for o in &outputs {
            if self
                .outputs
                .iter()
                .any(|old| old.name == o.name && kind(old) != kind(o))
            {
                self.held.remove(&o.name);
            }
        }
        self.outputs = outputs;
        self.routed.clear();
        for route in self.outputs.iter().flat_map(|o| &o.routes) {
            if self.routed.iter().any(|r| r.0 == route.screen) {
                continue;
            }
            // A screen that is not named any more shows nothing: an empty scene, under an id no daemon has.
            let (now, next) = match scenes.screens.get(&route.screen) {
                Some(c) => (c.now.clone(), c.next.clone()),
                None => (
                    Some(Ready {
                        id: String::new(),
                        scene: Scene::default(),
                    }),
                    None,
                ),
            };
            self.routed.push((route.screen.clone(), now, next));
        }
        let outputs = &self.outputs;
        self.held
            .retain(|name, _| outputs.iter().any(|o| &o.name == name));
        for o in &self.outputs {
            let held = self.held.entry(o.name.clone()).or_insert_with(|| Held {
                given: None,
                pictures: vec![],
                history: vec![],
                taken: None,
                off: None,
            });
            if held.pictures.len() != o.routes.len() {
                held.given = None;
                held.pictures = o.routes.iter().map(|_| None).collect();
            }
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
                let as_now = self
                    .routed
                    .iter()
                    .any(|r| r.1.as_ref().is_some_and(|n| n.id == id));
                self.failed.insert(id.into(), as_now);
            }
        }
        self.plan()
    }

    /// The display of `output` is gone or a mirror, or is not any more; it changes only what is said (OUT-12). True when
    /// it is just back, so that its picture has to be given again.
    pub fn away(&mut self, output: &str, away: bool, at: f64) -> bool {
        let Some(held) = self.held.get_mut(output) else {
            return false;
        };
        if away {
            held.off = Some(f64::INFINITY);
        } else if held.off == Some(f64::INFINITY) {
            held.off = Some(at);
            return true;
        }
        false
    }

    /// The display of `output` took a picture at `time`; `key` is the one that came with it, when one did.
    pub fn handed(&mut self, output: &str, time: f64, key: Option<&str>) {
        if let (Some(key), Some(held)) = (key, self.held.get_mut(output)) {
            let screens = match held.history.iter().rev().find(|h| h.0 == key) {
                Some(h) => h.1.clone(),
                None => self
                    .outputs
                    .iter()
                    .filter(|o| o.name == output)
                    .flat_map(|o| o.routes.iter().map(|r| r.screen.clone()))
                    .collect(),
            };
            held.taken = Some((key.into(), screens));
            // A row of before the display was back says nothing of it.
            if held.off.is_some_and(|off| time > off) {
                held.off = None;
            }
        }
        if self.trouble.as_ref().is_some_and(|t| time > t.0) {
            self.trouble = None;
        }
    }

    /// Whether the display of `output` has taken a picture.
    pub fn took(&self, output: &str) -> bool {
        self.held
            .get(output)
            .is_some_and(|h| h.taken.is_some() && h.off.is_none())
    }

    /// The display refuses; said until it takes a picture again.
    pub fn trouble(&mut self, time: f64, line: String) {
        self.trouble = Some((time, line));
    }

    /// A message that could not be read: nothing changes but the word of it, until the next one that can.
    pub fn garbled(&mut self) {
        self.garbled = true;
    }

    /// What the displays took last, whether they are there now or not: a cable that is out changes nothing of what is
    /// kept (ENG-06, UI-11). An output that never took one says nothing of its screens here.
    pub fn kept(&self) -> BTreeMap<String, String> {
        self.on(true)
    }

    fn on(&self, kept: bool) -> BTreeMap<String, String> {
        // A screen is on with an id when every route of it, on every output, has that id in the key the output took.
        let mut ids: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut blocked: Vec<&str> = vec![];
        for o in &self.outputs {
            let held = self.held.get(&o.name).filter(|h| kept || h.off.is_none());
            match held.and_then(|h| h.taken.as_ref()) {
                None if kept => {}
                None => blocked.extend(o.routes.iter().map(|r| r.screen.as_str())),
                Some((key, screens)) => {
                    let parts = key.split(' ');
                    if parts.clone().count() == screens.len() {
                        for (screen, id) in screens.iter().zip(parts) {
                            ids.entry(screen).or_default().push(id);
                        }
                    }
                }
            }
        }
        ids.into_iter()
            .filter(|(screen, _)| !blocked.contains(screen))
            .filter_map(|(screen, ids)| {
                let id = ids.first().filter(|id| !id.is_empty())?;
                ids.iter()
                    .all(|i| i == id)
                    .then(|| (screen.into(), (*id).into()))
            })
            .collect()
    }

    pub fn answer(&self) -> Answer {
        let on = self.on(false);
        let mut ready: Vec<String> = vec![];
        for id in self
            .routed
            .iter()
            .filter_map(|r| r.2.as_ref())
            .map(|r| &r.id)
            .filter(|id| self.pictures.contains_key(*id))
        {
            if !ready.contains(id) {
                ready.push(id.clone());
            }
        }
        let mut said: Vec<String> = vec![];
        for (screen, now, next) in &self.routed {
            for r in [now, next].into_iter().flatten() {
                for line in self.lines.get(&r.id).into_iter().flatten() {
                    let line = format!("Screen {screen}: {line}");
                    if !said.contains(&line) {
                        said.push(line);
                    }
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
        Answer {
            on,
            ready,
            failed,
            ..Answer::default()
        }
    }

    /// What is to be done now: to every output whose routes are all settled its picture, and one drawing when nobody is
    /// drawing.
    fn plan(&mut self) -> Vec<Do<P>> {
        let mut todo = vec![];
        for o in &self.outputs {
            let Some(held) = self.held.get_mut(&o.name) else {
                continue;
            };
            // Per route: the picture it shows, or what it keeps; a route that is not settled holds the output back.
            let mut chosen: Vec<Option<(String, P)>> = vec![];
            for (i, route) in o.routes.iter().enumerate() {
                let kept = held.pictures.get(i).cloned().flatten();
                let now = self
                    .routed
                    .iter()
                    .find(|r| r.0 == route.screen)
                    .and_then(|r| r.1.as_ref());
                chosen.push(match now {
                    None => kept,
                    Some(r) => match self.pictures.get(&r.id) {
                        Some(p) => Some((r.id.clone(), p.clone())),
                        None if self.failed.get(&r.id) == Some(&true) => kept,
                        None => break,
                    },
                });
            }
            if chosen.len() != o.routes.len() || chosen.iter().all(Option::is_none) {
                continue;
            }
            let ids: Vec<&str> = chosen
                .iter()
                .map(|c| c.as_ref().map_or("", |c| c.0.as_str()))
                .collect();
            let key = ids.join(" ");
            let screens: Vec<String> = o.routes.iter().map(|r| r.screen.clone()).collect();
            // The very picture the display took, for screens of other names now.
            if let Some(t) = held.taken.as_mut().filter(|t| t.0 == key) {
                t.1 = screens.clone();
            }
            if held.given.as_ref() != Some(&key) {
                let pictures = chosen.iter().map(|c| c.as_ref().map(|c| c.1.clone()));
                todo.push(Do::Show(o.name.clone(), key.clone(), pictures.collect()));
                held.given = Some(key.clone());
                held.pictures = chosen;
                held.history.push((key, screens));
                let over = held.history.len().saturating_sub(16);
                held.history.drain(..over);
            }
        }
        let nows = || self.routed.iter().filter_map(|r| r.1.as_ref());
        let nexts = || self.routed.iter().filter_map(|r| r.2.as_ref());
        let wanted: Vec<&String> = nows().chain(nexts()).map(|r| &r.id).collect();
        let held: Vec<&String> = self
            .held
            .values()
            .flat_map(|h| h.pictures.iter().flatten().map(|p| &p.0))
            .collect();
        self.pictures
            .retain(|id, _| wanted.contains(&id) || held.contains(&id));
        self.lines.retain(|id, _| wanted.contains(&id));
        self.failed.retain(|id, _| wanted.contains(&id));
        if !self.drawing {
            let new = |r: &&Ready| !self.pictures.contains_key(&r.id);
            let now = nows()
                .filter(new)
                .find(|r| self.failed.get(&r.id) != Some(&true));
            let next = nexts()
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
