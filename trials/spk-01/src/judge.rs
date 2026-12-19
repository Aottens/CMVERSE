//! Judges a run from the times the displays said they showed each picture: each display's own rate, how far its
//! refreshes lie from those of the first display and how that moves, and how far apart one Go reached them.
//! `cargo test` tries it on made-up displays.

/// One refresh of one display, as the output's feed logged it; times in seconds, 0 for never.
#[derive(Debug, Clone, Default)]
pub struct Shown {
    pub display: usize,
    pub handed: f64,
    pub shown: f64,
    pub asked: f64,
    pub scene: String,
    /// Shown in a window: the compositor adds one refresh to every picture of this display.
    pub window: bool,
}

/// The time of one refresh, from the times shown: the median gap tells how many refreshes each gap is, and the whole
/// span over that count is the period. Gaps of a held picture count as several.
pub fn period(times: &[f64]) -> Option<f64> {
    let mut gaps: Vec<f64> = times.windows(2).map(|w| w[1] - w[0]).filter(|g| *g > 0.0).collect();
    gaps.sort_by(f64::total_cmp);
    let rough = *gaps.get(gaps.len() / 2)?;
    let count: f64 = times.windows(2).map(|w| ((w[1] - w[0]) / rough).round()).sum();
    (count > 0.0).then(|| (times[times.len() - 1] - times[0]) / count)
}

/// For each refresh of `a`: when, and how long after it `b` refreshes, in [0, t). Unwrapped, so a slow slip keeps
/// growing past t instead of jumping back.
pub fn offsets(a: &[f64], b: &[f64], t: f64) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    for &at in a {
        let i = b.partition_point(|&x| x < at);
        let Some(&near) = [i.checked_sub(1).and_then(|j| b.get(j)), b.get(i)]
            .into_iter()
            .flatten()
            .min_by(|x, y| (*x - at).abs().total_cmp(&(*y - at).abs()))
        else {
            continue;
        };
        // Only a refresh of b close by says anything: a gap in b would put a wrong one here.
        if (near - at).abs() > t {
            continue;
        }
        let mut off = (near - at).rem_euclid(t);
        if let Some(&(_, last)) = out.last() {
            off += ((last - off) / t).round() * t;
        }
        out.push((at, off));
    }
    out
}

/// Least squares: seconds of offset per second.
pub fn slope(points: &[(f64, f64)]) -> f64 {
    let n = points.len() as f64;
    if n < 2.0 {
        return 0.0;
    }
    let (mx, my) = (points.iter().map(|p| p.0).sum::<f64>() / n, points.iter().map(|p| p.1).sum::<f64>() / n);
    let (num, den) = points.iter().fold((0.0, 0.0), |(u, v), p| (u + (p.0 - mx) * (p.1 - my), v + (p.0 - mx).powi(2)));
    if den > 0.0 {
        num / den
    } else {
        0.0
    }
}

/// Median, 95 % and the largest, in ms.
pub fn spread(mut v: Vec<f64>) -> String {
    if v.is_empty() {
        return "none".into();
    }
    v.sort_by(f64::total_cmp);
    let at = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize] * 1e3;
    format!("{:.1} / {:.1} / {:.1} ms (median / 95 % / largest, {} times)", at(0.5), at(0.95), at(1.0), v.len())
}

/// When display `d` showed each Go: the first refresh that carried its scene.
fn goes(rows: &[Shown], d: usize) -> Vec<(String, f64, f64)> {
    let mut out: Vec<(String, f64, f64)> = Vec::new();
    for r in rows.iter().filter(|r| r.display == d && r.scene.starts_with("go") && r.shown > 0.0) {
        if !out.iter().any(|g| g.0 == r.scene) {
            out.push((r.scene.clone(), r.asked, r.shown));
        }
    }
    out
}

pub fn report(rows: &[Shown], names: &[String]) -> Vec<String> {
    let mut lines = Vec::new();
    let displays = rows.iter().map(|r| r.display).max().map_or(0, |m| m + 1);
    let shown = |d: usize| {
        // The first second is left out: the windows are still appearing.
        let first = rows.iter().find(|r| r.display == d && r.shown > 0.0).map_or(0.0, |r| r.shown);
        let mut v: Vec<f64> = rows
            .iter()
            .filter(|r| r.display == d && r.shown > 0.0 && r.shown - first >= 1.0)
            .map(|r| r.shown)
            .collect();
        v.sort_by(f64::total_cmp);
        v.dedup();
        v
    };
    let name = |d: usize| names.get(d).cloned().unwrap_or_else(|| format!("display {}", d + 1));
    let times: Vec<Vec<f64>> = (0..displays).map(shown).collect();
    let periods: Vec<Option<f64>> = times.iter().map(|t| period(t)).collect();
    for d in 0..displays {
        let never = rows.iter().filter(|r| r.display == d && r.shown <= 0.0).count();
        let p = periods[d];
        let held = p.map_or(0, |p| times[d].windows(2).filter(|w| w[1] - w[0] > 1.5 * p).count());
        lines.push(format!(
            "{}: {} refreshes shown, {never} pictures never shown, {held} times a picture stayed a refresh too long; one refresh is {}",
            name(d),
            times[d].len(),
            p.map_or("unknown".into(), |p| format!("{:.4} ms, or {:.4} Hz", p * 1e3, 1.0 / p)),
        ));
        let late: Vec<f64> = goes(rows, d).iter().map(|g| g.2 - g.1).collect();
        // A Go lands anywhere in a refresh, so its times spread over one refresh from the quickest; more than that is
        // a refresh lost. In a window the compositor adds a refresh to every Go alike.
        let quickest = late.iter().copied().fold(f64::MAX, f64::min);
        let lost = p.map_or(0, |p| late.iter().filter(|l| **l > quickest + p + 0.001).count());
        lines.push(format!("  Go until shown: {}; a refresh later than usual: {lost} times", spread(late)));
    }
    let (Some(Some(t)), Some(a)) = (periods.first(), times.first()) else {
        return lines;
    };
    // A window shows each Go one refresh later than full screen would; take it off, so only the displays are compared.
    let windowed = |d: usize| rows.iter().any(|r| r.display == d && r.window);
    let extra = |d: usize| if windowed(d) { periods[d].unwrap_or(0.0) } else { 0.0 };
    let first_goes = goes(rows, 0);
    for d in 1..displays {
        let off = offsets(a, &times[d], *t);
        if let (Some(start), Some(end)) = (off.first(), off.last()) {
            let s = slope(&off);
            let (lo, hi) = off.iter().fold((f64::MAX, f64::MIN), |(l, h), p| (l.min(p.1), h.max(p.1)));
            lines.push(format!(
                "{} refreshes {:.2} ms after {} at the start and {:.2} ms (unwrapped) after {:.1} minutes; it moved between {:.2} and {:.2} ms",
                name(d),
                start.1 * 1e3,
                name(0),
                end.1 * 1e3,
                (end.0 - start.0) / 60.0,
                lo * 1e3,
                hi * 1e3
            ));
            let cycle = if s.abs() > 1e-9 {
                format!("a whole refresh in {:.1} minutes", t / s.abs() / 60.0)
            } else {
                "never a whole refresh".into()
            };
            lines.push(format!("  It slips {:.3} ms a minute: {cycle}", s * 60e3));
            // With a new picture each refresh, both show the same one except while one has turned and the other not.
            let phase = end.1.rem_euclid(*t);
            lines.push(format!(
                "  So with a moving picture the two differ {:.0} % of the time now (at best {:.0} %, if the program chose which refresh)",
                phase / t * 100.0,
                phase.min(t - phase) / t * 100.0
            ));
        }
        let pairs: Vec<f64> =
            goes(rows, d).iter().filter_map(|g| first_goes.iter().find(|f| f.0 == g.0).map(|f| g.2 - f.2)).collect();
        let pairs: Vec<f64> = pairs.iter().map(|x| x - extra(d) + extra(0)).collect();
        for w in [0, d].into_iter().filter(|w| windowed(*w)) {
            lines.push(format!("  {} is a window: one refresh is taken off its Go times below", name(w)));
        }
        let apart = pairs.iter().filter(|x| x.abs() > t - 0.001).count();
        lines.push(format!(
            "  One Go on both: {} after {} by {}; a whole refresh or more apart: {apart} times",
            name(d),
            name(0),
            spread(pairs.iter().map(|x| x.abs()).collect()),
        ));
        let later = pairs.iter().filter(|x| **x > 0.0).count();
        lines.push(format!("  {} was the later one {later} of {} times", name(d), pairs.len()));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Refreshes of a display with this period from `start`, until 120 s.
    fn grid(start: f64, t: f64) -> Vec<f64> {
        (0..).map(|k| start + k as f64 * t).take_while(|x| *x < 120.0).collect()
    }

    /// A display that takes a Go at the first wake (8 ms before a refresh) after it was asked, `late` refreshes later.
    fn row(display: usize, grid: &[f64], asked: f64, n: usize, late: usize) -> Shown {
        let i = grid.partition_point(|x| x - 0.008 < asked) + late;
        Shown { display, handed: grid[i] - 0.007, shown: grid[i], asked, scene: format!("go{n}"), window: false }
    }

    fn rows(a: &[f64], b: &[f64], late_b: &[usize]) -> Vec<Shown> {
        let mut rows: Vec<Shown> = Vec::new();
        for (d, g) in [a, b].iter().enumerate() {
            rows.extend(g.iter().map(|&s| Shown { display: d, handed: s - 0.007, shown: s, ..Default::default() }));
        }
        for n in 0..70 {
            let asked = 2.0 + n as f64 * 1.5 + (n % 17) as f64 * 0.001;
            rows.push(row(0, a, asked, n, 0));
            rows.push(row(1, b, asked, n, usize::from(late_b.contains(&n))));
        }
        rows
    }

    #[test]
    fn spk_01_finds_the_rate_of_each_display() {
        let a = grid(0.0, 1.0 / 60.0);
        let b = grid(0.004, 1.0 / 59.95);
        assert!((period(&a).unwrap() - 1.0 / 60.0).abs() < 1e-9);
        assert!((period(&b).unwrap() - 1.0 / 59.95).abs() < 1e-9);
        // A held picture is a gap of two and still gives the same period.
        let held: Vec<f64> = a.iter().enumerate().filter(|(i, _)| i % 50 != 7).map(|(_, x)| *x).collect();
        assert!((period(&held).unwrap() - 1.0 / 60.0).abs() < 1e-9);
    }

    #[test]
    fn spk_01_follows_a_slow_slip_past_a_whole_refresh() {
        let t = 1.0 / 60.0;
        let (a, b) = (grid(0.0, t), grid(0.004, 1.0 / 59.95));
        let off = offsets(&a, &b, t);
        // 0.05 Hz apart: one whole refresh every 20 s, so 50 ms a minute, later and later.
        assert!((slope(&off) * 60e3 - 50.0).abs() < 0.5, "{}", slope(&off) * 60e3);
        assert!(off.last().unwrap().1 > 5.0 * t);
        // Equal rates: a steady offset.
        let off = offsets(&a, &grid(0.004, t), t);
        assert!(slope(&off).abs() < 1e-9 && (off[100].1 - 0.004).abs() < 1e-9);
    }

    #[test]
    fn spk_01_takes_the_refresh_of_a_window_off_one_go_on_both() {
        let t = 1.0 / 60.0;
        let (a, b) = (grid(0.0, t), grid(0.004, t));
        let names = ["Mac".to_string(), "HP".to_string()];
        // The Mac is a window: every Go one refresh later than the HP would show it full screen.
        let mut rows = rows(&a, &b, &[]);
        for r in rows.iter_mut().filter(|r| r.display == 0) {
            r.window = true;
            if r.scene.starts_with("go") {
                r.shown += t;
            }
        }
        let text = report(&rows, &names).join("\n");
        assert!(text.contains("Mac is a window"), "{text}");
        assert!(text.contains("a whole refresh or more apart: 0 times"), "{text}");
        // Then one Go is as far apart as the displays' own phase, 4 ms, and not a refresh more.
        assert!(text.contains("HP after Mac by 4.0 /"), "{text}");
    }

    #[test]
    fn spk_01_counts_a_go_that_one_display_showed_a_refresh_late() {
        let t = 1.0 / 60.0;
        let (a, b) = (grid(0.0, t), grid(0.004, t));
        let names = ["A".to_string(), "B".to_string()];
        let text = report(&rows(&a, &b, &[]), &names).join("\n");
        assert!(text.contains("a refresh later than usual: 0 times"), "{text}");
        assert!(text.contains("a whole refresh or more apart: 0 times"), "{text}");
        assert!(text.contains("slips 0.000 ms a minute"), "{text}");
        let text = report(&rows(&a, &b, &[3, 9]), &names).join("\n");
        assert!(text.contains("a refresh later than usual: 2 times"), "{text}");
    }
}
