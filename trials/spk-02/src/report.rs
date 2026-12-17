//! Judges a run from what the pixels and the present times say.
use std::fmt::Write;

/// One refresh: what we meant to show, what the pixels of the drawable say, and when. Times in seconds.
#[derive(Clone, Default)]
pub struct Row {
    pub target: f64,
    pub start: f64,
    pub committed: f64,
    pub shown: f64,
    pub ticks: u64,
    pub want: u64,
    pub frame: Option<u32>,
    pub slide: Option<u32>,
    pub slide_want: u32,
    /// When the command was given whose slide this refresh shows first, or 0.
    pub sent: f64,
    pub gpu_us: f64,
    pub queue: usize,
}

fn spread(name: &str, mut v: Vec<f64>) -> String {
    v.sort_by(f64::total_cmp);
    if v.is_empty() {
        return format!("{name:12} none");
    }
    let at = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
    format!("{name:12} n {:5}  median {:7.2}  95% {:7.2}  max {:7.2} ms", v.len(), at(0.5), at(0.95), at(1.0))
}

#[derive(Debug, Default, PartialEq)]
pub struct Loop {
    pub seams: usize,
    pub missing: usize,
    pub repeated: usize,
    pub uneven: usize,
    pub uneven_at_seam: usize,
    pub unread: usize,
}

/// Frames in the order they were shown. Missing: a number is skipped; repeated: one comes back; uneven: one stays on
/// longer or shorter than its rate on this display asks for. `refresh` is each row's own refresh, counted from 0.
pub fn judge(seen: &[(u64, Option<u32>)], fps: u64, frames: u64, hz: u64) -> Loop {
    let mut l = Loop { unread: seen.iter().filter(|s| s.1.is_none()).count(), ..Default::default() };
    let mut runs: Vec<(u32, u64, u64)> = vec![]; // number, first refresh, first refresh of the next
    for &(refresh, n) in seen {
        let Some(n) = n else { continue };
        match runs.last_mut() {
            Some(r) if r.0 == n => r.2 = refresh + 1,
            Some(r) => {
                r.2 = refresh;
                runs.push((n, refresh, refresh + 1))
            }
            None => runs.push((n, refresh, refresh + 1)),
        }
    }
    for w in runs.windows(2) {
        let step = (w[1].0 as u64 + frames - w[0].0 as u64) % frames;
        l.seams += (w[1].0 < w[0].0) as usize;
        match step {
            1 => {}
            s if s < frames / 2 => l.missing += s as usize - 1,
            _ => l.repeated += 1,
        }
    }
    // The first and the last run are cut off by the measurement itself.
    for r in runs.iter().skip(1).rev().skip(1) {
        let held = r.2 - r.1;
        if held != hz / fps && held != hz.div_ceil(fps) {
            l.uneven += 1;
            l.uneven_at_seam += (r.0 == 0 || r.0 as u64 == frames - 1) as usize;
        }
    }
    l
}

/// The display's real rate. Each gap is rounded to refreshes by itself, so a rate that is off nominal adds up and shows.
fn rate(shown: &[f64], hz: u64) -> f64 {
    let refreshes: f64 = shown.windows(2).map(|w| ((w[1] - w[0]) * hz as f64).round()).sum();
    refreshes / (shown.last().unwrap_or(&0.0) - shown.first().unwrap_or(&0.0))
}

pub fn report(rows: &[Row], csv: &str, fps: u64, frames: u64, hz: u64) {
    if !csv.is_empty() {
        let mut s = String::from("ticks,want,frame,slide_want,slide,target,start,committed,shown,sent,gpu_us,queue\n");
        for r in rows {
            writeln!(
                s,
                "{},{},{:?},{},{:?},{:.6},{:.6},{:.6},{:.6},{:.6},{:.0},{}",
                r.ticks,
                r.want,
                r.frame,
                r.slide_want,
                r.slide,
                r.target,
                r.start,
                r.committed,
                r.shown,
                r.sent,
                r.gpu_us,
                r.queue
            )
            .unwrap();
        }
        std::fs::write(csv, s).unwrap();
    }
    // The first second is left out: the window is still appearing.
    let all = rows;
    let rows = &rows[(hz as usize).min(rows.len())..];
    let shown: Vec<&Row> = rows.iter().filter(|r| r.shown > 0.0).collect();
    let zero = shown.first().map_or(0.0, |r| r.shown);
    let seen: Vec<_> = shown.iter().map(|r| (((r.shown - zero) * hz as f64).round() as u64, r.frame)).collect();
    println!(
        "refreshes    {} drawn, {} never shown, {} late against the target",
        rows.len(),
        rows.len() - shown.len(),
        shown.iter().filter(|r| r.shown - r.target > 0.5 / hz as f64).count()
    );
    println!("as shown     {:?}", judge(&seen, fps, frames, hz));
    let meant: Vec<_> = rows.iter().map(|r| (r.ticks, r.frame)).collect();
    println!("as drawn     {:?}", judge(&meant, fps, frames, hz));
    let wrong = rows.iter().filter(|r| r.frame != Some((r.want % frames) as u32)).count();
    println!(
        "pixels       {wrong} refreshes show another frame than meant, {} another slide",
        rows.iter().filter(|r| r.slide != Some(r.slide_want)).count()
    );
    println!("{}", spread("interval", shown.windows(2).map(|w| (w[1].shown - w[0].shown) * 1e3).collect()));
    println!(
        "display      {:.4} Hz by its own present times",
        rate(&shown.iter().map(|r| r.shown).collect::<Vec<_>>(), hz)
    );
    println!("{}", spread("draw", rows.iter().map(|r| (r.committed - r.start) * 1e3).collect()));
    println!("{}", spread("gpu", rows.iter().map(|r| r.gpu_us / 1e3).collect()));
    let cmd: Vec<_> = all.iter().filter(|r| r.sent > 0.0).collect();
    println!("{}", spread("cmd>handed", cmd.iter().map(|r| (r.committed - r.sent) * 1e3).collect()));
    println!(
        "{}",
        spread("cmd>shown", cmd.iter().filter(|r| r.shown > 0.0).map(|r| (r.shown - r.sent) * 1e3).collect())
    );
    println!("queue        never under {} decoded pictures", rows.iter().map(|r| r.queue).min().unwrap_or(0));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A clip of 10 frames at 30 on 60 Hz, three times round, with `edit` applied to what is shown.
    fn run(edit: impl Fn(u64) -> u64) -> Loop {
        let seen: Vec<_> = (0..60).map(|r| (r, Some((edit(r) / 2 % 10) as u32))).collect();
        judge(&seen, 30, 10, 60)
    }

    #[test]
    fn spk_02_the_judge_sees_a_gap_a_skip_and_a_repeat() {
        assert_eq!(run(|r| r), Loop { seams: 2, ..Default::default() });
        // The last frame stays on two refreshes too long and the rest catches up: one frame is never seen.
        let gap = run(|r| if (20..22).contains(&r) { 19 } else { r });
        assert_eq!((gap.missing, gap.uneven, gap.uneven_at_seam), (1, 1, 1));
        // The last frame comes back after the first.
        assert!(run(|r| if r == 21 { 19 } else { r }).repeated > 0);
        // A whole frame left out in the middle.
        assert_eq!(run(|r| if r >= 30 { r + 2 } else { r }).missing, 1);
        // 25 a second on 60 Hz holds 2 and 3 refreshes in turn: that is even.
        let seen: Vec<_> = (0..240).map(|r| (r, Some((r * 25 / 60 % 50) as u32))).collect();
        assert_eq!(judge(&seen, 25, 50, 60), Loop { seams: 1, ..Default::default() });
    }

    #[test]
    fn spk_02_the_rate_is_the_displays_own_not_the_nominal_one() {
        // 59.94 Hz for ten minutes, with one refresh in a hundred left out.
        let shown: Vec<f64> = (0..36_000).filter(|r| r % 100 != 50).map(|r| r as f64 / 59.94).collect();
        assert!((rate(&shown, 60) - 59.94).abs() < 1e-6);
    }
}
