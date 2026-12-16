//! Replays every `tests/scenarios/*.json` at the root of the repo. A file holds what `scene` takes and, per
//! screen, the scene or the error it must give; its name starts with the criterion it proves. The idea is
//! CMDMX's (`cmdmx-core/tests/scenarios.rs`).

#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use cmverse_core::{scene, Library, LiveState, Look, Scene, Service};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    spec: String,
    library: Library,
    service: Service,
    look: Look,
    live: LiveState,
    expect: BTreeMap<String, Result<Scene, String>>,
}

fn failures(path: &Path) -> Vec<String> {
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let text = std::fs::read_to_string(path).expect("readable scenario");
    let s: Scenario = match serde_json::from_str(&text) {
        Ok(s) => s,
        Err(e) => return vec![format!("{name}: not a scenario: {e}")],
    };
    let mut out = Vec::new();
    if !name.starts_with(&format!("{}-", s.spec)) {
        out.push(format!(
            "{name}: proves {}, its name does not say so",
            s.spec
        ));
    }
    if s.expect.is_empty() {
        out.push(format!("{name}: expects nothing"));
    }
    for (screen, want) in &s.expect {
        let got =
            scene(&s.library, &s.service, &s.look, &s.live, screen).map_err(|e| e.to_string());
        if got != *want {
            out.push(format!("{name}: {screen}\n  want {want:?}\n  got  {got:?}"));
        }
    }
    out
}

#[test]
fn eng_01_every_scenario_passes() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/scenarios");
    let files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("tests/scenarios at the root of the repo")
        .map(|e| e.expect("readable directory").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    assert!(!files.is_empty(), "no scenarios in {}", dir.display());
    let failures: Vec<String> = files.iter().flat_map(|p| failures(p)).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
