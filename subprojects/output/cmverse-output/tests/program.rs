//! The program as the operator starts it. Nothing here gets as far as opening a window.

#![allow(clippy::unwrap_used)]

use std::process::Command;

#[test]
fn out_03_a_scene_that_cannot_be_used_ends_the_program_before_any_window() {
    // It is refused before the displays are even looked at, so this needs none and takes none over.
    let not_a_scene = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    for (file, why) in [
        ("nothing.json", "cannot be read"),
        (not_a_scene, "is not a scene"),
    ] {
        let run = Command::new(env!("CARGO_BIN_EXE_cmverse-output"))
            .args(["show", "--scene", file])
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&run.stderr);
        assert_eq!(run.status.code(), Some(1), "{said}");
        assert!(said.contains(file) && said.contains(why), "{said}");
    }
}
