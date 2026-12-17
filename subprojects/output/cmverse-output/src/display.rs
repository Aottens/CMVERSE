//! What the program knows of the displays, without needing one (OUT-02, OUT-03).

use std::fmt;
use std::str::FromStr;

use cmverse_core::{Layer, Scene, TextBox, TextStyle};

use crate::gpu::Area;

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

fn mirror_line(name: &str, other: &str) -> String {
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

/// The picture a display shows for the operator to find out which is which.
pub fn number_scene(n: usize, d: &Display) -> Scene {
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
