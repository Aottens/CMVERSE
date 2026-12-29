//! The one who presses: connects as an app, sends Go and jumps with pauses that do not fall in step with the refreshes,
//! and says how long each took to reach the screen, as the output wrote it down (ENG-03, ENG-04).
//! Use: latency PORT ROWS-FILE COUNT [memory] [pictures]   (`memory`: the file has no time of the display, so none is
//! judged; `pictures`: all the while the output also draws the slides of the longest item for this app, UI-08)

use std::net::TcpStream;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use cmverse_output::measure::{answers, Row, Spread, Summary};
use cmverse_output::system;
use serde_json::{json, Value};
use tungstenite::{Message, WebSocket};

type Link = WebSocket<TcpStream>;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Go,
    Jump,
    /// Only to get on: not counted.
    Reset,
}

struct Slide {
    item: String,
    index: usize,
    text: String,
}

/// Asks for the pictures of slides without end, the next 16 when the last ones are there (UI-08).
#[derive(Default)]
struct Pictures {
    ids: Vec<String>,
    at: usize,
    waiting: usize,
    drawn: usize,
    bytes: usize,
}

impl Pictures {
    fn heard(&mut self, message: &Value) -> Option<Value> {
        match message.get("type").and_then(Value::as_str) {
            Some("slide_ids") => {
                let slides = message.get("slides").and_then(Value::as_array);
                self.ids = slides
                    .into_iter()
                    .flatten()
                    .filter_map(|s| Some(s.get("id")?.as_str()?.to_string()))
                    .collect();
                self.ids.sort();
                self.ids.dedup();
            }
            Some("slide_picture") => {
                self.waiting = self.waiting.saturating_sub(1);
                // One that could not be drawn is an answer and no picture.
                let png = message.get("png").and_then(Value::as_str);
                self.drawn += usize::from(png.is_some());
                self.bytes += png.map_or(0, str::len);
            }
            _ => return None,
        }
        if self.waiting > 0 || self.ids.is_empty() {
            return None;
        }
        let next: Vec<&String> = self
            .ids
            .iter()
            .cycle()
            .skip(self.at)
            .take(16.min(self.ids.len()))
            .collect();
        self.waiting = next.len();
        self.at = (self.at + next.len()) % self.ids.len();
        Some(json!({"v": 1, "cmd": "draw_slides", "ids": next}))
    }
}

/// Reads for `time`, keeping the newest state. False when the connection is gone.
fn listen(link: &mut Link, time: Duration, state: &mut Value, pictures: &mut Pictures) -> bool {
    let end = Instant::now() + time;
    loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return true;
        }
        let _ = link.get_ref().set_read_timeout(Some(left));
        match link.read() {
            Ok(Message::Text(text)) => {
                if let Ok(v) = serde_json::from_str::<Value>(&text) {
                    if let Some(ask) = pictures.heard(&v) {
                        if link.send(Message::text(ask.to_string())).is_err() {
                            return false;
                        }
                    }
                    if v.get("type").and_then(Value::as_str) == Some("state") {
                        *state = v;
                    }
                }
            }
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                return true
            }
            Err(_) => return false,
        }
    }
}

fn place(state: &Value, at: &str) -> Option<(String, usize)> {
    let item = state.pointer(&format!("{at}/item"))?.as_str()?;
    let index = state.pointer(&format!("{at}/index"))?.as_u64()?;
    Some((item.to_string(), index as usize))
}

fn slides(state: &Value) -> Vec<Slide> {
    let items = state.pointer("/service/items").and_then(Value::as_array);
    let mut all = Vec::new();
    for item in items.into_iter().flatten() {
        let id = item.get("id").and_then(Value::as_str).unwrap_or_default();
        for (index, slide) in item
            .get("slides")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let text = slide.get("text").and_then(Value::as_str);
            all.push(Slide {
                item: id.to_string(),
                index,
                text: text.unwrap_or_default().to_string(),
            });
        }
    }
    all
}

fn rows_of(file: &str) -> Result<Vec<Row>, String> {
    let text =
        std::fs::read_to_string(file).map_err(|e| format!("The rows cannot be read: {e}."))?;
    let rows = text.lines().skip(1).filter_map(|l| {
        let n: Vec<f64> = l.split(',').filter_map(|n| n.parse().ok()).collect();
        let [asked, handed, shown] = n[..] else {
            return None;
        };
        Some(Row {
            asked,
            handed,
            shown,
            scene: Some(String::new()),
            ..Default::default()
        })
    });
    Ok(rows.collect())
}

fn run(port: &str, file: &str, count: usize, memory: bool, draw: bool) -> Result<bool, String> {
    let io = |e: std::io::Error| e.to_string();
    let stream = TcpStream::connect(format!("127.0.0.1:{port}")).map_err(io)?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(io)?;
    let (mut link, _) = tungstenite::client(format!("ws://127.0.0.1:{port}/"), stream)
        .map_err(|e| e.to_string())?;
    let mut state = Value::Null;
    let mut pictures = Pictures::default();
    let begun = Instant::now();
    while state.get("output").is_none_or(Value::is_null) {
        if begun.elapsed() > Duration::from_secs(20)
            || !listen(
                &mut link,
                Duration::from_millis(100),
                &mut state,
                &mut pictures,
            )
        {
            return Err("The output did not come to the daemon.".into());
        }
    }
    let all = slides(&state);
    if all.len() < 3 {
        return Err("The service has too few slides to measure.".into());
    }
    if draw {
        let long = |item: &str| all.iter().filter(|s| s.item == item).count();
        let item = all.iter().map(|s| &s.item).max_by_key(|i| long(i));
        let slides: Vec<usize> = (0..200).collect();
        let watch = json!({"v": 1, "cmd": "watch_slides", "item": item, "slides": slides});
        link.send(Message::text(watch.to_string()))
            .map_err(|e| e.to_string())?;
    }
    let mut asked: Vec<(f64, Kind)> = Vec::new();
    let (mut counted, mut sent, mut at) = (0, 0usize, 0usize);
    while counted < count && sent < count * 10 {
        let live = place(&state, "/live");
        let next = place(&state, "/next");
        let text_of = |p: &Option<(String, usize)>| {
            all.iter()
                .find(|s| {
                    p.as_ref()
                        .is_some_and(|p| (&s.item, s.index) == (&p.0, p.1))
                })
                .map(|s| s.text.clone())
        };
        let (kind, command) = if sent % 2 == 0 {
            match &next {
                // The end: back to the first slide, not counted.
                None => (Kind::Reset, first(&all)),
                Some(_) if text_of(&next) == text_of(&live) => {
                    (Kind::Reset, json!({"v": 1, "cmd": "go"}))
                }
                Some(_) => (Kind::Go, json!({"v": 1, "cmd": "go"})),
            }
        } else {
            let mut found = None;
            for _ in 0..all.len() {
                at = (at + 7) % all.len();
                let Some(s) = all.get(at) else { continue };
                // One that is on or prepared, also as another slide with the same text, is no jump.
                let text = Some(&s.text);
                if text != text_of(&live).as_ref() && text != text_of(&next).as_ref() {
                    found = Some(json!({"v": 1, "cmd": "slide", "item": s.item, "index": s.index}));
                    break;
                }
                at += 1;
            }
            match found {
                Some(c) => (Kind::Jump, c),
                None => return Err("No slide to jump to.".into()),
            }
        };
        let now = system::now();
        link.send(Message::text(command.to_string()))
            .map_err(|e| e.to_string())?;
        asked.push((now, kind));
        counted += usize::from(kind != Kind::Reset);
        // Not in step with a display of 60 Hz, nor with the second.
        let pause = 400 + (sent as u64 * 37) % 100;
        sent += 1;
        if !listen(
            &mut link,
            Duration::from_millis(pause),
            &mut state,
            &mut pictures,
        ) {
            return Err("The daemon went away.".into());
        }
    }
    listen(&mut link, Duration::from_secs(1), &mut state, &mut pictures);
    if draw {
        println!(
            "Meanwhile the output drew {} pictures of {} slides that were not on, {} kB each.",
            pictures.drawn,
            pictures.ids.len(),
            pictures.bytes / pictures.drawn.max(1) / 1000
        );
        if pictures.drawn < count {
            return Err("Too few pictures were drawn to say anything of them.".into());
        }
    }
    let rows = rows_of(file)?;
    let moments: Vec<f64> = asked.iter().map(|a| a.0).collect();
    let (found, _) = answers(&moments, &rows);
    let mut good = true;
    for (kind, name, limit) in [(Kind::Go, "Go", 50.0), (Kind::Jump, "A jump", 100.0)] {
        let asks: Vec<f64> = asked.iter().filter(|a| a.1 == kind).map(|a| a.0).collect();
        let mine: Vec<Row> = found
            .iter()
            .filter(|r| asks.contains(&r.asked))
            .cloned()
            .collect();
        let s = Summary::of(&mine, None, 60.0);
        let lost = asks.len() - mine.len();
        let line = |what: &str, d: &Spread, limit: Option<f64>| {
            format!(
                "{name}, {} times: {what} after {:.0} ms, {:.0} ms or less in 95 of 100 times, {:.0} ms at most{}.",
                asks.len(), d.middle, d.most, d.longest,
                limit.map_or(String::new(), |l| format!("; the limit is {l:.0} ms"))
            )
        };
        println!(
            "{}",
            line("the picture was handed over", &s.handed, Some(limit))
        );
        if !memory && s.shown.count > 0 {
            println!("{}", line("it was shown", &s.shown, None));
        }
        println!("{lost} of them brought no picture.");
        if s.handed.most > limit || lost > 0 {
            println!("{name} is not good enough.");
            good = false;
        }
    }
    println!("This covers one screen with text. Three screens (VSA-05), a background that plays (VSA-07) and NDI (VSA-08) come later, and each measures again.");
    Ok(good)
}

/// The command for the first slide of the service.
fn first(all: &[Slide]) -> Value {
    all.first().map_or(
        Value::Null,
        |s| json!({"v": 1, "cmd": "slide", "item": s.item, "index": s.index}),
    )
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [port, file, count, rest @ ..] = &args[..] else {
        eprintln!("Use: latency PORT ROWS-FILE COUNT [memory]");
        return ExitCode::from(2);
    };
    let Ok(count) = count.parse() else {
        eprintln!("“{count}” is not a number of commands.");
        return ExitCode::from(2);
    };
    let has = |word: &str| rest.iter().any(|r| r == word);
    match run(port, file, count, has("memory"), has("pictures")) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
