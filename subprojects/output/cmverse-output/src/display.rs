//! What the program knows of the displays, without needing one (OUT-02, OUT-03).

use std::fmt;
use std::str::FromStr;

use std::collections::{HashMap, HashSet};

use cmverse_core::{Layer, Monitor, Scene, TextBox, TextStyle};

use crate::gpu::Area;
use crate::system::Cover;

/// What a display is: its maker, its model and its number, plus what the system calls it on this cable.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identity {
    pub vendor: u32,
    pub model: u32,
    pub serial: u32,
    pub system: String,
}

impl fmt::Display for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04x}-{:04x}-{:08x}-{}",
            self.vendor, self.model, self.serial, self.system
        )
    }
}

impl FromStr for Identity {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let bad = || format!("“{s}” is not the identity of a display.");
        let mut parts = s.splitn(4, '-');
        let mut hex = || {
            let part = parts.next().ok_or_else(bad)?;
            u32::from_str_radix(part, 16).map_err(|_| bad())
        };
        let (vendor, model, serial) = (hex()?, hex()?, hex()?);
        let system = parts.next().filter(|s| !s.is_empty()).ok_or_else(bad)?;
        Ok(Identity {
            vendor,
            model,
            serial,
            system: system.into(),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Display {
    pub id: Identity,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub rate: f64,
    pub main: bool,
    /// The name of the display whose picture this one shows as well.
    pub mirrors: Option<String>,
    /// What the system calls it for the Mac half; meaningless elsewhere.
    pub handle: u32,
}

impl Display {
    /// The system does not say yet how large it is or how fast: it can do so for a moment while the displays change.
    pub fn unread(&self) -> bool {
        self.width == 0 || self.height == 0 || self.rate <= 0.0
    }
}

/// What the main thread saw of the displays, for the threads that cannot ask the system: every display, and for each
/// window (by its id) the identity of the display it is on now, and the name of that display while it is gone.
#[derive(Default)]
pub struct Seen {
    pub displays: Vec<Display>,
    pub gone: HashMap<u64, String>,
    pub on: HashMap<u64, String>,
}

/// What the answer tells of the displays (OUT-02), in the system's order.
pub fn monitors(displays: &[Display]) -> Vec<Monitor> {
    displays
        .iter()
        .map(|d| Monitor {
            display: d.id.to_string(),
            name: d.name.clone(),
            width: d.width,
            height: d.height,
            rate: d.rate,
            main: d.main,
            mirrors: d.mirrors.clone(),
        })
        .collect()
}

/// For every saved identity the display it is now, if it can be told. A display is used once.
pub fn known_again(saved: &[Identity], displays: &[Display]) -> Vec<Option<usize>> {
    let mut found = vec![None; saved.len()];
    let mut used = vec![false; displays.len()];
    // The same display in every way; then, of what is left over, the same kind (another cable), but only when one of
    // each is left: two of a kind are not told apart by a guess.
    for exact in [true, false] {
        let kind = |a: &Identity, b: &Identity| {
            (a.vendor, a.model, a.serial) == (b.vendor, b.model, b.serial)
        };
        let same = |a: &Identity, b: &Identity| if exact { a == b } else { kind(a, b) };
        let left_saved: Vec<usize> = (0..saved.len())
            .filter(|&i| found.get(i) == Some(&None))
            .collect();
        for &i in &left_saved {
            let Some(s) = saved.get(i) else { continue };
            let mut free = displays
                .iter()
                .enumerate()
                .filter(|(d, x)| used.get(*d) == Some(&false) && same(&x.id, s));
            let rivals = left_saved
                .iter()
                .filter(|&&j| saved.get(j).is_some_and(|o| same(o, s)))
                .count();
            let (first, second) = (free.next(), free.next());
            if let (Some((d, _)), None) = (first, second) {
                if exact || rivals == 1 {
                    if let (Some(f), Some(u)) = (found.get_mut(i), used.get_mut(d)) {
                        (*f, *u) = (Some(d), true);
                    }
                }
            }
        }
    }
    found
}

/// Where a window is, by identity; what that display is called is in `Places::seen`.
#[derive(Debug, Clone, PartialEq)]
pub struct Spot {
    /// The display it is on now, or was on while that is gone.
    pub on: Identity,
    /// What its output asks for; without an output, the display it was opened on.
    home: Identity,
    /// It is the window of an output, not of *Identify* or one the stage opened itself.
    output: bool,
    /// Another output's window was in front of it when it closed, or came on its display since.
    under: bool,
    /// A display stood on `home` beside its own, so that one is another: the window never goes there by itself.
    twin: bool,
}

/// The display of `now` that the window at `spot` is on; a mirror is no place for an output.
pub fn at(spot: &Spot, now: &[Display]) -> Option<usize> {
    now.iter()
        .position(|d| d.id == spot.on && d.mirrors.is_none())
}

pub fn mirror_line(name: &str, other: &str) -> String {
    format!("“{name}” shows the same picture as “{other}”. Switch mirroring off in the display settings of this computer, so that each shows its own.")
}

/// The display that gets the output: the one asked for by number (as in `lines`) or identity, or else the only one that
/// is neither the operator's nor a mirror. Never a guess.
pub fn choose(displays: &[Display], wanted: Option<&str>) -> Result<usize, String> {
    let at = match wanted {
        Some(w) => match (w.parse::<usize>(), w.parse::<Identity>()) {
            (Ok(n), _) => n.checked_sub(1).filter(|&i| i < displays.len()),
            (_, Ok(id)) => known_again(&[id], displays).first().copied().flatten(),
            _ => None,
        }
        .ok_or_else(|| {
            format!("There is no display “{w}”. Use a number from the list, or an identity.")
        })?,
        None => {
            let free: Vec<usize> = (0..displays.len())
                .filter(|&i| {
                    displays
                        .get(i)
                        .is_some_and(|d| !d.main && d.mirrors.is_none())
                })
                .collect();
            match free[..] {
                [one] => one,
                [] => {
                    return Err(match displays.iter().find_map(|d| d.mirrors.as_ref().map(|m| (&d.name, m))) {
                        Some((name, other)) => mirror_line(name, other),
                        None => "CMVERSE needs a second display for the output, and this computer has only one.".into(),
                    })
                }
                _ => return Err("There is more than one display to choose from. Say which one to use: its number or its identity.".into()),
            }
        }
    };
    match displays
        .get(at)
        .and_then(|d| Some((&d.name, d.mirrors.as_ref()?)))
    {
        Some((name, other)) => Err(mirror_line(name, other)),
        None => Ok(at),
    }
}

/// One line per display, and one for each mirror, in words for the operator.
pub fn lines(displays: &[Display]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, d) in displays.iter().enumerate() {
        out.push(format!(
            "{}  {}  {} × {}  {} Hz  {}",
            i + 1,
            d.name,
            d.width,
            d.height,
            d.rate,
            d.id
        ));
        if let Some(other) = &d.mirrors {
            out.push(mirror_line(&d.name, other));
        }
    }
    out
}

/// Whether each display has its own space, in words; `None` is a setting that could not be read, not one that is off.
pub fn own_space_line(own: Option<bool>) -> String {
    let word = match own {
        Some(true) => "on",
        Some(false) => "off",
        None => "could not be read",
    };
    format!("Each display has its own space: {word}")
}

/// The picture a display shows for the operator to find out which is which.
pub fn number_scene(n: usize, d: &Monitor) -> Scene {
    let area = |y: f32, h: f32| TextBox {
        x: 0.0,
        y,
        w: 1920.0,
        h,
        text: String::new(),
        opacity: 1.0,
        radius: 0.0,
        style: Default::default(),
        fill: None,
        same_size_as: vec![],
        second: None,
        mark: None,
        chords: None,
    };
    let style = TextStyle {
        size: 640.0,
        ..Default::default()
    };
    let number = TextBox {
        text: n.to_string(),
        style,
        ..area(0.0, 800.0)
    };
    let style = TextStyle {
        size: 64.0,
        ..Default::default()
    };
    let info = TextBox {
        text: format!("{}\n{} × {}  {} Hz", d.name, d.width, d.height, d.rate),
        style,
        ..area(800.0, 280.0)
    };
    let background = TextBox {
        fill: Some([16, 16, 20, 255]),
        ..area(0.0, 1080.0)
    };
    Scene {
        slide: Some(Layer {
            width: 1920.0,
            height: 1080.0,
            safe: 0.0,
            view: None,
            boxes: vec![background, number, info],
        }),
    }
}

/// Where the pointer goes when it is on an output: 2 units inside the nearest other display, or nowhere when it is
/// not on an output or there is no other.
pub fn pointer_home(at: (f64, f64), outputs: &[Area], others: &[Area]) -> Option<(f64, f64)> {
    if !outputs.iter().any(|a| a.holds(at)) {
        return None;
    }
    // max before min: a display narrower than 4 units must not panic.
    let nearest = |a: &Area| {
        let (x, y, w, h) = (
            f64::from(a.x),
            f64::from(a.y),
            f64::from(a.w),
            f64::from(a.h),
        );
        (
            at.0.max(x + 2.0).min(x + w - 2.0),
            at.1.max(y + 2.0).min(y + h - 2.0),
        )
    };
    let far = |p: &(f64, f64)| (p.0 - at.0).powi(2) + (p.1 - at.1).powi(2);
    others
        .iter()
        .map(nearest)
        .min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// What an output wants of the displays: its own `display` (an identity), else, for the default output only, the
/// `choice` of `--display` (none: `choose` finds one), or the trial window on the main display.
#[derive(Debug, Clone, Default)]
pub struct Wanted {
    pub name: String,
    pub display: Option<String>,
    pub choice: Option<String>,
    pub trial: bool,
}

/// What displays of one kind have in common; only what the system calls them tells them apart.
fn kind(i: &Identity) -> (u32, u32, u32) {
    (i.vendor, i.model, i.serial)
}

/// What the stage remembers between two looks at the displays.
#[derive(Debug, Default)]
pub struct Places {
    /// One entry per display seen since the program started: its identity now, or last, and its name.
    pub seen: Vec<(Identity, String)>,
    /// The displays the outputs ask for, there or not.
    asked: Vec<Identity>,
    /// Where the window of an output was when it was closed last, by the display it asks for, which no other output
    /// does: an edit closes a window and opens another in its place (FIX-91). It stays until that output has a window
    /// again or nobody asks for that display, as a window cannot always be made at the first try.
    left: HashMap<Identity, Spot>,
    /// The displays of `seen` that are gone and have no window: the next of their kind takes such an entry over.
    loose: Vec<Identity>,
    /// What the system calls the displays that stood there once and were none of the others: no window goes to one by
    /// its kind, whatever happens to the others (OUT-04).
    stood: HashSet<Identity>,
}

impl Places {
    pub fn new(displays: &[Display]) -> Places {
        Places {
            seen: displays
                .iter()
                .map(|d| (d.id.clone(), d.name.clone()))
                .collect(),
            ..Places::default()
        }
    }

    pub fn asked(&mut self, displays: Vec<Identity>) {
        // A removed output leaves nothing behind.
        self.left.retain(|id, _| displays.contains(id));
        self.asked = displays;
    }

    /// The name of the display of `spot`.
    pub fn name(&self, spot: &Spot) -> String {
        let entry = self.seen.iter().find(|s| s.0 == spot.on);
        entry.map(|s| s.1.clone()).unwrap_or_default()
    }

    fn has(&self, id: &Identity) -> bool {
        self.seen.iter().any(|s| s.0 == *id)
    }

    /// An entry for `d`, if it has none: the one of a loose display of its kind, else a new one.
    fn add(&mut self, d: &Display) {
        if self.has(&d.id) {
            return;
        }
        let loose = self.loose.iter().position(|i| kind(i) == kind(&d.id));
        let old = loose.map(|at| self.loose.remove(at));
        self.stood.retain(|id| Some(id) != old.as_ref());
        match self.seen.iter_mut().find(|s| Some(&s.0) == old.as_ref()) {
            Some(entry) => entry.0 = d.id.clone(),
            None => self.seen.push((d.id.clone(), d.name.clone())),
        }
    }

    /// Every look at the displays, before anything else uses them. `windows` are the open ones, the last in front,
    /// without those of *Identify*. True when one of them is on another display than before, and has to be shown there.
    #[must_use]
    pub fn look<'a>(
        &mut self,
        now: &mut [Display],
        windows: impl Iterator<Item = &'a mut Spot>,
    ) -> bool {
        let mut left = std::mem::take(&mut self.left);
        let mut spots: Vec<&mut Spot> = windows.collect();
        let before: Vec<Identity> = spots.iter().map(|s| s.on.clone()).collect();
        // An output that has a window again needs nothing kept.
        left.retain(|home, _| !spots.iter().any(|s| s.output && s.home == *home));
        spots.extend(left.values_mut());
        let there = |id: &Identity| now.iter().any(|d| d.id == *id);

        // A window goes to its own display when that comes (FIX-94), but never away from one that is still there: only
        // behind another output, where it shows nothing (FIX-97).
        for i in 0..spots.len() {
            let Some(spot) = spots.get(i) else { continue };
            let (home, was) = (spot.home.clone(), spot.on.clone());
            let Some(d) = now.iter().find(|d| d.id == home && d.mirrors.is_none()) else {
                continue;
            };
            if was == home {
                continue;
            }
            // Taken by another window, it was there all the same.
            if spot.twin || spots.iter().any(|s| s.on == home) {
                if let Some(s) = spots.get_mut(i) {
                    s.twin = true;
                }
                continue;
            }
            // One that is closed for an edit was behind another, or not; the open ones are in their order.
            let above = if i < before.len() { i + 1 } else { 0 };
            let mut above = spots.iter().take(before.len()).skip(above);
            let covered =
                (i < before.len() || spot.under) && above.any(|o| o.output && o.on == was);
            if there(&was) {
                if !covered {
                    if let Some(s) = spots.get_mut(i) {
                        s.twin = true;
                    }
                    continue;
                }
                if !self.has(&home) {
                    self.seen.push((home.clone(), d.name.clone()));
                }
            } else if !self.has(&home) {
                // The same display on another cable: one entry, and every window on it goes along.
                if let Some(entry) = self.seen.iter_mut().find(|s| s.0 == was) {
                    entry.0 = home.clone();
                }
                self.stood.remove(&was);
                for s in spots.iter_mut() {
                    // Its old cable is free, as below.
                    s.twin &= s.home != was;
                    if s.on == was {
                        s.on = home.clone();
                    }
                }
                continue;
            }
            if let Some(s) = spots.get_mut(i) {
                s.on = home;
            }
        }

        // A display that an output waits for gets its entry before another is looked for by its kind (FIX-90).
        let loose = |seen: &[(Identity, String)], spots: &[&mut Spot]| -> Vec<Identity> {
            seen.iter()
                .map(|s| &s.0)
                .filter(|id| !there(id) && !spots.iter().any(|s| s.on == **id))
                .cloned()
                .collect()
        };
        self.loose = loose(&self.seen, &spots);
        for d in now.iter() {
            if self.asked.contains(&d.id) && !spots.iter().any(|s| s.home == d.id) {
                self.add(d);
            }
        }

        // What is left is looked for by its kind: another cable.
        let ids: Vec<Identity> = self.seen.iter().map(|s| s.0.clone()).collect();
        let free: Vec<Display> = now
            .iter()
            .filter(|d| !self.stood.contains(&d.id) || ids.contains(&d.id))
            .cloned()
            .collect();
        let mut moves = Vec::new();
        for (entry, at) in self.seen.iter_mut().zip(known_again(&ids, &free)) {
            if let Some(d) = at.and_then(|at| free.get(at)).filter(|d| d.id != entry.0) {
                let old = std::mem::replace(&mut entry.0, d.id.clone());
                moves.push((old, d.id.clone()));
            }
        }
        for (old, _) in &moves {
            // What that cable is called is no longer a display of its own.
            self.stood.remove(old);
        }
        for spot in spots.iter_mut() {
            // The twin went to another cable: what comes on `home` now may be its own.
            spot.twin &= !moves.iter().any(|m| m.0 == spot.home);
            if let Some((_, new)) = moves.iter().find(|m| m.0 == spot.on) {
                spot.on = new.clone();
            }
        }

        self.loose = loose(&self.seen, &spots);
        // macOS lists no screen, so no name, for a display that mirrors another: it keeps the one it had (FIX-16).
        for d in now.iter_mut() {
            if let Some(entry) = self.seen.iter_mut().find(|s| s.0 == d.id) {
                if d.mirrors.is_some() {
                    d.name.clone_from(&entry.1);
                } else {
                    entry.1.clone_from(&d.name);
                }
            }
        }
        // One without an entry may be any of its kind that is gone.
        let gone: Vec<_> = self
            .seen
            .iter()
            .filter(|s| !now.iter().any(|d| d.id == s.0))
            .map(|s| kind(&s.0))
            .collect();
        for d in now.iter() {
            if self.has(&d.id) || !gone.contains(&kind(&d.id)) {
                self.stood.insert(d.id.clone());
            }
        }
        let moved = spots.iter().zip(&before).any(|(s, was)| s.on != *was);
        self.left = left;
        moved
    }

    /// The spot for a window on `d`; `asks` is what its output asks for, none without an output.
    pub fn spot(&mut self, d: &Display, asks: Option<Identity>) -> Spot {
        // Showing a number, or the stage's own window, decides nothing about which display is which (FIX-98).
        if asks.is_some() {
            self.add(d);
        }
        Spot {
            on: d.id.clone(),
            output: asks.is_some(),
            home: asks.unwrap_or_else(|| d.id.clone()),
            under: false,
            twin: false,
        }
    }

    /// The display a window for `wanted` goes on, of `now`, how it covers it, and its spot. Called right after `look`;
    /// `others` are the open windows.
    pub fn open<'a>(
        &mut self,
        now: &[Display],
        wanted: &Wanted,
        others: impl Iterator<Item = &'a Spot>,
    ) -> Result<(usize, Cover, Spot), String> {
        let id: Option<Identity> = wanted.display.as_ref().and_then(|d| d.parse().ok());
        let others: Vec<&Spot> = others.collect();
        if let Some(spot) = id.as_ref().and_then(|id| self.left.get(id)) {
            // One that was behind another output's window does not come over it (FIX-95).
            let covered = spot.under && others.iter().any(|o| o.output && o.on == spot.on);
            let found = now.iter().position(|d| d.id == spot.on);
            let at = found
                .filter(|_| !covered)
                .ok_or_else(|| waits(&wanted.name, &spot.home, &self.seen))?;
            // A mirror is refused in the words of `choose`.
            let at = choose(now, Some(&(at + 1).to_string()))?;
            let spot = Spot {
                under: false,
                ..spot.clone()
            };
            return Ok((at, Cover::All, spot));
        }
        // The other outputs count with where they are now.
        let asked: Vec<Identity> = self
            .asked
            .iter()
            .filter(|a| Some(*a) != id.as_ref())
            .map(|a| {
                let window = others.iter().copied().find(|o| o.output && o.home == *a);
                let spot = window.or_else(|| self.left.get(a));
                spot.map_or(a, |s| &s.on).clone()
            })
            .collect();
        let (at, cover) = resolve(now, wanted, &asked, &self.seen)?;
        let d = now.get(at).ok_or("There is no such display.")?;
        // Its window is followed from cable to cable, also without an output's own display.
        self.add(d);
        let spot = self.spot(d, id);
        if spot.output {
            for other in self.left.values_mut() {
                if other.home != spot.home && other.on == spot.on {
                    other.under = true;
                }
            }
        }
        Ok((at, cover, spot))
    }

    /// A window is closed; `above` are those that were in front of it.
    pub fn close<'a>(&mut self, mut spot: Spot, mut above: impl Iterator<Item = &'a Spot>) {
        if spot.output {
            spot.under = above.any(|o| o.output && o.on == spot.on);
            self.left.insert(spot.home.clone(), spot);
        }
    }
}

/// The line of an output whose display, `id`, is not there.
fn waits(output: &str, id: &Identity, seen: &[(Identity, String)]) -> String {
    let was = seen
        .iter()
        .find(|s| s.0 == *id)
        .or_else(|| seen.iter().find(|s| kind(&s.0) == kind(id)));
    let display = was.map_or_else(
        || "a display that is not connected".into(),
        |(_, name)| format!("its display “{name}”, which is not there"),
    );
    format!("The output “{output}” waits for {display}.")
}

/// The display an output goes on and how its window covers it, or the line for the operator. `asked` are the displays of
/// all outputs, its own among them or not: it never goes on another's. `seen` are the displays seen since the program
/// started, with their names.
pub fn resolve(
    displays: &[Display],
    wanted: &Wanted,
    asked: &[Identity],
    seen: &[(Identity, String)],
) -> Result<(usize, Cover), String> {
    if let Some(id) = &wanted.display {
        let id: Identity = id.parse()?;
        // Looked for with the displays of the other outputs, so that a twin of another output's display is not taken
        // for this one (FIX-88). An equal identity is the same display, not a rival.
        let mut all = vec![id.clone()];
        for other in asked {
            if !all.contains(other) {
                all.push(other.clone());
            }
        }
        let at = known_again(&all, displays).first().copied().flatten();
        let Some(at) = at else {
            return Err(waits(&wanted.name, &id, seen));
        };
        // A mirror is refused in the words of `choose`.
        return Ok((choose(displays, Some(&(at + 1).to_string()))?, Cover::All));
    }
    if !wanted.name.is_empty() {
        return Err(format!(
            "The output “{}” has no display to be on.",
            wanted.name
        ));
    }
    if wanted.trial {
        let main = displays.iter().position(|d| d.main).unwrap_or_default();
        return Ok((main, Cover::Window));
    }
    Ok((choose(displays, wanted.choice.as_deref())?, Cover::All))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing)]

    use super::*;

    fn shown(name: &str, serial: u32, main: bool, mirrors: Option<&str>) -> Display {
        Display {
            id: Identity {
                vendor: 1,
                model: 2,
                serial,
                system: "x".into(),
            },
            name: name.into(),
            width: 1920,
            height: 1080,
            rate: 60.0,
            main,
            mirrors: mirrors.map(Into::into),
            handle: serial,
        }
    }

    #[test]
    fn out_01_an_outputs_display_is_found_missing_refused_as_a_mirror_or_chosen() {
        let all = [
            shown("Own", 1, true, None),
            shown("Room", 2, false, None),
            shown("Copy", 3, false, Some("Room")),
        ];
        let of = |display: Option<&Identity>, name: &str, choice: Option<&str>, trial| {
            let wanted = Wanted {
                name: name.into(),
                display: display.map(ToString::to_string),
                choice: choice.map(Into::into),
                trial,
            };
            resolve(&all, &wanted, &[], &[])
        };
        let id = |i: usize| all[i].id.clone();
        assert_eq!(of(Some(&id(1)), "A", None, false), Ok((1, Cover::All)));
        let gone = Identity { serial: 9, ..id(0) };
        let line = of(Some(&gone), "A", None, false).unwrap_err();
        assert!(line.contains("“A” waits for a display"), "{line}");
        let line = of(Some(&id(2)), "A", None, false).unwrap_err();
        assert!(line.contains("shows the same picture as “Room”"), "{line}");
        // The default output: `choose` finds the one display that is neither the operator's nor a mirror.
        assert_eq!(of(None, "", None, false), Ok((1, Cover::All)));
        assert_eq!(of(None, "", Some("2"), false), Ok((1, Cover::All)));
        assert_eq!(of(None, "", None, true), Ok((0, Cover::Window)));
        assert!(of(None, "A", None, false).is_err());
    }

    /// FIX-78: an identity is a code that nobody can read, so the line has the name the display had, or none.
    #[test]
    fn out_09_an_output_that_waits_names_its_display_in_words_never_by_its_code() {
        let all = [shown("Own", 1, true, None)];
        let room = shown("Room", 2, false, None).id;
        let line = |display: &Identity, seen: &[(Identity, String)]| {
            let wanted = Wanted {
                name: "A".into(),
                display: Some(display.to_string()),
                ..Wanted::default()
            };
            resolve(&all, &wanted, &[], seen).unwrap_err()
        };
        let seen = [
            (all[0].id.clone(), "Own".to_string()),
            (room.clone(), "Room".to_string()),
        ];
        let named = "The output “A” waits for its display “Room”, which is not there.";
        assert_eq!(line(&room, &seen), named);
        // Seen on another cable, where the system called it something else.
        let recabled = Identity {
            system: "y".into(),
            ..room.clone()
        };
        assert_eq!(line(&recabled, &seen), named);
        // Not seen since the program started: its identity has only numbers of its maker and model.
        let unseen = "The output “A” waits for a display that is not connected.";
        assert_eq!(line(&room, &seen[..1]), unseen);
    }

    /// FIX-88: two of a kind, each with an output. The output of the one that is out waits; it does not go on the twin.
    #[test]
    fn out_02_an_output_never_goes_on_the_display_of_another_output() {
        let own = shown("Own", 1, true, None);
        let on = |system: &str| {
            let mut twin = shown("Twin", 0, false, None);
            twin.id.system = system.into();
            twin
        };
        let of = |now: &[Display], display: &str, others: &[&str]| {
            let wanted = Wanted {
                name: "A".into(),
                display: Some(on(display).id.to_string()),
                ..Wanted::default()
            };
            let asked: Vec<Identity> = others.iter().map(|o| on(o).id).collect();
            resolve(now, &wanted, &asked, &[]).map(|(at, _)| at)
        };
        let one = [own.clone(), on("a")];
        assert_eq!(of(&one, "a", &["b"]), Ok(1));
        let line = of(&one, "b", &["a"]).unwrap_err();
        assert!(line.contains("“A” waits for"), "{line}");
        // It comes on another cable: the only one left over, so it is told apart.
        assert_eq!(of(&[own.clone(), on("a"), on("c")], "b", &["a"]), Ok(2));
        // One of them, and on another cable: it may be either, so neither output guesses.
        let moved = [own.clone(), on("c")];
        assert!(of(&moved, "a", &["b"]).is_err());
        // A single display on another cable is known again, whatever else the outputs have.
        assert_eq!(of(&moved, "a", &[]), Ok(1));
        assert_eq!(of(&moved, "a", &["a", "a"]), Ok(1), "its own, not a rival");
        let wanted = Wanted {
            name: "A".into(),
            display: Some(on("a").id.to_string()),
            ..Wanted::default()
        };
        assert_eq!(
            resolve(&moved, &wanted, std::slice::from_ref(&own.id), &[]),
            Ok((1, Cover::All))
        );
        // Two outputs on one display of a pair do not make the other one unknown.
        let pair = [own, on("b"), on("c")];
        assert_eq!(of(&pair, "a", &["b", "b"]), Ok(2));
    }

    /// The answer's `displays`: each display in the system's order, by its identity, with what the Screens page shows.
    #[test]
    fn out_02_every_display_is_told_with_its_identity_size_rate_and_mirror() {
        let all = [
            shown("Own", 1, true, None),
            shown("Copy", 3, false, Some("Own")),
        ];
        let told = monitors(&all);
        assert_eq!(
            serde_json::to_value(&told).unwrap(),
            serde_json::json!([
                {"display": "0001-0002-00000001-x", "name": "Own", "width": 1920, "height": 1080, "rate": 60.0,
                 "main": true, "mirrors": null},
                {"display": "0001-0002-00000003-x", "name": "Copy", "width": 1920, "height": 1080, "rate": 60.0,
                 "main": false, "mirrors": "Own"}])
        );
    }
}
