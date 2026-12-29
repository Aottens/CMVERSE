//! What only a Mac can tell, as far as it goes without taking a display over. AppKit wants the main thread, which the test
//! runner keeps for itself, so this file has a `main` of its own.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

#[cfg(target_os = "macos")]
use {cmverse_output::system, std::process::Command};

fn main() {
    #[cfg(target_os = "macos")]
    for (name, test) in [
        // First: nothing before it may have made the application object, as nothing has in `cmverse-output displays`.
        (
            "out_03",
            out_03_whether_each_display_has_its_own_space_is_what_the_mac_is_set_to as fn(),
        ),
        (
            "eng_13",
            eng_13_the_displays_stay_awake_as_long_as_an_output_is_on,
        ),
        ("out_02", out_02_the_mac_names_its_displays),
        ("med_06", med_06_a_clip_goes_round_without_losing_a_frame),
        ("med_06", med_06_a_clip_that_cannot_play_is_said_in_words),
    ] {
        test();
        println!("{name} ok");
    }
}

/// FIX-13: AppKit says no until the program has its application object. Only read here, never set: macOS keeps the
/// setting the other way round (`spans-displays`), and without a word there it is on.
#[cfg(target_os = "macos")]
fn out_03_whether_each_display_has_its_own_space_is_what_the_mac_is_set_to() {
    let out = Command::new("defaults")
        .args(["read", "com.apple.spaces", "spans-displays"])
        .output()
        .unwrap();
    let spans = String::from_utf8_lossy(&out.stdout).trim() == "1";
    // Off the main thread it cannot be read, and that is not "off".
    let elsewhere = std::thread::spawn(system::separate_spaces).join().unwrap();
    assert_eq!(elsewhere, None);
    assert_eq!(system::separate_spaces(), Some(!spans));
}

#[cfg(target_os = "macos")]
fn held() -> bool {
    let out = Command::new("pmset")
        .args(["-g", "assertions"])
        .output()
        .unwrap();
    let pid = format!("pid {}(", std::process::id());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .any(|l| l.contains(&pid) && l.contains("PreventUserIdleDisplaySleep"))
}

#[cfg(target_os = "macos")]
fn eng_13_the_displays_stay_awake_as_long_as_an_output_is_on() {
    assert!(!held());
    let awake = system::stay_awake();
    assert!(held());
    drop(awake);
    assert!(!held());
}

#[cfg(target_os = "macos")]
fn out_02_the_mac_names_its_displays() {
    let displays = system::displays().unwrap();
    for d in &displays {
        // FIX-123: a Mac with no display attached makes one by itself, of the maker "unkn" and the model "virt", and gives
        // it no name.
        let made_up = d.id.to_string().starts_with("756e6b6e-76697274-");
        assert!(made_up || !d.name.is_empty(), "{d:?}");
        assert!(d.width > 0 && d.height > 0 && d.rate > 0.0, "{d:?}");
        assert_eq!(d.id.to_string().parse(), Ok(d.id.clone()));
    }
    let again = system::displays().unwrap();
    assert_eq!(displays, again);
}

/// `greys-60.mp4`: 60 plain greys at 60 a second, frame n with a luma of 20 + 3n. Made with ffmpeg, as a moving clip
/// of the real size is too large for this repo.
#[cfg(target_os = "macos")]
fn med_06_a_clip_goes_round_without_losing_a_frame() {
    use cmverse_output::gpu::{Gpu, Route};
    use std::{sync::mpsc::channel, sync::Arc, time::Duration, time::Instant};

    let gpu = Arc::new(Gpu::new().unwrap());
    let (say, said) = channel();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/greys-60.mp4");
    let mut video = system::video(&path, &gpu, say).unwrap();
    assert_eq!(video.fps.round(), 60.0);
    let route = Route::whole((32, 18), (32, 18));
    let begun = Instant::now();
    for due in 0..200 {
        // The feed never waits for a frame; this test does.
        let (index, picture) = loop {
            if let Some(f) = (video.next)(due) {
                break f;
            }
            assert!(begun.elapsed() < Duration::from_secs(20), "no frame {due}");
            std::thread::sleep(Duration::from_millis(1));
        };
        assert_eq!(index, due);
        let pixels = gpu.to_memory((32, 18), &route, &[&picture]).unwrap();
        let luma = 20.0 + 3.0 * (due % 60) as f64;
        let grey = (luma - 16.0) * 255.0 / 219.0;
        for c in &pixels[4 * 300..][..3] {
            assert!(
                (f64::from(*c) - grey).abs() < 1.7,
                "frame {due}: {c}, not {grey:.1}"
            );
        }
        assert!((video.next)(due).is_none(), "frame {due} is on already");
    }
    // Behind by ten frames: it goes on with the one that is due, or the newest there is.
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!((video.next)(210).map(|f| f.0), Some(210));
    assert_eq!(said.try_iter().count(), 0);
}

#[cfg(target_os = "macos")]
fn med_06_a_clip_that_cannot_play_is_said_in_words() {
    let gpu = std::sync::Arc::new(cmverse_output::gpu::Gpu::new().unwrap());
    let (say, _said) = std::sync::mpsc::channel();
    for name in ["tests/mac.rs", "tests/nothing.mp4"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
        let why = system::video(&path, &gpu, say.clone()).err().unwrap();
        assert!(why.contains(name.rsplit('/').next().unwrap()), "{why}");
    }
}
