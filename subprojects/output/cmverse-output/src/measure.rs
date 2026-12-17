//! The judge of a run (MED-06, ENG-03): what was shown, when, and in words for someone who is not technical.

/// One refresh, in seconds. `shown` 0 is never shown; `asked` 0 is no Go.
#[derive(Debug, Clone, Default)]
pub struct Row {
    pub ticks: u64,
    pub target: f64,
    pub start: f64,
    pub handed: f64,
    pub shown: f64,
    pub frame: Option<u64>,
    pub asked: f64,
    /// The scene that came with the slide handed over in this refresh; only in the first one.
    pub scene: Option<String>,
}

/// What each command brought (ENG-03, ENG-04): for every moment of asking the first row with a scene that was handed
/// over at or after it and before the next asking, with `asked` set to that moment; and how many brought no picture.
/// `asked` and `rows` are in time order.
pub fn answers(asked: &[f64], rows: &[Row]) -> (Vec<Row>, usize) {
    let mut found = Vec::new();
    for (i, &at) in asked.iter().enumerate() {
        let before = asked.get(i + 1).copied().unwrap_or(f64::INFINITY);
        let first = rows
            .iter()
            .find(|r| r.scene.is_some() && r.handed >= at && r.handed < before);
        found.extend(first.map(|r| Row {
            asked: at,
            ..r.clone()
        }));
    }
    let lost = asked.len() - found.len();
    (found, lost)
}

/// Milliseconds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spread {
    pub count: usize,
    pub middle: f64,
    /// Not more in 95 % of the cases.
    pub most: f64,
    pub longest: f64,
}

impl Spread {
    fn of(mut v: Vec<f64>) -> Spread {
        if v.is_empty() {
            return Spread::default();
        }
        v.sort_by(f64::total_cmp);
        let at = |p: f64| {
            v.get(((v.len() - 1) as f64 * p).round() as usize)
                .copied()
                .unwrap_or(0.0)
        };
        Spread {
            count: v.len(),
            middle: at(0.5),
            most: at(0.95),
            longest: at(1.0),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Summary {
    pub refreshes: usize,
    /// Frames that were left out, as the numbers say.
    pub missing: usize,
    /// Frames that came back after later ones.
    pub repeated: usize,
    /// Frames that stayed on for more or fewer refreshes than their rate asks.
    pub late: usize,
    pub never_shown: usize,
    /// From Go to the picture being handed over, and to it being shown.
    pub handed: Spread,
    pub shown: Spread,
    fps: Option<f64>,
    rate: f64,
}

impl Summary {
    pub fn of(rows: &[Row], fps: Option<f64>, rate: f64) -> Summary {
        // The first second is left out for frames: the window is still appearing.
        let first = rows.first().map_or(0.0, |r| r.target);
        let judged: Vec<&Row> = rows.iter().filter(|r| r.target - first >= 1.0).collect();
        let go = || rows.iter().filter(|r| r.asked > 0.0);
        let mut s = Summary {
            refreshes: judged.len(),
            never_shown: judged.iter().filter(|r| r.shown <= 0.0).count(),
            handed: Spread::of(go().map(|r| (r.handed - r.asked) * 1e3).collect()),
            shown: Spread::of(
                go().filter(|r| r.shown > 0.0)
                    .map(|r| (r.shown - r.asked) * 1e3)
                    .collect(),
            ),
            fps,
            rate,
            ..Default::default()
        };
        let Some(fps) = fps else { return s };
        // Runs of one frame, each with the refresh it began on. Every gap is rounded by itself, so a display that is
        // a little off nominal does not add up.
        let mut runs: Vec<(u64, u64)> = vec![];
        let (mut at, mut before, mut top): (u64, Option<f64>, Option<u64>) = (0, None, None);
        for (t, f) in judged
            .iter()
            .filter(|r| r.shown > 0.0)
            .filter_map(|r| Some((r.shown, r.frame?)))
        {
            at += before.map_or(0, |b| ((t - b) * rate).round().max(0.0) as u64);
            before = Some(t);
            if runs.last().is_some_and(|r| r.0 == f) {
                continue;
            }
            runs.push((f, at));
            match top {
                Some(m) if f <= m => s.repeated += 1,
                Some(m) => (s.missing, top) = (s.missing + (f - m - 1) as usize, Some(f)),
                None => top = Some(f),
            }
        }
        let (rate, fps) = ((rate.round() as u64).max(1), (fps.round() as u64).max(1));
        let (few, many) = (rate / fps, rate.div_ceil(fps));
        // The first run and the last are cut off by the measurement itself.
        for w in runs.windows(3) {
            if let [_, (_, from), (_, to)] = *w {
                let held = to - from;
                s.late += usize::from(held < few || held > many);
            }
        }
        s
    }

    /// Something was shown, nothing is missing and nothing came back.
    pub fn smooth(&self) -> bool {
        self.refreshes > self.never_shown && self.missing == 0 && self.repeated == 0
    }

    pub fn lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.refreshes <= self.never_shown {
            out.push("Nothing was shown on the display.".to_string());
        } else if self.fps.is_some() {
            out.push(match self.missing + self.repeated {
                0 => "Smooth: no picture of the video was lost.".to_string(),
                n => format!(
                    "Not smooth: {} of the video {} lost.",
                    pictures(n),
                    if n == 1 { "was" } else { "were" }
                ),
            });
        }
        if let Some(fps) = self.fps.filter(|f| f.round() > self.rate.round()) {
            out.push(format!(
                "The display runs at {} Hz and cannot show {} pictures a second.",
                self.rate,
                fps.round()
            ));
        }
        let mut say = |n: usize, what: &str| {
            if n > 0 {
                out.push(format!("{} {what}", pictures(n)));
            }
        };
        say(self.missing, "of the video left out.");
        say(
            self.repeated,
            "of the video that came back after later ones.",
        );
        say(
            self.late,
            "of the video on for too long or too short a time.",
        );
        say(self.never_shown, "made but never shown.");
        if self.handed.count > 0 {
            out.push(format!(
                "Go took {:.0} ms to reach the display, {:.0} ms or less in 95 of 100 times, {:.0} ms at most. The picture was handed over after {:.0} ms, {:.0} ms or less in 95 of 100 times.",
                self.shown.middle, self.shown.most, self.shown.longest, self.handed.middle, self.handed.most
            ));
        }
        out
    }
}

fn pictures(n: usize) -> String {
    format!("{n} {}", if n == 1 { "picture" } else { "pictures" })
}

/// What lay over the picture, as it was seen once a second.
#[derive(Debug, Default)]
pub struct Over {
    seen: std::collections::BTreeMap<String, usize>,
    pointer: usize,
}

impl Over {
    pub fn look(&mut self, above: &[String], pointer: bool) {
        for name in above {
            *self.seen.entry(name.clone()).or_default() += 1;
        }
        self.pointer += usize::from(pointer);
    }

    pub fn lines(&self) -> Vec<String> {
        let times = |n: usize| format!("{n} {} seen", if n == 1 { "time" } else { "times" });
        let mut out: Vec<String> = self
            .seen
            .iter()
            .map(|(name, &n)| format!("“{name}” lay over the picture, {}.", times(n)))
            .collect();
        if self.pointer > 0 {
            out.push(format!(
                "The pointer lay over the picture, {}.",
                times(self.pointer)
            ));
        }
        if out.is_empty() {
            out.push("Nothing lay over the picture.".to_string());
        }
        out
    }
}
