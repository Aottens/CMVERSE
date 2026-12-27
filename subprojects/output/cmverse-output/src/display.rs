//! What the program knows of the displays, without needing one (OUT-02, OUT-03).

use std::fmt;
use std::str::FromStr;

use std::collections::HashMap;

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

/// The identity each display of `saved` has now, place by place: on another cable the system calls it something else, and
/// it is looked up by that name. Its own when it cannot be found. All are looked for together, so that two of a kind are
/// not taken for each other.
pub fn identities_now(saved: &[Identity], now: &[Display]) -> Vec<Identity> {
    saved
        .iter()
        .zip(known_again(saved, now))
        .map(|(was, at)| at.and_then(|at| now.get(at)).map_or(was, |d| &d.id).clone())
        .collect()
}

/// Like `known_again`, but a mirror is no place for an output. The flag says the system must be asked again: some
/// display has no size or rate yet.
pub fn follow(saved: &[Identity], now: &[Display]) -> (Vec<Option<usize>>, bool) {
    let mut found = known_again(saved, now);
    for at in &mut found {
        if at
            .and_then(|i| now.get(i))
            .is_some_and(|d| d.mirrors.is_some())
        {
            *at = None;
        }
    }
    (found, now.iter().any(Display::unread))
}

/// Keeps the name of each display of `saved` in `names`, place by place, and gives it back while the display mirrors
/// another: macOS lists no screen, so no name, for a display that does.
pub fn keep_names(saved: &[Identity], names: &mut [String], now: &mut [Display]) {
    // Looked for by `known_again`: on another cable it is still the same place.
    let found = known_again(saved, now);
    for (i, d) in now.iter_mut().enumerate() {
        let at = found.iter().position(|f| *f == Some(i));
        if let Some(name) = at.and_then(|at| names.get_mut(at)) {
            if d.mirrors.is_some() {
                d.name.clone_from(name);
            } else {
                name.clone_from(&d.name);
            }
        }
    }
}

/// Where a window is: the place of its display in the list of those seen, what the system called it then, and what its
/// output asks for.
#[derive(Debug, Clone, PartialEq)]
pub struct Spot {
    pub saved: usize,
    pub opened: Identity,
    /// None for *Identify*, the default output and the windows the stage opened itself.
    pub asks: Option<Identity>,
}

/// The spot for a window on `d`, one of `now`: the place with its very identity, else the place that is known again as
/// it (another cable), else a new one. One display never gets a second place: `follow` would give it to the new one and
/// take the window of the old one away.
pub fn place(
    saved: &mut Vec<Identity>,
    names: &mut Vec<String>,
    now: &[Display],
    d: &Display,
) -> Spot {
    let exact = saved.iter().position(|i| *i == d.id);
    let known = || {
        let at = now.iter().position(|x| x.id == d.id)?;
        known_again(saved, now).iter().position(|f| *f == Some(at))
    };
    let at = exact.or_else(known).unwrap_or_else(|| {
        saved.push(d.id.clone());
        names.push(d.name.clone());
        saved.len() - 1
    });
    Spot {
        saved: at,
        opened: d.id.clone(),
        asks: None,
    }
}

/// Places again every window whose display is there under the very identity it was opened on, or else under the one its
/// output asks for. What looked like the display on another cable may turn out to be its twin once both are there: a
/// window stays on the very display it was opened on, and that display then has a place of its own.
pub fn settle<'a>(
    saved: &mut Vec<Identity>,
    names: &mut Vec<String>,
    spots: impl Iterator<Item = &'a mut Spot>,
    now: &[Display],
) {
    for spot in spots {
        let ids = [Some(&spot.opened), spot.asks.as_ref()];
        let there = |id: &Identity| now.iter().find(|d| d.id == *id);
        let found = ids.into_iter().flatten().find_map(there);
        if let Some(d) = found {
            let asks = spot.asks.take();
            *spot = Spot {
                asks,
                ..place(saved, names, now, d)
            };
        }
    }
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

/// What the stage remembers between two looks at the displays.
#[derive(Debug, Default)]
pub struct Places {
    /// Every display seen since the program started, place by place, and the name of each.
    pub saved: Vec<Identity>,
    pub names: Vec<String>,
    /// The displays the outputs ask for, there or not.
    asked: Vec<Identity>,
    /// Where the window of an output was when it was closed last, by the display it asks for (`Spot::asks`), which no
    /// other output does: an edit closes a window and opens another in its place (FIX-91). It stays until nobody asks
    /// for that display, as a window cannot always be made at the first try.
    left: HashMap<Identity, Spot>,
    /// The displays of the last look.
    there: Vec<Identity>,
}

impl Places {
    pub fn new(displays: &[Display]) -> Places {
        Places {
            saved: displays.iter().map(|d| d.id.clone()).collect(),
            names: displays.iter().map(|d| d.name.clone()).collect(),
            there: displays.iter().map(|d| d.id.clone()).collect(),
            ..Places::default()
        }
    }

    pub fn asked(&mut self, displays: Vec<Identity>) {
        // A removed output leaves nothing behind.
        self.left.retain(|id, _| displays.contains(id));
        self.asked = displays;
    }

    /// Every look at the displays, before anything else uses them.
    pub fn look(&mut self, now: &mut [Display]) {
        // A display that an output asks for gets its own place as it comes, so that no other output takes it by its kind
        // (FIX-90). One that was there already may have an output that came by another cable: that one keeps it.
        for d in now.iter() {
            let new = !self.saved.contains(&d.id) && !self.there.contains(&d.id);
            if new && self.asked.contains(&d.id) {
                self.saved.push(d.id.clone());
                self.names.push(d.name.clone());
            }
        }
        keep_names(&self.saved, &mut self.names, now);
        self.there = now.iter().map(|d| d.id.clone()).collect();
    }

    /// The display a window for `wanted` goes on, of `now`, how it covers it, and its spot.
    pub fn open(
        &mut self,
        now: &[Display],
        wanted: &Wanted,
    ) -> Result<(usize, Cover, Spot), String> {
        let id: Option<Identity> = wanted.display.as_ref().and_then(|d| d.parse().ok());
        if let Some(mut spot) = id.as_ref().and_then(|id| self.left.get(id).cloned()) {
            let one = std::iter::once(&mut spot);
            settle(&mut self.saved, &mut self.names, one, now);
            let found = known_again(&self.saved, now);
            if let Some(at) = found.get(spot.saved).copied().flatten() {
                // A mirror is refused in the words of `choose`.
                let at = choose(now, Some(&(at + 1).to_string()))?;
                return Ok((at, Cover::All, spot));
            }
        }
        let (at, cover) = resolve(now, wanted, &self.asked, &self.saved, &self.names)?;
        let d = now.get(at).ok_or("There is no such display.")?;
        let mut spot = place(&mut self.saved, &mut self.names, now, d);
        spot.asks = id;
        Ok((at, cover, spot))
    }

    /// A window is closed.
    pub fn close(&mut self, spot: Spot) {
        if let Some(asks) = spot.asks.clone() {
            self.left.insert(asks, spot);
        }
    }
}

/// The display an output goes on and how its window covers it, or the line for the operator. `asked` are the displays of
/// all outputs, its own among them or not: it never goes on another's. `seen` and `names` are the displays seen since
/// the program started, place by place.
pub fn resolve(
    displays: &[Display],
    wanted: &Wanted,
    asked: &[Identity],
    seen: &[Identity],
    names: &[String],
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
            let kind = |i: &Identity| (i.vendor, i.model, i.serial);
            let was = seen
                .iter()
                .position(|s| *s == id)
                .or_else(|| seen.iter().position(|s| kind(s) == kind(&id)))
                .and_then(|at| names.get(at));
            let display = was.map_or_else(
                || "a display that is not connected".into(),
                |name| format!("its display “{name}”, which is not there"),
            );
            return Err(format!("The output “{}” waits for {display}.", wanted.name));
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
            resolve(&all, &wanted, &[], &[], &[])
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
        let line = |display: &Identity, seen: &[Identity], names: &[String]| {
            let wanted = Wanted {
                name: "A".into(),
                display: Some(display.to_string()),
                ..Wanted::default()
            };
            resolve(&all, &wanted, &[], seen, names).unwrap_err()
        };
        let (seen, names) = (
            [all[0].id.clone(), room.clone()],
            ["Own".to_string(), "Room".to_string()],
        );
        let named = "The output “A” waits for its display “Room”, which is not there.";
        assert_eq!(line(&room, &seen, &names), named);
        // Seen on another cable, where the system called it something else.
        let recabled = Identity {
            system: "y".into(),
            ..room.clone()
        };
        assert_eq!(line(&recabled, &seen, &names), named);
        // Not seen since the program started: its identity has only numbers of its maker and model.
        let unseen = "The output “A” waits for a display that is not connected.";
        assert_eq!(line(&room, &seen[..1], &names[..1]), unseen);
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
            resolve(now, &wanted, &asked, &[], &[]).map(|(at, _)| at)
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
            resolve(&moved, &wanted, std::slice::from_ref(&own.id), &[], &[]),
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
