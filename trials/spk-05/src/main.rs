#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]
mod fake;
#[cfg(test)]
mod fake_tests;

use fake::{Cmd, Fake, SongRow, View};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

struct App {
    fake: Mutex<Fake>,
    t0: Instant, // the monotonic clock the core gets its time from
    log: Option<String>,
    first_paint: AtomicBool,
    press: Mutex<Option<u64>>, // epoch ms of the last key press that has not been painted yet
}

impl App {
    fn fake(&self) -> MutexGuard<'_, Fake> {
        self.fake.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn write(&self, line: String) {
        let Some(path) = &self.log else { return };
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(f, "{line}");
        }
    }
}

fn epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

fn flag(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

#[tauri::command]
fn state(app: State<App>) -> View {
    app.fake().view()
}

#[tauri::command]
fn cmd(handle: tauri::AppHandle, app: State<App>, cmd: Cmd) -> Result<(), String> {
    let view = {
        let mut f = app.fake();
        f.apply(app.t0.elapsed().as_millis() as u64, cmd)?;
        f.view()
    };
    handle.emit("state", view).map_err(|e| e.to_string())
}

#[tauri::command]
fn search(app: State<App>, q: String) -> Vec<SongRow> {
    app.fake().search(&q)
}

#[tauri::command]
fn painted(app: State<App>, at: f64) {
    let at = at as u64; // the window sends fractions of a millisecond
    if !app.first_paint.swap(true, Ordering::SeqCst) {
        app.write(format!("painted {at}"));
    }
    let pressed = app.press.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(p) = pressed {
        app.write(format!("key {}", at.saturating_sub(p)));
    }
}

// Backgrounds only: the window draws the text over them.
#[tauri::command]
fn picture(app: State<App>, screen: String) -> tauri::ipc::Response {
    let (w, h) = if screen == "room" {
        (640usize, 200usize)
    } else {
        (640, 360)
    };
    let bg = app.fake().view().background;
    let t = app.t0.elapsed().as_secs_f32();
    let (hi, lo) = ([0x29u8, 0x45, 0x5a], [0x10u8, 0x1c, 0x26]);
    let mut px = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let rgb = match (screen.as_str(), bg.as_deref()) {
                ("stage", _) | ("room", None) => [0, 0, 0],
                ("stream", _) => {
                    if (x / 12 + y / 12) % 2 == 0 {
                        [0x1c, 0x1e, 0x20]
                    } else {
                        [0x14, 0x16, 0x18]
                    }
                }
                (_, Some("plain")) => lo,
                _ => {
                    // circle at 30% 20%, the light drifts for "moving"
                    let (dx, dy) = if bg.as_deref() == Some("moving") {
                        (0.1 * (t * 0.5).sin(), 0.1 * (t * 0.4).cos())
                    } else {
                        (0.0, 0.0)
                    };
                    let (fw, fh) = (w as f32, h as f32);
                    let d = ((x as f32 - (0.3 + dx) * fw).hypot(y as f32 - (0.2 + dy) * fh)
                        / (0.7 * (0.7 * fw).hypot(0.8 * fh)))
                    .min(1.0);
                    let mix = |i: usize| {
                        let (a, b) = (
                            hi.get(i).copied().unwrap_or(0) as f32,
                            lo.get(i).copied().unwrap_or(0) as f32,
                        );
                        (a + (b - a) * d) as u8
                    };
                    [mix(0), mix(1), mix(2)]
                }
            };
            px.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    tauri::ipc::Response::new(px)
}

// Async, so the window is made off the main thread and cannot deadlock on Windows.
#[tauri::command]
async fn open_screen(handle: tauri::AppHandle, screen: String) -> Result<(), String> {
    let label = format!("screen-{screen}");
    if let Some(w) = handle.get_webview_window(&label) {
        return w.set_focus().map_err(|e| e.to_string());
    }
    let height = if screen == "room" { 300.0 } else { 540.0 };
    WebviewWindowBuilder::new(
        &handle,
        label,
        WebviewUrl::App(format!("index.html?screen={screen}").into()),
    )
    .title(format!("CMVERSE · {screen}"))
    .inner_size(960.0, height)
    .min_inner_size(320.0, 100.0)
    .theme(Some(tauri::Theme::Dark))
    .background_color(tauri::window::Color(0x12, 0x13, 0x14, 255))
    .disable_drag_drop_handler()
    .background_throttling(tauri::utils::config::BackgroundThrottlingPolicy::Disabled)
    .build()
    .map(|_| ())
    .map_err(|e| e.to_string())
}

// One Space press, timed from just before it is posted.
fn press_space(handle: &tauri::AppHandle) {
    let h = handle.clone();
    let _ = handle.run_on_main_thread(move || {
        let app = h.state::<App>();
        *app.press.lock().unwrap_or_else(|e| e.into_inner()) = Some(epoch_ms());
        #[cfg(target_os = "macos")]
        mac_space();
        #[cfg(not(target_os = "macos"))]
        let _ = h.emit("measure-key", ());
    });
}

// The system's own event queue: key down and key up of Space, as the keyboard would send them.
#[cfg(target_os = "macos")]
fn mac_space() {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEvent, NSEventModifierFlags, NSEventType};
    use objc2_foundation::{NSPoint, NSString};
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    let number = app.keyWindow().map_or(0, |w| w.windowNumber());
    let space = NSString::from_str(" ");
    for kind in [NSEventType::KeyDown, NSEventType::KeyUp] {
        let ev = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
            kind, NSPoint::new(0.0, 0.0), NSEventModifierFlags(0), 0.0, number, None, &space, &space, false, 49,
        );
        if let Some(ev) = ev {
            app.postEvent_atStart(&ev, false);
        }
    }
}

fn main() {
    let log = flag("--log");
    let at = flag("--at");
    let keys: u64 = flag("--keys").and_then(|v| v.parse().ok()).unwrap_or(0);
    let every: u64 = flag("--every").and_then(|v| v.parse().ok()).unwrap_or(500);
    let fake = match Fake::new() {
        Ok(f) => f,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };
    let built = tauri::Builder::default()
        .manage(App {
            fake: Mutex::new(fake),
            t0: Instant::now(),
            log,
            first_paint: AtomicBool::new(false),
            press: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            state,
            cmd,
            search,
            painted,
            picture,
            open_screen
        ])
        .setup(move |tauri_app| {
            let app = tauri_app.state::<App>();
            if let Some(title) = at {
                let mut f = app.fake();
                let target = f
                    .view()
                    .items
                    .into_iter()
                    .find(|i| i.title == title)
                    .map(|i| i.id);
                if let Some(item) = target {
                    let _ = f.apply(0, Cmd::ToSlide { item, index: 0 });
                }
            }
            if keys > 0 {
                let handle = tauri_app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(2000));
                    for _ in 0..keys {
                        press_space(&handle);
                        std::thread::sleep(Duration::from_millis(every));
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(e) = built {
        eprintln!("{e}");
    }
}
