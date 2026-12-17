//! The judge of the owner's run (MED-06, ENG-03), tried on made-up faults.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_output::measure::{answers, Over, Row, Summary};

const ZERO: f64 = 1000.0;

/// A minute of `fps` on a display of `rate`, with `edit` applied to each refresh: its frame, and whether it was shown.
fn run(fps: f64, rate: f64, edit: impl Fn(u64) -> (u64, bool)) -> Vec<Row> {
    (0..(rate * 60.0) as u64)
        .map(|r| {
            let (from, shown) = edit(r);
            let at = ZERO + r as f64 / rate;
            Row {
                ticks: r,
                target: at,
                start: at - 0.008,
                handed: at - 0.006,
                shown: if shown { at } else { 0.0 },
                frame: Some(cmverse_output::pace::due(from, fps, rate)),
                asked: 0.0,
                scene: None,
            }
        })
        .collect()
}

fn sum(rows: &[Row], fps: f64, rate: f64) -> Summary {
    Summary::of(rows, Some(fps), rate)
}

#[test]
fn med_06_a_clean_run_has_nothing_missing_and_nothing_late() {
    for (fps, rate) in [
        (60.0, 60.0),
        (60.0, 59.94),
        (30.0, 60.0),
        (25.0, 60.0),
        (25.0, 50.0),
    ] {
        let s = sum(&run(fps, rate, |r| (r, true)), fps, rate);
        assert_eq!(
            (s.missing, s.repeated, s.late, s.never_shown),
            (0, 0, 0, 0),
            "{fps} on {rate}"
        );
        assert!(s.smooth());
        assert_eq!(s.lines()[0], "Smooth: no picture of the video was lost.");
        // The first second is left out, while the window appears.
        let counted = (rate * 59.0) as i64;
        assert!((s.refreshes as i64 - counted).abs() <= 1, "{}", s.refreshes);
    }
}

#[test]
fn med_06_the_judge_sees_a_skip_a_hold_and_a_picture_that_never_came() {
    // Two frames left out in the middle.
    let s = sum(
        &run(60.0, 60.0, |r| (if r < 900 { r } else { r + 2 }, true)),
        60.0,
        60.0,
    );
    assert_eq!((s.missing, s.late), (2, 0));
    assert!(!s.smooth());
    assert_eq!(
        s.lines()[0],
        "Not smooth: 2 pictures of the video were lost."
    );
    // At 30 a frame that is held a refresh too long, and the next one is short: nothing missing, two late.
    let s = sum(
        &run(30.0, 60.0, |r| (if r == 900 { 899 } else { r }, true)),
        30.0,
        60.0,
    );
    assert_eq!((s.missing, s.late), (0, 2));
    assert!(s.smooth(), "MED-06 asks that none is dropped");
    // Handed over, and never shown: at 60 that frame is gone, and the one before it stayed too long.
    let s = sum(&run(60.0, 60.0, |r| (r, r != 900)), 60.0, 60.0);
    assert_eq!((s.missing, s.late, s.never_shown), (1, 1, 1));
    assert_eq!(s.lines()[0], "Not smooth: 1 picture of the video was lost.");
    // An earlier frame that comes back.
    let s = sum(
        &run(60.0, 60.0, |r| (if r == 900 { 898 } else { r }, true)),
        60.0,
        60.0,
    );
    assert_eq!(s.repeated, 1);
    assert!(!s.smooth());
}

#[test]
fn med_06_a_run_that_showed_nothing_is_no_good_run() {
    let s = sum(&run(60.0, 60.0, |r| (r, false)), 60.0, 60.0);
    assert!(!s.smooth());
    assert!(!sum(&[], 60.0, 60.0).smooth());
    // A display of 50 cannot show 60 a second, and the summary says so.
    let s = sum(&run(60.0, 50.0, |r| (r, true)), 60.0, 50.0);
    assert!(!s.smooth());
    assert!(s.lines().join("\n").contains("50 Hz"), "{:?}", s.lines());
}

#[test]
fn eng_03_the_summary_says_how_long_go_took() {
    let mut rows = run(60.0, 60.0, |r| (r, true));
    // A hundred times Go, 1 to 100 ms before it was handed over and 10 ms more before it was shown.
    for (i, row) in rows.iter_mut().skip(100).step_by(30).take(100).enumerate() {
        row.asked = row.handed - (i + 1) as f64 / 1000.0;
        row.shown = row.handed + 0.010;
    }
    let s = sum(&rows, 60.0, 60.0);
    assert_eq!(s.handed.count, 100);
    assert!((s.handed.most - 95.0).abs() <= 1.0, "{:?}", s.handed);
    assert!((s.handed.longest - 100.0).abs() < 0.01);
    assert!((s.shown.most - 105.0).abs() <= 1.0, "{:?}", s.shown);
}

#[test]
fn out_03_what_lay_over_the_picture_is_named() {
    let mut over = Over::default();
    assert_eq!(over.lines(), ["Nothing lay over the picture."]);
    over.look(&["Dock".into(), "Notification Center".into()], false);
    over.look(&["Dock".into()], true);
    let said = over.lines().join("\n");
    assert!(
        said.contains("“Dock” lay over the picture, 2 times seen"),
        "{said}"
    );
    assert!(
        said.contains("“Notification Center” lay over the picture, 1 time seen"),
        "{said}"
    );
    assert!(said.contains("pointer"), "{said}");
    assert!(!said.contains("Nothing"), "{said}");
}

#[test]
fn eng_03_each_command_is_measured_by_the_picture_it_brought() {
    let picture = |handed: f64, shown: f64| Row {
        handed,
        shown,
        asked: 99.0,
        scene: Some("a".into()),
        ..Default::default()
    };
    let rows = [
        picture(0.5, 0.55), // before anybody asked
        picture(1.02, 1.06),
        Row {
            handed: 1.9,
            ..Default::default()
        }, // a refresh with nothing new
        picture(2.03, 0.0), // never shown
        picture(4.01, 4.05),
        picture(4.40, 4.45), // what a command brings is its first picture
    ];
    let (found, lost) = answers(&[1.0, 2.0, 3.0, 4.0], &rows);
    let asked: Vec<f64> = found.iter().map(|r| r.asked).collect();
    assert_eq!((asked, lost), (vec![1.0, 2.0, 4.0], 1));
    let s = Summary::of(&found, None, 60.0);
    assert_eq!((s.handed.count, s.shown.count), (3, 2));
    assert_eq!(s.handed.longest.round(), 30.0);
    assert_eq!(s.shown.longest.round(), 60.0);
}
