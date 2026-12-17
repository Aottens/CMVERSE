# SPK-05: the main window as one app, a trial

**A trial, not the app.** It is there for the owner to lay beside CMDMX and choose how CMVERSE's app is made (ADR-004, point 3). After the
choice this folder and `.github/workflows/spk-05-windows.yml` go; the numbers stay in `docs/research/app-toolkits.md`.

`./open.sh` builds it, makes `dist/CMVERSE window trial.app` and opens it. It needs Rust and Xcode's command line tools, nothing else.

- Tauri 2 with a plain page in `ui/`, no npm. `CONTRACT.md` is the line between the page and the fake engine.
- Go, Back and the part keys are `cmverse-core`'s. `src/fake.rs` stands in for the daemon: it adds the made-up songs of `service.json`, 5200
  songs in all, searching, the clears, Black and Logo.
- The pictures of the screens are stand-ins. Signals, outputs, the lock and *saved* are only drawn.
- `./measure.sh` gives start, memory and processor use.
