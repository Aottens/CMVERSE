//! What only a Mac can tell, as far as it goes without taking a display over. AppKit wants the main thread, which the test
//! runner keeps for itself, so this file has a `main` of its own.

#![allow(clippy::unwrap_used)]

#[cfg(target_os = "macos")]
use {cmverse_output::system, std::process::Command};

fn main() {
    #[cfg(target_os = "macos")]
    for (name, test) in [
        (
            "eng_13",
            eng_13_the_displays_stay_awake_as_long_as_an_output_is_on as fn(),
        ),
        ("out_02", out_02_the_mac_names_its_displays),
    ] {
        test();
        println!("{name} ok");
    }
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
        assert!(!d.name.is_empty());
        assert!(d.width > 0 && d.height > 0 && d.rate > 0.0, "{d:?}");
        assert_eq!(d.id.to_string().parse(), Ok(d.id.clone()));
    }
    let again = system::displays().unwrap();
    assert_eq!(displays, again);
}
